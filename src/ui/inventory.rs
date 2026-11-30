// src/ui/inventory.rs
//
// The shelf: every discovered substance, filtered by category (or newest first), as
// draggable tiles; and the chips that stand for a substance inside a vessel. New tiles and
// products pop in. Only the tiles in sight (and a screen either side) are built: see
// ui/virtual_list.rs. The grip on the shelf's top edge gives the bench more room or less;
// while a phone's keyboard types into the search, the shelf sits on the keyboard with the
// search box at its foot and the results just above, and the bench stays in sight.
use crate::ui::{Button, Clicked};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::ScrollPosition;

use crate::components::{Draggable, Ingredient};
use crate::data::common::{MatterState, Property};
use crate::data::substances::Substances;
use crate::resources::player_progress::PlayerProgress;
use crate::resources::ui_fonts::UiFonts;
use crate::systems::drag_drop::{DragGhost, Swiping};
use crate::ui::theme::{self, Weight};
use crate::ui::virtual_list::VirtualList;
use crate::GameData;

/// The grid that holds the tiles (a VirtualList: only the tiles in sight are built).
#[derive(Component)]
pub struct InventoryContent;

/// A shelf tile's size, and the gap between tiles.
pub const TILE: Vec2 = Vec2::new(84.0, 104.0);
const TILE_GAP: f32 = 8.0;

/// The clipping viewport that scrolls.
#[derive(Component)]
pub struct InventoryScroll;

/// The shelf dock along the bottom of the screen.
#[derive(Component)]
pub struct ShelfDock;

/// How tall the shelf dock is: its full height on a tall screen, down to one row of tiles
/// on a short one (a phone held sideways), so the bench keeps its room. In interface pixels.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Dock {
    pub h: f32,
    /// the bench's height, between the header and the dock
    pub bench: f32,
}

impl Default for Dock {
    fn default() -> Self {
        Self { h: theme::DOCK_H, bench: 720.0 - theme::HEADER_H - theme::DOCK_H }
    }
}

/// The shelf's bar and one full row of tiles.
pub const DOCK_MIN: f32 = 156.0;
/// The least the bench keeps when the shelf is dragged up.
const BENCH_MIN: f32 = 150.0;

/// The dock's height on a screen this tall (interface pixels), unless the player has set it
/// with the grip.
pub fn dock_height(screen_h: f32) -> f32 {
    (screen_h * 0.36).clamp(DOCK_MIN, theme::DOCK_H)
}

/// The tallest the shelf may be dragged on a screen this tall.
pub fn dock_max(screen_h: f32) -> f32 {
    (screen_h - theme::HEADER_H - BENCH_MIN).max(DOCK_MIN)
}

/// Below this width (interface pixels) the shelf's header leaves out its how-to line.
pub const NARROW_W: f32 = 1240.0;

/// The grip on the shelf's top edge: drag it up for a bigger shelf, down for a bigger bench.
#[derive(Component)]
pub struct ShelfGrip;

/// The shelf's height while the grip is being dragged (it is saved when the drag ends).
#[derive(Resource, Default, Debug)]
pub struct ShelfDrag {
    pub live: Option<f32>,
    start: f32,
}

/// Sizes the dock (the height the player set with the grip, or one to suit the screen) and
/// moves the bench to sit on it. On a narrow screen the shelf header drops its how-to line.
/// While a phone's keyboard types into the shelf search, the shelf sits on the keyboard,
/// its search box at the foot and a couple of rows of results above, and the bench keeps
/// the rest of the screen.
#[allow(clippy::type_complexity)]
pub fn fit_dock_system(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut dock: ResMut<Dock>,
    mut how_to: Query<
        &mut Node,
        (
            With<crate::ui::detail_panel::SelectionHint>,
            Without<ShelfDock>,
            Without<crate::components::ui_markers::ReactionCanvasRoot>,
        ),
    >,
    sizing: (Res<crate::ui::settings::Settings>, Res<ShelfDrag>),
    typing: (Res<ShelfSearch>, Res<crate::platform::SoftKeyboard>, Res<crate::platform::KeyboardInset>),
    mut nodes: Query<
        (&mut Node, Has<ShelfDock>),
        Or<(With<ShelfDock>, With<crate::components::ui_markers::ReactionCanvasRoot>)>,
    >,
    results: Query<(&VirtualList, &ComputedNode), With<InventoryContent>>,
) {
    let Ok(w) = windows.single() else { return };
    let screen = w.height() / ui_scale.0.max(0.01);
    if screen < 1.0 {
        return;
    }
    let narrow = w.width() / ui_scale.0.max(0.01) < NARROW_W;
    for mut n in &mut how_to {
        let want = if narrow { Display::None } else { Display::Flex };
        if n.display != want {
            n.display = want;
        }
    }
    let (settings, drag) = sizing;
    let (search, soft, inset) = typing;
    let set = drag.live.or((settings.shelf_h > 0.0).then_some(settings.shelf_h));
    let mut h = set.map_or(dock_height(screen), |h| h.clamp(DOCK_MIN, dock_max(screen)));
    let mut lift = 0.0;
    // a phone's keyboard is up for the shelf search: on it, two rows of results and the box
    let on_keys = soft.0 && search.typing;
    if on_keys {
        lift = inset.0.clamp(0.0, (screen - theme::HEADER_H - DOCK_MIN).max(0.0));
        // as many rows as the results take, up to two, right above the box
        let width = results.single().map(|(_, cn)| cn.size.x * cn.inverse_scale_factor()).unwrap_or(0.0);
        let cols = (((width + TILE_GAP) / (TILE.x + TILE_GAP)).floor() as usize).max(1);
        let n = results.single().map(|(l, _)| l.ids().len()).unwrap_or(0);
        let rows = n.div_ceil(cols).clamp(1, 2) as f32;
        let want = SHELF_HEAD_H + rows * (TILE.y + TILE_GAP) + 12.0;
        h = want.min(screen - theme::HEADER_H - lift - 96.0).max(SHELF_HEAD_H + TILE.y + 12.0);
    }
    let want = Dock { h: h + lift, bench: screen - theme::HEADER_H - h - lift };
    if *dock != want {
        *dock = want;
    }
    for (mut node, is_dock) in &mut nodes {
        if is_dock {
            let (height, bottom) = (Val::Px(h), Val::Px(lift));
            let dir = if on_keys { FlexDirection::ColumnReverse } else { FlexDirection::Column };
            if node.height != height || node.bottom != bottom || node.flex_direction != dir {
                node.height = height;
                node.bottom = bottom;
                node.flex_direction = dir;
            }
        } else {
            let bottom = Val::Px(h + lift);
            if node.bottom != bottom {
                node.bottom = bottom;
            }
        }
    }
}

/// Dragging the grip resizes the shelf; letting go keeps the size (Settings: shelf_h).
fn grip_drag_start(mut t: On<PointerDragStart>, dock: Res<Dock>, mut drag: ResMut<ShelfDrag>) {
    t.propagate(false);
    drag.start = dock.h;
    drag.live = Some(dock.h);
}

fn grip_drag(
    mut t: On<PointerDrag>,
    mut drag: ResMut<ShelfDrag>,
    ui_scale: Res<UiScale>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    t.propagate(false);
    let screen = windows.single().map(|w| w.height() / ui_scale.0.max(0.01)).unwrap_or(720.0);
    let h = (drag.start - t.distance.y / ui_scale.0.max(0.01)).clamp(DOCK_MIN, dock_max(screen));
    if drag.live != Some(h) {
        drag.live = Some(h);
    }
}

fn grip_drag_end(
    mut t: On<PointerDragEnd>,
    mut drag: ResMut<ShelfDrag>,
    mut settings: ResMut<crate::ui::settings::Settings>,
) {
    t.propagate(false);
    if let Some(h) = drag.live.take() {
        settings.shelf_h = h.round();
    }
}

/// The shelf's category list (a dropdown), whether it is open.
#[derive(Resource, Default, Debug)]
pub struct ShelfMenu(pub bool);

/// The button that opens the category list, its label, the list, and the backdrop around it.
#[derive(Component)]
pub struct ShelfCategoryButton;
#[derive(Component)]
pub struct ShelfCategoryLabel;
/// The category button's second line: the order, when it isn't the usual one.
#[derive(Component)]
pub struct ShelfOrderLabel;
#[derive(Component)]
pub struct ShelfCategoryMenu;
#[derive(Component)]
pub struct ShelfMenuBackdrop;
/// One of the list's two groups (Order, Show): a column that wraps when the room is short.
#[derive(Component)]
pub struct ShelfMenuGroup;
/// Marks an order in the shelf's list.
#[derive(Component)]
pub struct OrderTab(pub ShelfOrder);

/// A row's width in the shelf's list.
const MENU_ROW_W: f32 = 164.0;

pub fn spawn_shelf_menu(mut commands: Commands, fonts: Res<UiFonts>) {
    commands
        .spawn((
            ShelfMenuBackdrop,
            // over the pop-ups: a list the player opened is what they are looking at
            GlobalZIndex(905),
            crate::ui::Button,
            crate::ui::focus::NoFocus,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                display: Display::None,
                ..default()
            },
            Pickable::default(),
            Name::new("ShelfMenu"),
        ))
        .with_children(|b| {
            b.spawn((
                ShelfCategoryMenu,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    // the orders beside the filters
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexStart,
                    column_gap: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(6.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::R_MD)),
                    ..default()
                },
                BackgroundColor(theme::SURFACE),
                BorderColor::all(theme::LINE_STRONG),
                theme::shadow(20.0, 6.0, 0.6),
            ))
            .with_children(|list| {
                let row = || {
                    theme::button(
                        theme::Kind::Row,
                        Node {
                            width: Val::Px(MENU_ROW_W),
                            height: Val::Px(38.0),
                            padding: UiRect::horizontal(Val::Px(12.0)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        theme::R_SM,
                    )
                };
                let group = || {
                    (
                        ShelfMenuGroup,
                        Node {
                            flex_direction: FlexDirection::Column,
                            flex_wrap: FlexWrap::Wrap,
                            align_content: AlignContent::FlexStart,
                            column_gap: Val::Px(3.0),
                            row_gap: Val::Px(3.0),
                            ..default()
                        },
                    )
                };
                let caption = |words: &'static str| {
                    (
                        theme::label(&fonts, words, theme::XS, Weight::Bold, theme::TEXT_3),
                        Node {
                            width: Val::Px(MENU_ROW_W),
                            padding: UiRect::new(Val::Px(12.0), Val::Px(0.0), Val::Px(4.0), Val::Px(2.0)),
                            ..default()
                        },
                        Pickable::IGNORE,
                    )
                };
                let words = |w: &'static str| {
                    (theme::label(&fonts, w, theme::SM, Weight::Semibold, theme::TEXT), Pickable::IGNORE)
                };
                list.spawn(group()).with_children(|g| {
                    g.spawn(caption("ORDER"));
                    for (order, label, tip) in ORDERS {
                        g.spawn((row(), OrderTab(order), crate::ui::onboarding::Tip::Text(label, tip))).with_children(
                            |r| {
                                r.spawn(words(label));
                            },
                        );
                    }
                });
                list.spawn(group()).with_children(|g| {
                    g.spawn(caption("SHOW"));
                    for (cat, label) in TABS {
                        g.spawn((row(), CategoryTab(cat))).with_children(|r| {
                            r.spawn(words(label));
                        });
                    }
                });
            });
        });
}

/// Opens and closes the category list, under (or rather over) its button.
#[allow(clippy::type_complexity)]
pub fn shelf_menu_system(
    mut menu: ResMut<ShelfMenu>,
    opener: Query<(), (With<Clicked>, With<ShelfCategoryButton>)>,
    backdrop_tap: Query<(), (With<Clicked>, With<ShelfMenuBackdrop>)>,
    chosen: Query<(), (With<Clicked>, Or<(With<CategoryTab>, With<OrderTab>)>)>,
    button: Query<(&ComputedNode, &UiGlobalTransform), With<ShelfCategoryButton>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut backdrop: Query<&mut Node, (With<ShelfMenuBackdrop>, Without<ShelfCategoryMenu>, Without<ShelfMenuGroup>)>,
    mut list: Query<(&mut Node, &ComputedNode), (With<ShelfCategoryMenu>, Without<ShelfMenuBackdrop>)>,
    mut groups: Query<&mut Node, (With<ShelfMenuGroup>, Without<ShelfCategoryMenu>, Without<ShelfMenuBackdrop>)>,
) {
    if !opener.is_empty() {
        menu.0 = !menu.0;
    } else if menu.0 && (!backdrop_tap.is_empty() || !chosen.is_empty()) {
        menu.0 = false;
    }
    if let Ok(mut n) = backdrop.single_mut() {
        let d = if menu.0 { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    if !menu.0 {
        return;
    }
    // just above its button, lined up with it, and kept on screen across
    let (Ok((cn, gt)), Ok(w), Ok((mut n, menu_cn))) = (button.single(), windows.single(), list.single_mut()) else {
        return;
    };
    let k = cn.inverse_scale_factor();
    let top_left = (gt.translation - cn.size * 0.5) * k;
    let scale = ui_scale.0.max(0.01);
    let (screen_w, screen_h) = (w.width() / scale, w.height() / scale);
    let menu_w = menu_cn.size.x * menu_cn.inverse_scale_factor();
    let x = top_left.x.min(screen_w - menu_w - 4.0).max(4.0);
    let (left, bottom) = (Val::Px(x), Val::Px(screen_h - top_left.y + 4.0));
    // no taller than the room between the header and its button: a group wraps into a
    // second column when it is short
    let room = (top_left.y - theme::HEADER_H - 8.0).max(140.0);
    if n.left != left || n.bottom != bottom {
        n.left = left;
        n.bottom = bottom;
    }
    let max_h = Val::Px(room - 12.0);
    for mut g in &mut groups {
        if g.max_height != max_h {
            g.max_height = max_h;
        }
    }
}

/// Marks a category tab button.
#[derive(Component)]
pub struct CategoryTab(pub InvCategory);

/// The shelf's search: what is typed, and whether typing goes to it.
#[derive(Resource, Default, Debug, Clone)]
pub struct ShelfSearch {
    pub typing: bool,
    pub text: String,
}

impl ShelfSearch {
    /// Whether a substance matches what is typed (names and formulas, any case).
    pub fn matches(&self, sub: &crate::data::substances::Substance) -> bool {
        let q = self.text.trim().to_lowercase();
        q.is_empty() || sub.name.to_lowercase().contains(&q) || sub.formula.to_lowercase().contains(&q)
    }
}

/// Which search box the on-screen keyboard is typing into (a phone's keyboard types into
/// one text field; on a desktop, typing arrives as key presses and this stays None).
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypingBox {
    #[default]
    None,
    Shelf,
    Codex,
    Reactions,
    Lessons,
    Tree,
}

/// The shelf's search box, its text and its clear button.
#[derive(Component)]
pub struct ShelfSearchBox;
#[derive(Component)]
pub struct ShelfSearchText;
/// "Clear": beside the box while it holds something.
#[derive(Component)]
pub struct ShelfSearchClear;
/// "SHELF", or "KIT" while a target's kit is showing.
#[derive(Component)]
pub struct ShelfTitle;
/// The shelf's header: its title, the category dropdown and the search, then the how-to
/// line and the Library button. One row, held either way.
#[derive(Component)]
pub struct ShelfHead;
/// The search box's narrowest: the header gives way around it before it shrinks further.
const SEARCH_MIN_W: f32 = 110.0;

/// The shelf header's height.
pub const SHELF_HEAD_H: f32 = 46.0;

/// Which category the inventory is currently filtered to. Also a Resource.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InvCategory {
    #[default]
    All,
    Elements,
    Compounds,
    Acids,
    Bases,
    Metals,
    Gas,
    Liquid,
    Solid,
    /// Locked previews from later stages (the Substance Library only; never on the shelf).
    Coming,
}

impl InvCategory {
    /// The shelf's word for it.
    pub fn label(self) -> &'static str {
        TABS.iter().find(|(c, _)| *c == self).map(|(_, l)| *l).unwrap_or("All")
    }
}

const TABS: [(InvCategory, &str); 9] = [
    (InvCategory::All, "All"),
    (InvCategory::Elements, "Elements"),
    (InvCategory::Compounds, "Compounds"),
    (InvCategory::Acids, "Acids"),
    (InvCategory::Bases, "Bases"),
    (InvCategory::Metals, "Metals"),
    (InvCategory::Gas, "Gas"),
    (InvCategory::Liquid, "Liquid"),
    (InvCategory::Solid, "Solid"),
];

/// The order the shelf lays out what it shows (the shelf only). Also a Resource.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShelfOrder {
    /// Elements by atomic number, then compounds.
    #[default]
    Periodic,
    /// The latest discoveries first.
    Newest,
    /// What the most recipes in the game take, first.
    MostUses,
    /// What the most recipes still to discover take, first: those that make something not
    /// found yet.
    UsesLeft,
}

impl ShelfOrder {
    /// Its word on the category button (none for the usual order).
    pub fn short(self) -> Option<&'static str> {
        match self {
            ShelfOrder::Periodic => None,
            ShelfOrder::Newest => Some("Newest"),
            ShelfOrder::MostUses => Some("Most uses"),
            ShelfOrder::UsesLeft => Some("Uses left"),
        }
    }
}

/// The orders in the list: name, and what the hover says.
const ORDERS: [(ShelfOrder, &str, &str); 4] = [
    (ShelfOrder::Periodic, "Periodic", "Elements by atomic number, then compounds."),
    (ShelfOrder::Newest, "Newest first", "Your latest discoveries first."),
    (
        ShelfOrder::MostUses,
        "Most uses",
        "What the most recipes in the game take, first: every recipe it goes into, counted.",
    ),
    (
        ShelfOrder::UsesLeft,
        "Most uses left",
        "What you'll need most for the rest, first: the recipes it goes into that still make something you haven't found.",
    ),
];

/// Counts the distinct element symbols in a formula string, e.g.
/// "H2" -> 1 (H), "NaCl" -> 2 (Na, Cl), "(NH4)2CO3" -> 4 (N,H,C,O), "C" -> 1.
/// A substance is an "element" when this is exactly 1.
fn distinct_elements(formula: &str) -> usize {
    let mut seen = std::collections::HashSet::new();
    let bytes = formula.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_uppercase() {
            let mut sym = String::from(c);
            i += 1;
            while i < bytes.len() && (bytes[i] as char).is_ascii_lowercase() {
                sym.push(bytes[i] as char);
                i += 1;
            }
            seen.insert(sym);
        } else {
            i += 1; // digits, parentheses, charges, etc.
        }
    }
    seen.len()
}

pub fn matches_category(sub: &crate::data::substances::Substance, cat: InvCategory) -> bool {
    let is_element = distinct_elements(&sub.formula) == 1;
    match cat {
        InvCategory::All => true,
        InvCategory::Elements => is_element,
        InvCategory::Compounds => !is_element,
        InvCategory::Acids => sub.properties.contains(&Property::IsAcid),
        InvCategory::Bases => sub.properties.contains(&Property::IsBase),
        InvCategory::Metals => sub.properties.contains(&Property::IsMetal),
        InvCategory::Gas => sub.state == MatterState::Gas,
        InvCategory::Liquid => sub.state == MatterState::Liquid,
        InvCategory::Solid => sub.state == MatterState::Solid,
        InvCategory::Coming => sub.stage.is_some(),
    }
}

// --- element rendering helpers -----------------------------------------------------
const ELEMENT_SYMBOLS: [&str; 118] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl", "Ar", "K", "Ca",
    "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As", "Se", "Br", "Kr", "Rb", "Sr", "Y",
    "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In", "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce",
    "Pr", "Nd", "Pm", "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir",
    "Pt", "Au", "Hg", "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U", "Np", "Pu", "Am", "Cm",
    "Bk", "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh", "Fl", "Mc",
    "Lv", "Ts", "Og",
];

/// The single element symbol at the start of a formula ("H2" -> "H", "Na" -> "Na").
fn element_symbol(formula: &str) -> Option<String> {
    let bytes = formula.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_uppercase() {
            let mut sym = String::from(c);
            i += 1;
            while i < bytes.len() && (bytes[i] as char).is_ascii_lowercase() {
                sym.push(bytes[i] as char);
                i += 1;
            }
            return Some(sym);
        }
        i += 1;
    }
    None
}

fn atomic_number(sym: &str) -> Option<u32> {
    ELEMENT_SYMBOLS.iter().position(|&s| s == sym).map(|i| i as u32 + 1)
}

/// Periodic-table block tint (light on the dark UI, like a real table).
fn block_color(z: u32) -> Color {
    let f = (57..=71).contains(&z) || (89..=103).contains(&z);
    let d = (21..=30).contains(&z) || (39..=48).contains(&z) || (72..=80).contains(&z) || (104..=112).contains(&z);
    let s = matches!(z, 1 | 3 | 4 | 11 | 12 | 19 | 20 | 37 | 38 | 55 | 56 | 87 | 88);
    if f {
        Color::srgb(0.741, 0.620, 1.0) // f-block (violet)
    } else if d {
        Color::srgb(1.0, 0.851, 0.420) // d-block (gold)
    } else if s {
        Color::srgb(1.0, 0.520, 0.560) // s-block (coral)
    } else {
        Color::srgb(0.400, 0.880, 0.950) // p-block + noble (cyan)
    }
}

pub fn spawn_inventory_panel(mut commands: Commands, fonts: Res<UiFonts>, assets: Res<AssetServer>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                height: Val::Px(theme::DOCK_H),
                flex_direction: FlexDirection::Column,
                border: UiRect::top(Val::Px(1.0)),
                ..default()
            },
            ShelfDock,
            BackgroundColor(theme::BG),
            BorderColor::all(theme::LINE),
            Name::new("InventoryPanel"),
        ))
        .with_children(|panel| {
            // the grip on the top edge: drag it to share the screen between bench and shelf
            panel
                .spawn((
                    ShelfGrip,
                    // lit under the pointer like any button, but dragged, never focused
                    theme::button(
                        theme::Kind::Ghost,
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(-13.0),
                            left: Val::Percent(50.0),
                            margin: UiRect::left(Val::Px(-34.0)),
                            width: Val::Px(68.0),
                            height: Val::Px(26.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        99.0,
                    ),
                    crate::ui::focus::NoFocus,
                    // over the bench's edge as well as the shelf's (under every pop-up)
                    GlobalZIndex(550),
                    Pickable::default(),
                    crate::ui::onboarding::Tip::Text("Resize", "Drag up for a bigger shelf, down for a bigger bench."),
                    Name::new("ShelfGrip"),
                ))
                .observe(grip_drag_start)
                .observe(grip_drag)
                .observe(grip_drag_end)
                .with_children(|g| {
                    g.spawn((
                        Node {
                            width: Val::Px(52.0),
                            height: Val::Px(14.0),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(theme::SURFACE),
                        BorderColor::all(theme::LINE_STRONG),
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        Node {
                            width: Val::Px(26.0),
                            height: Val::Px(3.0),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            ..default()
                        },
                        BackgroundColor(theme::TEXT_3),
                        Pickable::IGNORE,
                    ));
                });
            // --- shelf header: title, category, search; the how-to line and Library ---
            panel
                .spawn((
                    ShelfHead,
                    // too narrow for it all, Clear, Library and Pin keep their icons, then the
                    // title its flask, then the category list its arrow
                    theme::FitRow::default(),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(SHELF_HEAD_H),
                        flex_shrink: 0.0,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                        ..default()
                    },
                    Name::new("InventoryTabs"),
                ))
                .with_children(|bar| {
                    bar.spawn(Node {
                        align_items: AlignItems::Center,
                        flex_shrink: 0.0,
                        column_gap: Val::Px(7.0),
                        ..default()
                    })
                    .with_children(|t| {
                        t.spawn(theme::icon(&assets, "flask", 16.0, theme::CYAN));
                        t.spawn((
                            ShelfTitle,
                            theme::GivesWay(2),
                            theme::label(&fonts, "SHELF", theme::XS, Weight::Bold, theme::TEXT_2),
                        ));
                    });
                    // the category: a dropdown
                    bar.spawn((
                        theme::button(
                            theme::Kind::Secondary,
                            Node {
                                height: Val::Px(34.0),
                                padding: UiRect::new(Val::Px(12.0), Val::Px(9.0), Val::Px(0.0), Val::Px(0.0)),
                                column_gap: Val::Px(7.0),
                                align_items: AlignItems::Center,
                                flex_shrink: 0.0,
                                ..default()
                            },
                            theme::R_MD,
                        ),
                        ShelfCategoryButton,
                        crate::ui::onboarding::Tip::Text(
                            "Order and show",
                            "Pick the order of the shelf, and which substances it shows.",
                        ),
                    ))
                    .with_children(|b| {
                        // what it shows, and under it the order when it isn't the usual one
                        b.spawn((
                            theme::GivesWay(3),
                            Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(0.0), ..default() },
                            Pickable::IGNORE,
                        ))
                        .with_children(|words| {
                            words.spawn((
                                ShelfCategoryLabel,
                                theme::label(&fonts, "All", theme::SM, Weight::Semibold, theme::TEXT),
                                TextLayout::no_wrap(),
                                Pickable::IGNORE,
                            ));
                            words.spawn((
                                ShelfOrderLabel,
                                theme::label(&fonts, "", theme::XS, Weight::Semibold, theme::CYAN),
                                TextLayout::no_wrap(),
                                Node { display: Display::None, margin: UiRect::top(Val::Px(-2.0)), ..default() },
                                Pickable::IGNORE,
                            ));
                        });
                        b.spawn(theme::icon_down(&assets, 12.0, theme::TEXT_2));
                    });
                    // the search: tap to type (a phone's keyboard comes up), the x clears it
                    bar.spawn((
                        theme::button(
                            theme::Kind::Secondary,
                            Node {
                                height: Val::Px(34.0),
                                min_width: Val::Px(SEARCH_MIN_W),
                                max_width: Val::Px(360.0),
                                flex_grow: 1.0,
                                flex_shrink: 1.0,
                                padding: UiRect::new(Val::Px(10.0), Val::Px(3.0), Val::Px(0.0), Val::Px(0.0)),
                                column_gap: Val::Px(7.0),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            99.0,
                        ),
                        ShelfSearchBox,
                        theme::Shrinks(SEARCH_MIN_W),
                        crate::ui::onboarding::Tip::Text(
                            "Search the shelf",
                            "Tap and type part of a name or a formula.",
                        ),
                    ))
                    .with_children(|b| {
                        b.spawn(theme::icon(&assets, "search", 14.0, theme::TEXT_3));
                        b.spawn((
                            ShelfSearchText,
                            theme::label(&fonts, "Search", theme::SM, Weight::Regular, theme::TEXT_3),
                            TextLayout::no_wrap(),
                            Node { flex_grow: 1.0, overflow: Overflow::clip(), ..default() },
                            Pickable::IGNORE,
                        ));
                    });
                    // Clear: a full-size button beside the box, while there is something to clear
                    bar.spawn((
                        theme::button(
                            theme::Kind::Secondary,
                            Node {
                                height: Val::Px(34.0),
                                padding: UiRect::new(Val::Px(10.0), Val::Px(12.0), Val::Px(0.0), Val::Px(0.0)),
                                column_gap: Val::Px(6.0),
                                align_items: AlignItems::Center,
                                flex_shrink: 0.0,
                                display: Display::None,
                                ..default()
                            },
                            theme::R_MD,
                        ),
                        ShelfSearchClear,
                        crate::ui::onboarding::Tip::Text("Clear", "Clear the search."),
                    ))
                    .with_children(|x| {
                        x.spawn(theme::icon(&assets, "close", 14.0, theme::TEXT));
                        x.spawn((
                            theme::GivesWay(1),
                            theme::label(&fonts, "Clear", theme::SM, Weight::Semibold, theme::TEXT),
                            Pickable::IGNORE,
                        ));
                    });
                    crate::ui::detail_panel::spawn_selection_bar(bar, &fonts, &assets);
                });

            // --- scrolling viewport ---
            panel
                .spawn((
                    InventoryScroll,
                    ScrollPosition::default(),
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        overflow: Overflow::scroll_y(),
                        padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(2.0), Val::Px(10.0)),
                        ..default()
                    },
                    Name::new("InventoryScroll"),
                ))
                .with_children(|scroll| {
                    scroll.spawn((
                        InventoryContent,
                        VirtualList::new(TILE, Vec2::splat(TILE_GAP)).stretched(),
                        // clipped below, so a label spilling out of the last row's tiles never
                        // lengthens the scroll: the shelf's extent is the grid and nothing else
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(0.0),
                            flex_shrink: 0.0,
                            overflow: Overflow::clip_y(),
                            ..default()
                        },
                        Name::new("InventoryContent"),
                    ));
                });
        });
}

/// A shelf tile's resting colours, so hover and selection can light it up and put it back.
#[derive(Component)]
pub struct ShelfTile {
    pub border: Color,
    pub bg: Color,
}

impl ShelfTile {
    /// (background, border) for a tile that is hovered and/or selected. The selection is
    /// white (with an outline, see `shelf_selection_outline_system`): no element tile,
    /// whatever its block colour, looks like it.
    pub fn look(&self, hovered: bool, selected: bool) -> (Color, Color) {
        if selected {
            (theme::mix(self.bg, theme::TEXT, 0.12), theme::TEXT)
        } else if hovered {
            (theme::mix(self.bg, theme::TEXT, 0.05), theme::CYAN.with_alpha(0.8))
        } else {
            (self.bg, self.border)
        }
    }
}

pub fn shelf_hover_system(
    mut q: Query<(&Hovered, &ShelfTile, &Ingredient, &mut BorderColor, &mut BackgroundColor), Changed<Hovered>>,
    selected: Res<crate::ui::detail_panel::SelectedSubstance>,
) {
    for (h, tile, ing, mut border, mut bg) in &mut q {
        let (b, c) = tile.look(h.get(), selected.0 == Some(ing.id));
        bg.0 = b;
        *border = BorderColor::all(c);
    }
}

/// The selected tile wears a white outline as well as its white edge (a dragged tile's
/// outline belongs to the drag).
pub fn shelf_selection_outline_system(
    selected: Res<crate::ui::detail_panel::SelectedSubstance>,
    mut tiles: Query<(&Ingredient, &mut Outline), (With<ShelfTile>, Without<DragGhost>)>,
) {
    for (ing, mut outline) in &mut tiles {
        let want = if selected.0 == Some(ing.id) {
            Outline { width: Val::Px(2.0), offset: Val::Px(2.0), color: theme::TEXT }
        } else {
            Outline { width: Val::Px(0.0), offset: Val::Px(0.0), color: Color::NONE }
        };
        if outline.color != want.color || outline.width != want.width {
            *outline = want;
        }
    }
}

/// The shelf's search box: a tap starts typing into it (and brings up a phone's keyboard),
/// another tap, Enter or Esc (see shell::escape_system) stops, and so does putting a phone's
/// keyboard away (its own key, or Back); Clear empties it. Typing letters and digits adds to
/// it, Backspace takes away. With a phone's keyboard up the shelf sits on it
/// (fit_dock_system), Clear empties the box and carries on typing, and each result tapped
/// goes into the selected vessel (detail_panel).
#[allow(clippy::too_many_arguments)]
pub fn shelf_search_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut search: ResMut<ShelfSearch>,
    mut typing_box: ResMut<TypingBox>,
    views: (
        Res<crate::ui::codex::CodexState>,
        Res<crate::ui::reaction_library::ReactionLibState>,
        Res<crate::ui::tech_tree::TechTreeState>,
        Res<crate::ui::curriculum::CurriculumState>,
    ),
    pressed: (Query<(), (With<Clicked>, With<ShelfSearchBox>)>, Query<(), (With<Clicked>, With<ShelfSearchClear>)>),
    keyboard: (Res<crate::platform::SoftKeyboard>, Res<crate::platform::KeyboardInset>),
    mut keyboard_was_up: Local<bool>,
    mut text_q: Query<(&mut Text, &mut TextColor), With<ShelfSearchText>>,
    mut clear_q: Query<&mut Node, With<ShelfSearchClear>>,
    mut bar_q: Query<
        &mut Node,
        (
            Or<(With<crate::ui::detail_panel::SelectionOpenButton>, With<crate::ui::detail_panel::SelectionPinButton>)>,
            Without<ShelfSearchClear>,
        ),
    >,
) {
    let (soft, inset) = keyboard;
    let (boxes, clears) = pressed;
    if !clears.is_empty() {
        search.text.clear();
        search.typing = soft.0 && search.typing;
        if search.typing {
            crate::platform::keyboard_show("");
        }
    } else if !boxes.is_empty() {
        search.typing = !search.typing;
        if search.typing {
            crate::platform::keyboard_show(&search.text);
        }
    }
    // a phone's keyboard put away (its own key, or Back) ends the typing; the results stay
    if search.typing && soft.0 {
        if inset.0 > 1.0 {
            *keyboard_was_up = true;
        } else if *keyboard_was_up {
            search.typing = false;
        }
    }
    if !search.typing {
        *keyboard_was_up = false;
    }
    let (codex, rlib, tree, learn) = views;
    if search.typing && (codex.open || rlib.open || tree.open || learn.open) {
        search.typing = false;
    }
    if search.typing {
        let (text, enter) = crate::ui::codex::typed(&search.text, &keys, crate::platform::keyboard_text());
        if enter {
            search.typing = false;
        }
        if text != search.text {
            search.text = text;
        }
    }
    // the on-screen keyboard follows the box it is typing for
    let want = if search.typing {
        TypingBox::Shelf
    } else if *typing_box == TypingBox::Shelf {
        TypingBox::None
    } else {
        *typing_box
    };
    if *typing_box != want {
        if want == TypingBox::None {
            crate::platform::keyboard_hide();
        }
        *typing_box = want;
    }
    if !(search.is_changed() || soft.is_changed()) {
        return;
    }
    // on a phone's keyboard the shelf header keeps to the box and Clear
    let on_keys = soft.0 && search.typing;
    for mut n in &mut bar_q {
        let d = if on_keys { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
    if let Ok((mut t, mut c)) = text_q.single_mut() {
        let (text, color) = match (search.typing, search.text.is_empty()) {
            (true, _) => (format!("{}|", search.text), theme::TEXT),
            (false, true) => ("Search".to_string(), theme::TEXT_3),
            (false, false) => (search.text.clone(), theme::TEXT),
        };
        t.0 = text;
        c.0 = color;
    }
    if let Ok(mut n) = clear_q.single_mut() {
        let d = if search.text.is_empty() { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
}

pub(crate) fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        s.chars().take(n - 1).collect::<String>() + "…"
    } else {
        s.to_string()
    }
}

/// Shelf order: elements by atomic number, then compounds by id.
fn shelf_key(s: &crate::data::substances::Substance) -> (u8, u32) {
    match &s.element_info {
        Some(ei) => (0u8, ei.atomic_number),
        None => (1u8, s.id),
    }
}

/// How many recipes take each substance in: all the game's, or (given the progress) only
/// those still to discover, that make something not found yet. A recipe that takes a
/// substance twice counts once.
pub fn uses_counts(
    db: &crate::resources::recipe_database::RecipeDatabase,
    left: Option<&PlayerProgress>,
) -> std::collections::HashMap<u32, u32> {
    let mut out = std::collections::HashMap::new();
    for r in &db.authored {
        if let Some(progress) = left {
            let new = |id: u32| !progress.discovered.contains(&id) && !db.transient.contains(&id);
            if !r.products.iter().any(|s| new(s.substance_id)) {
                continue;
            }
        }
        let mut ids: Vec<u32> = r.reactants.iter().map(|s| s.substance_id).collect();
        ids.sort_unstable();
        ids.dedup();
        for id in ids {
            *out.entry(id).or_insert(0) += 1;
        }
    }
    out
}

/// Keeps the shelf's list in step with the discovered set and the category. A new category
/// or tile layout rebuilds it; a discovery only adds the new ids (popping in if they are in
/// sight), so a shelf of a thousand tiles never rebuilds just because one more turned up.
/// Which tiles are built at all is the window's business (`shelf_window_system`).
#[allow(clippy::too_many_arguments)]
pub fn populate_inventory_system(
    mut commands: Commands,
    game_data: Res<GameData>,
    substances_assets: Res<Assets<Substances>>,
    mut content_query: Query<&mut VirtualList, With<InventoryContent>>,
    mut tabs: Query<(Option<&CategoryTab>, Option<&OrderTab>, &mut theme::Skin)>,
    mut labels: (
        Query<&mut Text, (With<ShelfCategoryLabel>, Without<ShelfTitle>, Without<ShelfOrderLabel>)>,
        Query<(&mut Text, &mut Node), (With<ShelfOrderLabel>, Without<ShelfTitle>, Without<ShelfCategoryLabel>)>,
    ),
    settings: Option<Res<crate::ui::settings::Settings>>,
    mut scroll_q: Query<&mut ScrollPosition, With<InventoryScroll>>,
    progress: Res<PlayerProgress>,
    shown: (Res<InvCategory>, Res<ShelfOrder>),
    recipe_db: Option<Res<crate::resources::recipe_database::RecipeDatabase>>,
    dragging: Query<(), With<DragGhost>>,
    narrowing: (Res<ShelfSearch>, Res<crate::ui::hint::HintState>),
    mut title_q: Query<
        (&mut Text, &mut TextColor),
        (With<ShelfTitle>, Without<ShelfCategoryLabel>, Without<ShelfOrderLabel>),
    >,
    mut layout: Local<Option<(InvCategory, ShelfOrder, bool, String, Option<u32>)>>,
    mut pending: Local<bool>,
) {
    // Wait for the authored layer to be applied and the save/start set to be loaded.
    if recipe_db.is_none() || !progress.ready {
        return;
    }
    let Some(substances) = substances_assets.get(&game_data.substances) else {
        return;
    };
    let names_first = settings.as_ref().is_some_and(|s| s.names_first);
    // while a target is chosen the shelf is its kit (unless the kit is switched off)
    let (search, hint) = narrowing;
    let (filter, order) = (*shown.0, *shown.1);
    let kit = hint.shelf_kit(settings.as_deref());
    let kit_ids: Option<std::collections::HashSet<u32>> = kit.map(|k| k.shelf().collect());
    let key = (filter, order, names_first, search.text.trim().to_lowercase(), kit.map(|k| k.target));
    let rebuild = layout.as_ref() != Some(&key);
    // a discovery changes these orders (the newest, what is left to make), so the list is
    // laid out again
    let reorder = order != ShelfOrder::Periodic && progress.is_changed();
    if !(rebuild || reorder || progress.is_changed() || *pending) {
        return;
    }
    let Ok(mut list) = content_query.single_mut() else {
        return;
    };

    let mut items: Vec<_> = substances
        .0
        .values()
        .filter(|s| {
            // a transient is used the moment it is made: there's nothing to keep
            progress.discovered.contains(&s.id)
                && !s.is_transient()
                && matches_category(s, filter)
                && search.matches(s)
                && kit_ids.as_ref().is_none_or(|k| k.contains(&s.id))
        })
        .collect();
    // pinned first, in the order they were pinned
    let pin =
        |s: &crate::data::substances::Substance| progress.pinned.iter().position(|&p| p == s.id).unwrap_or(usize::MAX);
    match order {
        ShelfOrder::Newest => {
            let rank = progress.recency();
            items.sort_by_key(|s| (pin(s), std::cmp::Reverse(rank.get(&s.id).copied().unwrap_or(0)), shelf_key(s)));
        }
        ShelfOrder::MostUses | ShelfOrder::UsesLeft => {
            let left = order == ShelfOrder::UsesLeft;
            let uses = recipe_db.as_deref().map(|db| uses_counts(db, left.then_some(&*progress)));
            let uses = uses.unwrap_or_default();
            items.sort_by_key(|s| (pin(s), std::cmp::Reverse(uses.get(&s.id).copied().unwrap_or(0)), shelf_key(s)));
        }
        ShelfOrder::Periodic => items.sort_by_key(|s| (pin(s), shelf_key(s))),
    }
    if let Ok((mut t, mut c)) = title_q.single_mut() {
        let (text, color) = if kit.is_some() { ("KIT", theme::GOLD) } else { ("SHELF", theme::TEXT_2) };
        if t.0 != text {
            t.0 = text.to_string();
            c.0 = color;
        }
    }
    let ids: Vec<u32> = items.iter().map(|s| s.id).collect();
    let wanted: std::collections::HashSet<u32> = ids.iter().copied().collect();
    let gone = list.ids().iter().any(|id| !wanted.contains(id));

    // Removing tiles (a new game) or rebuilding despawns tiles, possibly one being
    // dragged: its drag would never end. Hold off until the drag is over.
    if (rebuild || reorder || gone) && !dragging.is_empty() {
        *pending = true;
        return;
    }
    *pending = false;

    if rebuild || reorder {
        // A new category, search or kit: jump back to the top so a short list doesn't open
        // parked below its content.
        if layout.as_ref().is_some_and(|l| l.0 != key.0 || l.1 != key.1 || l.3 != key.3 || l.4 != key.4) {
            for mut sp in &mut scroll_q {
                sp.0.y = 0.0;
            }
        }
        // laid out again because a discovery jumped the queue: the newcomers still pop in
        let had: std::collections::HashSet<u32> =
            if reorder && !rebuild { list.ids().iter().copied().collect() } else { Default::default() };
        *layout = Some(key);
        for (cat, ord, mut skin) in &mut tabs {
            let active = cat.is_some_and(|c| c.0 == filter) || ord.is_some_and(|o| o.0 == order);
            if (cat.is_some() || ord.is_some()) && skin.active != active {
                skin.active = active;
            }
        }
        let (cat_label, order_label) = (&mut labels.0, &mut labels.1);
        if let Ok(mut t) = cat_label.single_mut() {
            if t.0 != filter.label() {
                t.0 = filter.label().to_string();
            }
        }
        if let Ok((mut t, mut n)) = order_label.single_mut() {
            let (words, display) = match order.short() {
                Some(o) => (o, Display::Flex),
                None => ("", Display::None),
            };
            if t.0 != words {
                t.0 = words.to_string();
            }
            if n.display != display {
                n.display = display;
            }
        }
        for e in list.clear() {
            commands.entity(e).despawn();
        }
        let fresh: Vec<u32> =
            if had.is_empty() { Vec::new() } else { ids.iter().copied().filter(|id| !had.contains(id)).collect() };
        list.set(ids, fresh);
        info!("Inventory: {} shown ({:?}, {:?}), {} discovered", items.len(), filter, order, progress.discovered.len());
        return;
    }

    let had: std::collections::HashSet<u32> = list.ids().iter().copied().collect();
    let fresh: Vec<u32> = ids.iter().copied().filter(|id| !had.contains(id)).collect();
    list.set(ids, fresh);
}

/// Builds the shelf tiles in sight (and a screen either side), drops those far out of it,
/// and keeps the built ones in their cells and in shelf order. Cheap when nothing moved.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn shelf_window_system(
    mut commands: Commands,
    game_data: Res<GameData>,
    substances_assets: Res<Assets<Substances>>,
    settings: Option<Res<crate::ui::settings::Settings>>,
    look: (Res<UiFonts>, Res<AssetServer>),
    focus: Option<Res<crate::ui::focus::KeyFocus>>,
    mut content_q: Query<(Entity, &mut VirtualList, &mut Node, &ComputedNode), With<InventoryContent>>,
    scroll_q: Query<(&ComputedNode, &ScrollPosition), With<InventoryScroll>>,
    mut tiles: Query<&mut Node, (With<ShelfTile>, Without<InventoryContent>)>,
    busy: Query<(), (With<ShelfTile>, Or<(With<DragGhost>, With<Swiping>)>)>,
) {
    let (fonts, asset_server) = look;
    let Ok((content, mut list, mut node, cn)) = content_q.single_mut() else {
        return;
    };
    let Ok((view, scroll)) = scroll_q.single() else {
        return;
    };
    let Some(substances) = substances_assets.get(&game_data.substances) else {
        return;
    };
    let focused = focus.and_then(|f| f.entity);
    // a tile being dragged, swiped or focused stays built wherever it scrolls to
    let keep = |e: Entity| Some(e) == focused || busy.contains(e);
    let width = cn.size.x * cn.inverse_scale_factor();
    let view_h = view.size.y * view.inverse_scale_factor();
    let Some(pass) = list.plan(width, view_h, scroll.0.y, keep) else {
        return;
    };
    if node.height != Val::Px(pass.height) {
        node.height = Val::Px(pass.height);
    }
    for e in &pass.drop {
        commands.entity(*e).despawn();
    }
    for (e, at) in &pass.moves {
        if let Ok(mut n) = tiles.get_mut(*e) {
            n.left = Val::Px(at.x);
            n.top = Val::Px(at.y);
        }
    }
    // the tiles widen to fill the row, so the shelf has no strip left over at its right
    let w = Val::Px(pass.cell_w);
    for e in list.order() {
        if let Ok(mut n) = tiles.get_mut(e) {
            if n.width != w {
                n.width = w;
            }
        }
    }
    let names_first = settings.as_ref().is_some_and(|s| s.names_first);
    let mut popped = 0;
    for (id, at, fresh) in &pass.build {
        let Some(sub) = substances.0.get(id) else { continue };
        let e = spawn_shelf_tile(&mut commands, sub, names_first, &fonts, &asset_server, *at, pass.cell_w);
        if *fresh {
            commands.entity(e).insert((PopIn::new(popped as f32 * 0.06), NewGlow::default()));
            popped += 1;
        }
        list.record(*id, e, *at);
    }
    if !pass.build.is_empty() || !pass.drop.is_empty() {
        commands.entity(content).replace_children(&list.order());
    }
}

/// Scrolls the shelf so the tile for `id` comes into sight (the window builds it a frame
/// later). False when that substance is not on the shelf under the current category.
pub fn reveal_on_shelf(world: &mut World, id: u32) -> bool {
    let Some(y) = world
        .query_filtered::<(&VirtualList, &ComputedNode), With<InventoryContent>>()
        .iter(world)
        .next()
        .and_then(|(list, cn)| list.offset_of(id, cn.size.x * cn.inverse_scale_factor()))
    else {
        return false;
    };
    for mut sp in world.query_filtered::<&mut ScrollPosition, With<InventoryScroll>>().iter_mut(world) {
        sp.0.y = (y - TILE_GAP).max(0.0);
    }
    true
}

/// One shelf tile, not yet parented, placed at `at` in the shelf's grid and `width` wide (the
/// grid widens its cells to fill the row): a periodic-table card for an element, the drawn
/// structure with formula and name for a compound.
pub fn spawn_shelf_tile(
    commands: &mut Commands,
    sub: &crate::data::substances::Substance,
    names_first: bool,
    fonts: &UiFonts,
    asset_server: &AssetServer,
    at: Vec2,
    width: f32,
) -> Entity {
    let ingredient = Ingredient {
        id: sub.id,
        name: sub.name.clone(),
        formula: sub.formula.clone(),
        state: sub.state,
        properties: sub.properties.clone(),
        amount: 1,
    };
    let label = ingredient.label();
    let symbol = element_symbol(&sub.formula);
    let is_element = symbol.is_some() && distinct_elements(&sub.formula) == 1;
    let block = if is_element {
        let z = sub
            .element_info
            .as_ref()
            .map(|e| e.atomic_number)
            .or_else(|| symbol.as_deref().and_then(atomic_number))
            .unwrap_or(0);
        Some(block_color(z))
    } else {
        None
    };
    // an element's block colour is in its tint and its symbol; its edge stays neutral like
    // every other tile's, so only the selection ever has a lit edge
    let (bg, border) = match block {
        Some(c) => (theme::mix(theme::RAISED, c, 0.10), theme::LINE),
        None => (theme::RAISED, theme::LINE),
    };
    commands
        .spawn((
            ingredient,
            Draggable,
            ShelfTile { border, bg },
            crate::ui::onboarding::Tip::Substance(sub.id),
            Hovered::default(),
            Node {
                border_radius: BorderRadius::all(Val::Px(theme::R_MD)),
                position_type: PositionType::Absolute,
                left: Val::Px(at.x),
                top: Val::Px(at.y),
                width: Val::Px(width),
                height: Val::Px(TILE.y),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(Val::Px(4.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .with_children(|item| {
            if let Some(c) = block {
                let sym = symbol.clone().unwrap_or_default();
                let ei = sub.element_info.as_ref();
                let z = ei.map(|e| e.atomic_number).or_else(|| atomic_number(&sym));
                let weight = ei.map(|e| e.atomic_weight).unwrap_or(sub.molar_mass_g_mol);
                item.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::horizontal(Val::Px(3.0)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|top| {
                    top.spawn((
                        theme::label(fonts, z.map(|z| z.to_string()).unwrap_or_default(), 10.0, Weight::Semibold, c),
                        Pickable::IGNORE,
                    ));
                    top.spawn((
                        theme::label(fonts, format!("{:.2}", weight), 9.0, Weight::Regular, theme::TEXT_3),
                        Pickable::IGNORE,
                    ));
                });
                item.spawn((theme::label(fonts, sym, 30.0, Weight::Semibold, c), Pickable::IGNORE));
                item.spawn((
                    theme::label(fonts, short(&sub.name, 13), theme::XS, Weight::Regular, theme::TEXT),
                    Pickable::IGNORE,
                ));
            } else {
                // compound: the drawn structure (white on transparent), then formula and name
                item.spawn((
                    ImageNode::new(asset_server.load(format!("structures/{}.png", sub.id))),
                    Node { width: Val::Px(54.0), height: Val::Px(54.0), ..default() },
                    Pickable::IGNORE,
                ));
                let size = match sub.formula.chars().count() {
                    0..=8 => 14.0,
                    9..=12 => 11.5,
                    _ => 9.5,
                };
                // names stay readable on a phone: never below 11 px, in near-white
                let name = short(&sub.name, 14);
                if names_first {
                    item.spawn((theme::label(fonts, name, 12.0, Weight::Semibold, theme::TEXT), Pickable::IGNORE));
                    item.spawn((
                        Text::new(label),
                        TextFont { font: fonts.main.clone().into(), font_size: FontSize::Px(11.0), ..default() },
                        TextColor(theme::TEXT_2),
                        Node { max_width: Val::Px(80.0), ..default() },
                        Pickable::IGNORE,
                    ));
                } else {
                    item.spawn((
                        Text::new(label),
                        TextFont { font: fonts.semibold.clone().into(), font_size: FontSize::Px(size), ..default() },
                        TextColor(theme::TEXT),
                        Node { max_width: Val::Px(80.0), ..default() },
                        Pickable::IGNORE,
                    ));
                    item.spawn((theme::label(fonts, name, theme::XS, Weight::Regular, theme::TEXT), Pickable::IGNORE));
                }
            }
            // pinned (shelf_pin_badge_system shows it): a gold pin in the top corner
            item.spawn((
                ShelfPinBadge,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(3.0),
                    right: Val::Px(3.0),
                    width: Val::Px(17.0),
                    height: Val::Px(17.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(Val::Px(99.0)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(theme::BG),
                Pickable::IGNORE,
            ))
            .with_children(|b| {
                b.spawn(theme::icon(asset_server, "pinned", 12.0, theme::GOLD));
            });
        })
        .id()
}

/// The pin in a shelf tile's corner, showing while its substance is pinned.
#[derive(Component)]
pub struct ShelfPinBadge;

/// Shows the pin on pinned substances' tiles (as tiles are built, and as pins change).
pub fn shelf_pin_badge_system(
    progress: Res<PlayerProgress>,
    tiles: Query<(&Ingredient, &Children), With<ShelfTile>>,
    new_tiles: Query<(), Added<ShelfTile>>,
    mut badges: Query<&mut Node, With<ShelfPinBadge>>,
) {
    if !progress.is_changed() && new_tiles.is_empty() {
        return;
    }
    for (ing, children) in &tiles {
        let want = if progress.pinned.contains(&ing.id) { Display::Flex } else { Display::None };
        for c in children.iter() {
            if let Ok(mut n) = badges.get_mut(c) {
                if n.display != want {
                    n.display = want;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Arrivals: new tiles and fresh products pop in
// ---------------------------------------------------------------------------------------
/// Scales a node up from small with a little overshoot, after an optional delay.
#[derive(Component)]
pub struct PopIn {
    pub t: f32,
}

impl PopIn {
    pub const DURATION: f32 = 0.32;
    /// `delay` seconds before it starts (staggers a row of arrivals)
    pub fn new(delay: f32) -> Self {
        Self { t: -delay }
    }
}

/// Left on a node whose pop-in has played (the checks read it: a pop can come and go
/// between two slow frames).
#[derive(Component)]
pub struct Popped;

/// A new shelf tile's border glows green and fades back to its usual colour.
#[derive(Component, Default)]
pub struct NewGlow {
    pub t: f32,
}

const GLOW_SECS: f32 = 2.4;

pub fn pop_in_system(
    mut commands: Commands,
    time: Res<Time>,
    mut pops: Query<(Entity, &mut PopIn, &mut UiTransform)>,
    mut glows: Query<(Entity, &mut NewGlow, &ShelfTile, &mut BorderColor, &Hovered)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut tf) in &mut pops {
        p.t += dt;
        let x = (p.t / PopIn::DURATION).clamp(0.0, 1.0);
        // ease-out-back: overshoot a little, settle at 1
        let c = 1.70158;
        let k = 1.0 + (c + 1.0) * (x - 1.0).powi(3) + c * (x - 1.0).powi(2);
        let scale = if p.t <= 0.0 { 0.35 } else { 0.35 + 0.65 * k };
        tf.scale = Vec2::splat(scale);
        if x >= 1.0 {
            tf.scale = Vec2::ONE;
            commands.entity(e).try_remove::<PopIn>().try_insert(Popped);
        }
    }
    for (e, mut g, tile, mut border, hovered) in &mut glows {
        g.t += dt;
        let a = (1.0 - g.t / GLOW_SECS).clamp(0.0, 1.0);
        if !hovered.get() {
            *border = BorderColor::all(theme::mix(tile.border, theme::GREEN, a));
        }
        if a <= 0.0 {
            commands.entity(e).try_remove::<NewGlow>();
        }
    }
}

/// Clicking a category tab sets the active filter; an order tab, the order.
pub fn category_tab_system(
    clicked: Query<&CategoryTab, (With<Clicked>, With<Button>)>,
    ordered: Query<&OrderTab, (With<Clicked>, With<Button>)>,
    mut filter: ResMut<InvCategory>,
    mut order: ResMut<ShelfOrder>,
) {
    for tab in &clicked {
        if *filter != tab.0 {
            *filter = tab.0;
        }
    }
    for tab in &ordered {
        if *order != tab.0 {
            *order = tab.0;
        }
    }
}

/// True when a formula is a single element (H2, Na, Cl2, Fe) -- shown as a periodic tile
/// rather than a structure diagram.
pub fn is_element_formula(formula: &str) -> bool {
    element_symbol(formula).is_some() && distinct_elements(formula) == 1
}

/// Periodic-block colour for a single-element formula.
pub fn element_tile_color(formula: &str) -> Color {
    let z = element_symbol(formula).as_deref().and_then(atomic_number).unwrap_or(0);
    block_color(z)
}

/// A chip's picture (the bench's overview leaves it out).
#[derive(Component)]
pub struct ChipIcon;
/// A chip's formula line (larger in the bench's overview).
#[derive(Component)]
pub struct ChipFormulaText;
/// A chip's name line (the bench's overview leaves it out).
#[derive(Component)]
pub struct ChipNameText;

/// What a chip is doing inside a vessel (the Entity is the VesselCard).
#[derive(Clone, Copy)]
pub enum ChipRole {
    Ingredient(Entity),
    Product(Entity),
    Catalyst(Entity),
}

/// One ingredient inside a vessel: a small icon (periodic tile for elements, the 2D
/// structure for compounds), the formula, the name, and the amount. Used for anything
/// dropped into a vessel and for every reaction product.
pub fn spawn_vessel_chip(
    zone: &mut ChildSpawnerCommands,
    ing: &Ingredient,
    role: ChipRole,
    fonts: &UiFonts,
    asset_server: &AssetServer,
) -> Entity {
    let accent = match role {
        ChipRole::Product(_) => theme::GREEN,
        ChipRole::Catalyst(_) => theme::GOLD,
        ChipRole::Ingredient(_) => theme::CYAN,
    };
    let mut chip_cmd = zone.spawn((
        ing.clone(),
        Node {
            border_radius: BorderRadius::all(Val::Px(theme::R_SM)),
            width: Val::Percent(100.0),
            min_height: Val::Px(34.0),
            align_items: AlignItems::Center,
            column_gap: Val::Px(7.0),
            padding: UiRect::new(Val::Px(4.0), Val::Px(6.0), Val::Px(2.0), Val::Px(2.0)),
            border: UiRect::new(Val::Px(3.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(theme::mix(theme::RAISED, accent, 0.10)),
        BorderColor {
            left: accent,
            top: accent.with_alpha(0.3),
            right: accent.with_alpha(0.3),
            bottom: accent.with_alpha(0.3),
        },
        Name::new(format!("Chip-{}", ing.name)),
    ));
    // drag a chip out to take it back, or onto another vessel to move it; a transient can't
    // be kept or carried by hand, and breaks down unless something uses it at once
    if ing.is_transient() {
        chip_cmd.insert(crate::systems::reaction_check::Decay::default());
    } else {
        chip_cmd.insert(Draggable);
    }
    // Reactants and products are InVessel (they react and get consumed); a catalyst is
    // InCatalystZone, so it's never counted as a reactant.
    match role {
        ChipRole::Ingredient(v) | ChipRole::Product(v) => {
            chip_cmd.insert(crate::components::InVessel(v));
        }
        ChipRole::Catalyst(v) => {
            chip_cmd.insert(crate::components::ui_markers::InCatalystZone(v));
        }
    }
    let chip_id = chip_cmd.id();
    let steps = matches!(role, ChipRole::Ingredient(_)) && !ing.is_transient();
    chip_cmd.with_children(|chip| {
        if is_element_formula(&ing.formula) {
            chip.spawn((
                ChipIcon,
                Node {
                    border_radius: BorderRadius::all(Val::Px(5.0)),
                    width: Val::Px(28.0),
                    height: Val::Px(28.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(theme::mix(theme::RAISED, element_tile_color(&ing.formula), 0.15)),
                Pickable::IGNORE,
            ))
            .with_children(|t| {
                t.spawn((
                    Text::new(element_symbol(&ing.formula).unwrap_or_default()),
                    TextFont { font: fonts.semibold.clone().into(), font_size: FontSize::Px(14.0), ..default() },
                    TextColor(element_tile_color(&ing.formula)),
                    Pickable::IGNORE,
                ));
            });
        } else {
            chip.spawn((
                ChipIcon,
                ImageNode::new(asset_server.load(format!("structures/{}.png", ing.id))),
                Node { width: Val::Px(28.0), height: Val::Px(28.0), ..default() },
                Pickable::IGNORE,
            ));
        }
        chip.spawn((Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, ..default() }, Pickable::IGNORE))
            .with_children(|col| {
                let formula = chip_formula_label(ing);
                col.spawn((
                    ChipFormulaText,
                    Text::new(formula),
                    TextFont { font: fonts.semibold.clone().into(), font_size: FontSize::Px(13.0), ..default() },
                    TextColor(theme::TEXT),
                    Pickable::IGNORE,
                ));
                col.spawn((
                    ChipNameText,
                    Text::new(ing.name.clone()),
                    TextFont { font: fonts.main.clone().into(), font_size: FontSize::Px(theme::XS), ..default() },
                    TextColor(theme::TEXT),
                    Node { max_width: Val::Px(130.0), ..default() },
                    Pickable::IGNORE,
                ));
            });
        if steps {
            // less and more, where amounts count (amount_stepper_system shows them)
            chip.spawn((
                AmountStepper,
                Node { display: Display::None, column_gap: Val::Px(4.0), flex_shrink: 0.0, ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|s| {
                for (delta, icon, tip) in [(-1, "minus", "One less"), (1, "plus", "One more")] {
                    s.spawn((
                        theme::button(
                            theme::Kind::Secondary,
                            Node {
                                width: Val::Px(STEP_W),
                                height: Val::Px(STEP_W),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            theme::R_SM,
                        ),
                        AmountStep { chip: chip_id, delta },
                        crate::ui::focus::NoFocus,
                        crate::ui::onboarding::Tip::Text(tip, "Amounts count in this vessel."),
                    ))
                    .observe(keep_click)
                    .observe(keep_press)
                    .observe(keep_drag_start)
                    .observe(keep_drag)
                    .observe(keep_drag_end)
                    .with_children(|b| {
                        b.spawn(theme::icon(asset_server, icon, 14.0, theme::TEXT));
                    });
                }
            });
        }
    });
    chip_cmd.id()
}

/// A stepper button's size: a fingertip.
const STEP_W: f32 = 30.0;

/// The − and + beside a substance in a vessel, shown where the amounts count: in a vessel
/// that weighs, and in every vessel with Balanced amounts on.
#[derive(Component)]
pub struct AmountStepper;
/// One of them: which chip, and by how much.
#[derive(Component)]
pub struct AmountStep {
    pub chip: Entity,
    pub delta: i32,
}

// a stepper's taps and presses stay its own: not a tap on the substance (which would select
// it, or take it out on a second tap) nor the start of dragging it away
fn keep_click(mut t: On<bevy::picking::events::PointerClick>) {
    t.propagate(false);
}
fn keep_press(mut t: On<bevy::picking::events::PointerPress>) {
    t.propagate(false);
}
fn keep_drag_start(mut t: On<bevy::picking::events::PointerDragStart>) {
    t.propagate(false);
}
fn keep_drag(mut t: On<bevy::picking::events::PointerDrag>) {
    t.propagate(false);
}
fn keep_drag_end(mut t: On<bevy::picking::events::PointerDragEnd>) {
    t.propagate(false);
}

/// The most of one substance a vessel takes.
pub const MAX_AMOUNT: u32 = 99;

/// A chip's formula line: "3 Co", or the formula alone for one.
pub fn chip_formula_label(ing: &Ingredient) -> String {
    if ing.amount > 1 {
        format!("{} {}", ing.amount, crate::components::format_formula(&ing.formula))
    } else {
        crate::components::format_formula(&ing.formula)
    }
}

/// Held this long, a stepper starts repeating (seconds)...
const STEP_HOLD: f32 = 0.4;
/// ...one step this often.
const STEP_REPEAT: f32 = 0.07;

/// Shows the steppers where amounts count (not in the bench's overview), and steps a chip's
/// amount (1 to MAX_AMOUNT): a tap is one step, and held, a stepper repeats (Invar is sixteen
/// iron to nine nickel).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn amount_stepper_system(
    settings: Option<Res<crate::ui::settings::Settings>>,
    zoom: Res<crate::systems::drag_drop::BenchZoom>,
    time: Res<Time<Real>>,
    mut steppers: Query<(&mut Node, &ChildOf), With<AmountStepper>>,
    in_vessel: Query<&crate::components::InVessel>,
    vessels: Query<&crate::components::ui_markers::ProcessVessel>,
    buttons: Query<(Entity, &AmountStep, Has<bevy::ui::Pressed>, Has<crate::ui::Clicked>)>,
    mut chips: Query<(&mut Ingredient, &Children)>,
    children: Query<&Children>,
    mut texts: Query<&mut Text, With<ChipFormulaText>>,
    mut held: Local<std::collections::HashMap<Entity, (f32, bool)>>,
) {
    let balanced = settings.as_ref().is_some_and(|s| s.balanced_amounts);
    for (mut node, parent) in &mut steppers {
        let weighs =
            in_vessel.get(parent.parent()).ok().and_then(|v| vessels.get(v.0).ok()).is_some_and(|p| p.process.weighs());
        // not in the bench's overview, where a substance is only its formula
        let d = if (balanced || weighs) && !zoom.overview() { Display::Flex } else { Display::None };
        if node.display != d {
            node.display = d;
        }
    }
    // (button, how long it has been held, whether it has repeated yet)
    let dt = time.delta_secs();
    let mut steps: Vec<&AmountStep> = Vec::new();
    for (e, step, down, clicked) in &buttons {
        if down {
            let (t, repeated) = held.entry(e).or_insert((0.0, false));
            let before = *t;
            *t += dt;
            if *t >= STEP_HOLD {
                let n = ((*t - STEP_HOLD) / STEP_REPEAT) as u32 + 1;
                let had = if before >= STEP_HOLD { ((before - STEP_HOLD) / STEP_REPEAT) as u32 + 1 } else { 0 };
                for _ in had..n {
                    steps.push(step);
                }
                *repeated = true;
            }
        } else if let Some((_, repeated)) = held.remove(&e) {
            // let go: a tap is one step; a hold has stepped already
            if clicked && !repeated {
                steps.push(step);
            }
        } else if clicked {
            steps.push(step);
        }
    }
    held.retain(|e, _| buttons.contains(*e));
    for step in steps {
        let Ok((mut ing, kids)) = chips.get_mut(step.chip) else { continue };
        let n = (ing.amount.max(1) as i32 + step.delta).clamp(1, MAX_AMOUNT as i32) as u32;
        if n == ing.amount {
            continue;
        }
        ing.amount = n;
        let label = chip_formula_label(&ing);
        let mut todo: Vec<Entity> = kids.iter().collect();
        while let Some(c) = todo.pop() {
            if let Ok(mut t) = texts.get_mut(c) {
                t.0 = label.clone();
            }
            if let Ok(k) = children.get(c) {
                todo.extend(k.iter());
            }
        }
    }
}
