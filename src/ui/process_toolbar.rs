// src/ui/process_toolbar.rs
//
// The vessel picker: the bench's Add vessel button opens it over the lab, one card per
// family of vessels (Heat, Mix, Pressure...). A card shows the family's best vessel
// unlocked so far, and a tap puts that one on the bench; where the family has more than one
// unlocked, its tier button opens the list of them to pick a lower tier (a lower tier makes
// the plainer product where two tiers know the same mix). A family with nothing unlocked
// stays in the grid, dimmed, with the discovery that unlocks it, so the player can see what
// they are working towards. Also: the data-driven milestones, and the New Game button's
// two-click logic (the button itself lives in Settings).
use crate::ui::{Button, Clicked};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;

use crate::data::common::ProcessType;
use crate::data::substances::Substances;
use crate::resources::player_progress::{
    keep_copy_before_new_game, reset_progress, FiredMilestones, Persistence, PlayerProgress,
};
use crate::resources::recipe_database::RecipeDatabase;
use crate::resources::ui_fonts::UiFonts;
use crate::systems::autoplay::GameEvent;
use crate::ui::theme::{self, Kind, Weight};
use crate::ui::toasts::{ToastKind, Toasts};
use crate::GameData;

/// Sent once a new game has wiped the progress (the main menu closes on it).
#[derive(Message, Clone, Copy, Debug)]
pub struct NewGameStarted;

/// Put a fresh vessel of this kind on the bench (reaction_check::place_vessel_system).
#[derive(Message, Clone, Debug)]
pub struct PlaceVessel(pub ProcessType);

/// The New Game button (in Settings and the main menu): asks for a second click before
/// wiping progress.
#[derive(Component, Default)]
pub struct NewGameButton {
    armed_for: f32,
}

/// A named, tiered vessel. `process` is the engine's ProcessType (what reactions match on);
/// `name` is the innovation shown to the player; `category`/`tier` keep the underlying
/// "type" clear (e.g. a Bloomery is a tier-II Heat vessel that matches the Smelting process).
pub type VesselDef = crate::data::common::VesselSpec;

/// The vessels (the table lives with the data: `crate::data::common::VESSEL_SPECS`).
pub const VESSELS: &[VesselDef] = crate::data::common::VESSEL_SPECS;

/// Asset path of one layer ("outline", "fill" or "accent") of a process's vessel art.
pub fn vessel_art_path(p: &ProcessType, layer: &str) -> String {
    let stem = VESSELS.iter().find(|v| &v.process == p).map(|v| v.art).unwrap_or("mortar");
    format!("images/vessels/{stem}_{layer}.png")
}

/// Player-facing vessel name for a process.
pub fn vessel_name(p: &ProcessType) -> &'static str {
    VESSELS.iter().find(|v| &v.process == p).map(|v| v.name).unwrap_or(match p {
        ProcessType::ApplyCurrent => "Battery",
        ProcessType::Wait => "Rest",
        _ => "Vessel",
    })
}

pub fn roman(tier: u8) -> &'static str {
    match tier {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        _ => "V",
    }
}

/// Which processes the player has unlocked. Starts with the mortar (Mix) and the open fire
/// (Heat); the authored milestones unlock the rest.
#[derive(Resource)]
pub struct ProcessUnlocks(pub HashSet<ProcessType>);

impl Default for ProcessUnlocks {
    fn default() -> Self {
        let mut set = HashSet::new();
        set.insert(ProcessType::Mix);
        set.insert(ProcessType::Heat);
        Self(set)
    }
}

/// The families in the order they first unlock (the order of VESSELS).
pub fn families() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for v in VESSELS {
        if !out.contains(&v.category) {
            out.push(v.category);
        }
    }
    out
}

/// A family's vessels, highest tier first.
pub fn family_vessels(family: &str) -> Vec<&'static VesselDef> {
    let mut m: Vec<&'static VesselDef> = VESSELS.iter().filter(|v| v.category == family).collect();
    m.sort_by_key(|v| std::cmp::Reverse(v.tier));
    m
}

/// The vessel a family's card offers: its highest unlocked tier, or (nothing unlocked yet)
/// its first.
pub fn family_pick(family: &str, unlocks: &ProcessUnlocks) -> Option<&'static VesselDef> {
    let m = family_vessels(family);
    m.iter().copied().find(|v| unlocks.0.contains(&v.process)).or_else(|| m.last().copied())
}

/// The bench's Add vessel button (bench_controls spawns it).
#[derive(Component)]
pub struct AddVesselButton;

/// Whether the picker is up, and which family's tier list is open in it.
#[derive(Resource, Default, Debug)]
pub struct VesselPicker {
    pub open: bool,
    pub tiers: Option<&'static str>,
}

#[derive(Component)]
pub struct VesselPickerRoot;
/// The grid of family cards (rebuilt when the picker opens or changes).
#[derive(Component)]
pub struct VesselPickerGrid;
#[derive(Component)]
pub struct VesselPickerClose;
/// A family's card: a tap places its best unlocked vessel (or says what unlocks it).
#[derive(Component, Clone, Copy, Debug)]
pub struct PickFamily(pub &'static str);
/// A family card's tier button: opens or closes its list of vessels.
#[derive(Component, Clone, Copy, Debug)]
pub struct PickTiers(pub &'static str);
/// One vessel in an open tier list.
#[derive(Component, Clone, Debug)]
pub struct PickVessel(pub ProcessType);
/// A family card's top row: its picture, and its tier button or lock.
#[derive(Component)]
pub struct PickFamilyTop;
/// A family card's vessel name.
#[derive(Component)]
pub struct PickFamilyName;
/// A family's open tier list: a row of the grid under its card's row.
#[derive(Component, Clone, Copy, Debug)]
pub struct TierList(pub &'static str);
/// Frames left in which a just-opened tier list may still scroll the grid to show itself
/// (tier_list_scroll_system); the picker has settled at 0.
#[derive(Resource, Default, Debug)]
pub struct TierListScroll(pub u8);

pub struct VesselPickerPlugin;

impl Plugin for VesselPickerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VesselPicker>()
            .init_resource::<TierListScroll>()
            .add_message::<PlaceVessel>()
            // (the picker is spawned with the rest of the interface, once the fonts are in)
            .add_systems(
                Update,
                (vessel_picker_input_system, vessel_picker_view_system, tier_list_scroll_system).chain(),
            );
    }
}

pub fn spawn_vessel_picker(mut commands: Commands, fonts: Res<UiFonts>, assets: Res<AssetServer>) {
    commands
        .spawn((
            VesselPickerRoot,
            GlobalZIndex(850),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(theme::HEADER_H),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexStart,
                padding: UiRect::all(Val::Px(12.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.03, 0.78)),
            // a tap on the backdrop closes it, and reaches nothing underneath
            Pickable::default(),
            Button,
            crate::ui::focus::NoFocus,
            VesselPickerClose,
            Name::new("VesselPicker"),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(960.0),
                    max_height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(theme::R_LG)),
                    ..default()
                },
                BackgroundColor(theme::SURFACE),
                BorderColor::all(theme::LINE_STRONG),
                theme::shadow(28.0, 10.0, 0.6),
                Pickable::default(),
                Button,
                crate::ui::focus::NoFocus,
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_children(|h| {
                        h.spawn(theme::label(&fonts, "Add a vessel", theme::XL, Weight::Semibold, theme::TEXT));
                        theme::spawn_icon_button(h, &assets, "close", 40.0, theme::TEXT_2, VesselPickerClose);
                    });
                panel.spawn((
                    VesselPickerGrid,
                    ScrollPosition::default(),
                    Node {
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::FlexStart,
                        // in step with the cards' widths (a share of the grid each), so the
                        // columns fit on any screen
                        column_gap: Val::Percent(1.6),
                        row_gap: Val::Px(10.0),
                        min_height: Val::Px(0.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    Name::new("VesselPickerGrid"),
                ));
            });
        });
}

/// The discovery that unlocks a vessel, by name.
fn unlocked_by(p: &ProcessType, db: &RecipeDatabase, subs: Option<&Substances>) -> Option<String> {
    let m = db.milestones.iter().find(|m| m.unlock.contains(p))?;
    Some(subs.and_then(|s| s.0.get(&m.on)).map(|s| s.name.clone()).unwrap_or_else(|| format!("#{}", m.on)))
}

/// Opening and closing it, the tier lists, and placing a vessel.
#[allow(clippy::too_many_arguments)]
pub fn vessel_picker_input_system(
    mut picker: ResMut<VesselPicker>,
    add: Query<(), (With<Clicked>, With<AddVesselButton>)>,
    close: Query<(), (With<Clicked>, With<VesselPickerClose>)>,
    families: Query<&PickFamily, With<Clicked>>,
    tiers: Query<&PickTiers, With<Clicked>>,
    vessels: Query<&PickVessel, With<Clicked>>,
    unlocks: Res<ProcessUnlocks>,
    db: Option<Res<RecipeDatabase>>,
    names: (Res<GameData>, Res<Assets<Substances>>),
    mut toasts: ResMut<Toasts>,
    mut place: MessageWriter<PlaceVessel>,
) {
    if !add.is_empty() {
        picker.open = true;
        picker.tiers = None;
    }
    if !picker.open {
        return;
    }
    let subs = names.1.get(&names.0.substances);
    let mut chosen: Option<ProcessType> = None;
    if let Some(t) = tiers.iter().next() {
        // (the tier button sits on its card, and only the button hears the tap)
        picker.tiers = if picker.tiers == Some(t.0) { None } else { Some(t.0) };
        return;
    }
    for v in &vessels {
        if unlocks.0.contains(&v.0) {
            chosen = Some(v.0.clone());
        } else if let Some(db) = db.as_ref() {
            toasts.push(ToastKind::Hint, unlock_reason(&v.0, db, subs));
        }
    }
    if chosen.is_none() && vessels.is_empty() {
        for f in &families {
            match family_pick(f.0, &unlocks) {
                Some(v) if unlocks.0.contains(&v.process) => chosen = Some(v.process.clone()),
                Some(v) => {
                    if let Some(db) = db.as_ref() {
                        toasts.push(ToastKind::Hint, unlock_reason(&v.process, db, subs));
                    }
                }
                None => {}
            }
        }
    }
    if let Some(p) = chosen {
        place.write(PlaceVessel(p));
        picker.open = false;
        picker.tiers = None;
    } else if !close.is_empty() && families.is_empty() && vessels.is_empty() {
        picker.open = false;
        picker.tiers = None;
    }
}

/// Builds the cards when the picker opens, a tier list opens or closes, or a vessel unlocks
/// while it is up; and sizes them to the screen (two across on a phone held upright). A card
/// is the family's picture with its tier button (or lock) beside it, then the vessel's name
/// and its family, so the button always sits inside the card's corner whatever the name. An
/// open tier list is a row of its own under the card's row, as wide as the grid: it pushes
/// the rows below down instead of covering them, and the grid scrolls to show it
/// (tier_list_scroll_system).
#[allow(clippy::too_many_arguments)]
pub fn vessel_picker_view_system(
    mut commands: Commands,
    picker: Res<VesselPicker>,
    unlocks: Res<ProcessUnlocks>,
    db: Option<Res<RecipeDatabase>>,
    names: (Res<GameData>, Res<Assets<Substances>>),
    look: (Res<UiFonts>, Res<AssetServer>),
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut root: Query<&mut Node, With<VesselPickerRoot>>,
    grid: Query<(Entity, Option<&Children>), (With<VesselPickerGrid>, Without<VesselPickerRoot>)>,
    mut built: Local<Option<(Option<&'static str>, usize, u32)>>,
) {
    let Ok(mut root_node) = root.single_mut() else { return };
    let d = if picker.open { Display::Flex } else { Display::None };
    if root_node.display != d {
        root_node.display = d;
    }
    if !picker.open {
        *built = None;
        return;
    }
    let Some(db) = db else { return };
    let width = windows.single().map(|w| w.width() / ui_scale.0.max(0.01)).unwrap_or(1280.0);
    let cols = (((width.min(960.0) - 56.0) / 220.0).floor() as usize).clamp(2, 4);
    let key = (picker.tiers, unlocks.0.len(), cols as u32);
    if *built == Some(key) {
        return;
    }
    *built = Some(key);
    let Ok((grid_e, children)) = grid.single() else { return };
    if let Some(c) = children {
        for e in c.iter() {
            commands.entity(e).try_despawn();
        }
    }
    let subs = names.1.get(&names.0.substances);
    let (fonts, assets) = look;
    let card_w = Val::Percent((100.0 - 1.6 * (cols as f32 - 1.0)) / cols as f32 - 0.2);
    let cards: Vec<(&'static str, &'static VesselDef)> =
        families().into_iter().filter_map(|f| family_pick(f, &unlocks).map(|p| (f, p))).collect();
    // the open list goes after the last card of its family's row
    let list_after = picker.tiers.and_then(|f| cards.iter().position(|(fam, _)| *fam == f)).map(|i| {
        let row_end = (i / cols + 1) * cols;
        row_end.min(cards.len()) - 1
    });
    commands.entity(grid_e).with_children(|g| {
        for (i, (fam, pick)) in cards.iter().enumerate() {
            let (fam, pick) = (*fam, *pick);
            spawn_family_card(g, &fonts, &assets, &db, subs, &unlocks, &picker, fam, pick, card_w);
            if list_after == Some(i) {
                if let Some(open) = picker.tiers {
                    spawn_tier_list(g, &fonts, &assets, &db, subs, &unlocks, open);
                }
            }
        }
    });
}

/// One family's card: picture and tier button (or lock) on top, then name and family.
#[allow(clippy::too_many_arguments)]
fn spawn_family_card(
    g: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    assets: &AssetServer,
    db: &RecipeDatabase,
    subs: Option<&Substances>,
    unlocks: &ProcessUnlocks,
    picker: &VesselPicker,
    fam: &'static str,
    pick: &'static VesselDef,
    card_w: Val,
) {
    let members = family_vessels(fam);
    let open = members.iter().any(|v| unlocks.0.contains(&v.process));
    let accent = theme::process_color(&pick.process);
    g.spawn((
        theme::button(
            if open { Kind::Accent(accent) } else { Kind::Disabled },
            Node {
                width: card_w,
                min_height: Val::Px(96.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            theme::R_MD,
        ),
        PickFamily(fam),
        crate::ui::onboarding::Tip::Vessel(pick.process.clone()),
        Name::new(format!("Pick-{fam}")),
    ))
    .with_children(|b| {
        b.spawn((
            PickFamilyTop,
            Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                margin: UiRect::bottom(Val::Px(3.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|top| {
            top.spawn((
                ImageNode::new(assets.load(vessel_art_path(&pick.process, "outline")))
                    .with_color(if open { accent } else { accent.with_alpha(0.3) }),
                Node { width: Val::Px(40.0), height: Val::Px(40.0), flex_shrink: 0.0, ..default() },
                Pickable::IGNORE,
            ));
            if !open {
                top.spawn(theme::icon(assets, "lock", 16.0, theme::TEXT_3));
            } else if members.len() > 1 {
                // the family's tiers: a dropdown of the lower ones, in the card's corner
                top.spawn((
                    theme::button(
                        if picker.tiers == Some(fam) { Kind::Tab } else { Kind::Secondary },
                        Node {
                            height: Val::Px(32.0),
                            min_width: Val::Px(52.0),
                            padding: UiRect::horizontal(Val::Px(8.0)),
                            column_gap: Val::Px(4.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            flex_shrink: 0.0,
                            ..default()
                        },
                        theme::R_SM,
                    ),
                    PickTiers(fam),
                    crate::ui::onboarding::Tip::Text(
                        "Tiers",
                        "Pick a lower tier: where two tiers know the same mix, the lower one makes the plainer product.",
                    ),
                ))
                .with_children(|t| {
                    t.spawn((theme::label(fonts, roman(pick.tier), theme::SM, Weight::Semibold, theme::TEXT), Pickable::IGNORE));
                    if picker.tiers == Some(fam) {
                        t.spawn((
                            theme::icon(assets, "chevron", 12.0, theme::TEXT_2),
                            UiTransform::from_rotation(Rot2::degrees(-90.0)),
                        ));
                    } else {
                        t.spawn(theme::icon_down(assets, 12.0, theme::TEXT_2));
                    }
                });
            }
        });
        b.spawn((
            PickFamilyName,
            theme::label(fonts, pick.name, theme::MD, Weight::Semibold, theme::TEXT),
            TextLayout::linebreak(LineBreak::WordBoundary),
            Pickable::IGNORE,
        ));
        let sub = if open {
            if members.len() > 1 { pick.category.to_string() } else { format!("{} · {}", pick.category, roman(pick.tier)) }
        } else {
            match unlocked_by(&pick.process, db, subs) {
                Some(n) => format!("Needs {n}"),
                None => "Locked".to_string(),
            }
        };
        b.spawn((
            theme::label(
                fonts,
                sub,
                theme::XS,
                Weight::Regular,
                if open { theme::mix(accent, theme::TEXT_2, 0.5) } else { theme::TEXT_3 },
            ),
            TextLayout::linebreak(LineBreak::WordBoundary),
            Pickable::IGNORE,
        ));
    });
}

/// A family's open tier list: a row as wide as the grid, under its card's row, with a
/// button for each of its vessels (locked ones say what unlocks them).
fn spawn_tier_list(
    g: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    assets: &AssetServer,
    db: &RecipeDatabase,
    subs: Option<&Substances>,
    unlocks: &ProcessUnlocks,
    fam: &'static str,
) {
    let members = family_vessels(fam);
    let accent = members.first().map(|v| theme::process_color(&v.process)).unwrap_or(theme::LINE_STRONG);
    g.spawn((
        TierList(fam),
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(10.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme::R_MD)),
            ..default()
        },
        BackgroundColor(theme::mix(theme::SURFACE, accent, 0.06)),
        BorderColor::all(accent.with_alpha(0.7)),
        Name::new(format!("Tiers-{fam}")),
    ))
    .with_children(|list| {
        list.spawn(theme::label(
            fonts,
            format!("{} tiers", fam.to_uppercase()),
            theme::XS,
            Weight::Bold,
            theme::TEXT_2,
        ));
        list.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(6.0), row_gap: Val::Px(6.0), ..default() })
            .with_children(|row| {
                for v in &members {
                    let on = unlocks.0.contains(&v.process);
                    let c = theme::process_color(&v.process);
                    row.spawn((
                        theme::button(
                            if on { Kind::Row } else { Kind::Disabled },
                            Node {
                                min_height: Val::Px(44.0),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                ..default()
                            },
                            theme::R_SM,
                        ),
                        PickVessel(v.process.clone()),
                        crate::ui::onboarding::Tip::Vessel(v.process.clone()),
                    ))
                    .with_children(|r| {
                        r.spawn((
                            ImageNode::new(assets.load(vessel_art_path(&v.process, "outline"))).with_color(if on {
                                c
                            } else {
                                c.with_alpha(0.3)
                            }),
                            Node { width: Val::Px(28.0), height: Val::Px(28.0), flex_shrink: 0.0, ..default() },
                            Pickable::IGNORE,
                        ));
                        r.spawn((
                            theme::label(
                                fonts,
                                format!("{} · {}", v.name, roman(v.tier)),
                                theme::SM,
                                Weight::Semibold,
                                if on { theme::TEXT } else { theme::TEXT_3 },
                            ),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ));
                        if !on {
                            let why = match unlocked_by(&v.process, db, subs) {
                                Some(n) => format!("needs {n}"),
                                None => "locked".to_string(),
                            };
                            r.spawn((
                                theme::label(fonts, why, theme::XS, Weight::Regular, theme::TEXT_3),
                                TextLayout::no_wrap(),
                                Pickable::IGNORE,
                            ));
                        }
                    });
                }
            });
    });
}

/// Brings a tier list that has just opened into view: the grid scrolls down until the list's
/// bottom shows (or up until its top does), once it has been laid out.
pub fn tier_list_scroll_system(
    added: Query<(), Added<TierList>>,
    lists: Query<(&ComputedNode, &UiGlobalTransform), With<TierList>>,
    mut grid: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<VesselPickerGrid>>,
    mut pending: ResMut<TierListScroll>,
) {
    if !added.is_empty() {
        pending.0 = 4;
    }
    if pending.0 == 0 {
        return;
    }
    pending.0 -= 1;
    let (Ok((ln, lg)), Ok((gn, gg, mut scroll))) = (lists.single(), grid.single_mut()) else { return };
    if ln.size.y < 1.0 || gn.size.y < 1.0 {
        return;
    }
    let inv = gn.inverse_scale_factor();
    let (l_top, l_bottom) = ((lg.translation.y - ln.size.y / 2.0) * inv, (lg.translation.y + ln.size.y / 2.0) * inv);
    let (g_top, g_bottom) = ((gg.translation.y - gn.size.y / 2.0) * inv, (gg.translation.y + gn.size.y / 2.0) * inv);
    let dy = if l_bottom > g_bottom - 4.0 {
        // no further than keeps the list's top in sight
        (l_bottom - g_bottom + 8.0).min((l_top - g_top - 4.0).max(0.0))
    } else if l_top < g_top {
        l_top - g_top - 8.0
    } else {
        0.0
    };
    if dy.abs() > 0.5 {
        scroll.0.y = (scroll.0.y + dy).max(0.0);
    }
}

/// Fires the authored milestones: discovering a milestone's substance unlocks its vessels
/// and hands over its raw materials, with a toast. Milestones already satisfied by a loaded
/// save are applied silently on the first pass.
pub fn milestone_system(
    db: Option<Res<RecipeDatabase>>,
    game_data: Res<GameData>,
    substances: Res<Assets<Substances>>,
    mut progress: ResMut<PlayerProgress>,
    mut unlocks: ResMut<ProcessUnlocks>,
    mut toasts: ResMut<Toasts>,
    mut state: ResMut<FiredMilestones>,
    mut events: MessageWriter<GameEvent>,
    challenge: Option<Res<crate::ui::challenges::ChallengeMode>>,
) {
    let Some(db) = db else { return };
    // a challenge's discoveries fire nothing: its kit is all it gets
    if challenge.is_some_and(|c| c.playing()) {
        return;
    }
    if !progress.ready || !(progress.is_changed() || !state.primed) {
        return;
    }
    let FiredMilestones { fired, primed } = &mut *state;
    let subs = substances.get(&game_data.substances);
    let name_of =
        |id: u32| subs.and_then(|s| s.0.get(&id)).map(|s| s.name.clone()).unwrap_or_else(|| format!("#{}", id));

    // Grants can satisfy further milestones, so loop until nothing new fires.
    loop {
        let mut any = false;
        for (i, m) in db.milestones.iter().enumerate() {
            if fired.contains(&i) || !progress.discovered.contains(&m.on) {
                continue;
            }
            fired.insert(i);
            any = true;
            let mut new_vessels = Vec::new();
            for p in &m.unlock {
                if unlocks.0.insert(p.clone()) {
                    new_vessels.push((vessel_name(p), p.why()));
                }
            }
            let mut new_materials = Vec::new();
            for g in &m.grant {
                if progress.discovered.insert(*g) {
                    new_materials.push(name_of(*g));
                }
            }
            if !*primed {
                continue; // loading a save: apply quietly
            }
            events.write(GameEvent::Milestone { index: i, on: m.on });
            if let Some(msg) = &m.message {
                toasts.push(ToastKind::Milestone, msg.clone());
            }
            for (v, why) in new_vessels {
                toasts.push(ToastKind::Milestone, format!("New vessel unlocked: {v}. {why}"));
            }
            if !new_materials.is_empty() {
                // a long grant's pop-up reads better as a count than as a wall of names; the
                // notifications keep every name
                const SHOWN: usize = 5;
                let full = format!("New materials: {}", new_materials.join(", "));
                if new_materials.len() > SHOWN {
                    let short = format!(
                        "New materials: {} and {} more on the shelf",
                        new_materials[..SHOWN].join(", "),
                        new_materials.len() - SHOWN
                    );
                    toasts.push_full(ToastKind::Milestone, short, full);
                } else {
                    toasts.push(ToastKind::Milestone, full);
                }
            }
        }
        if !any {
            break;
        }
    }
    *primed = true;
}

/// What unlocks a vessel, and why, in a sentence ("The Bloomery unlocks with Copper: ...").
pub fn unlock_reason(p: &ProcessType, db: &RecipeDatabase, subs: Option<&Substances>) -> String {
    match unlocked_by(p, db, subs) {
        Some(n) => format!("The {} unlocks with {}. {}", vessel_name(p), n, p.why()),
        None => format!("The {} is locked.", vessel_name(p)),
    }
}

/// New Game: the first click arms the button for three seconds, the second wipes progress
/// back to the starting inventory and clears the bench.
pub fn new_game_button_system(
    mut commands: Commands,
    time: Res<Time>,
    db: Option<Res<RecipeDatabase>>,
    mut progress: ResMut<PlayerProgress>,
    mut unlocks: ResMut<ProcessUnlocks>,
    mut fired: ResMut<FiredMilestones>,
    mut toasts: ResMut<Toasts>,
    persistence: Res<Persistence>,
    mut buttons: Query<(Has<Clicked>, &mut NewGameButton, &Children), With<Button>>,
    mut texts: Query<&mut Text>,
    vessels: Query<Entity, With<crate::components::VesselCard>>,
    links: Query<Entity, With<crate::components::ReactionLink>>,
    mut journal: ResMut<crate::ui::toasts::Journal>,
    mut started: MessageWriter<NewGameStarted>,
    challenge: Option<Res<crate::ui::challenges::ChallengeMode>>,
) {
    // a new game is the lab's: not from inside a challenge (its lab is set aside)
    if challenge.is_some_and(|c| c.playing()) {
        if buttons.iter().any(|(clicked, _, _)| clicked) {
            toasts.push(ToastKind::Hint, "Leave the challenge first: a new game starts the lab over.");
        }
        return;
    }
    for (clicked, mut btn, children) in &mut buttons {
        let was_armed = btn.armed_for > 0.0;
        btn.armed_for = (btn.armed_for - time.delta_secs()).max(0.0);
        let mut label = None;
        if clicked {
            if btn.armed_for > 0.0 {
                if let Some(db) = db.as_ref() {
                    if persistence.0 {
                        keep_copy_before_new_game();
                    }
                    reset_progress(&mut progress, &mut unlocks, &mut fired, db);
                    journal.0.clear();
                    for v in &vessels {
                        commands.entity(v).despawn();
                    }
                    for l in &links {
                        commands.entity(l).despawn();
                    }
                    toasts.push(ToastKind::Milestone, "A fresh start: back to fire and ore.");
                    started.write(NewGameStarted);
                }
                btn.armed_for = 0.0;
                label = Some("Start a new game");
            } else {
                btn.armed_for = 3.0;
                label = Some("Again to wipe your progress");
            }
        } else if was_armed && btn.armed_for == 0.0 {
            label = Some("Start a new game");
        }
        if let Some(label) = label {
            for child in children.iter() {
                if let Ok(mut t) = texts.get_mut(child) {
                    t.0 = label.to_string();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_offers_its_best_unlocked_vessel() {
        let mut unlocks = ProcessUnlocks::default();
        assert_eq!(family_pick("Heat", &unlocks).map(|v| v.name), Some("Fire"));
        unlocks.0.insert(ProcessType::Smelting);
        unlocks.0.insert(ProcessType::BlastFurnace);
        assert_eq!(family_pick("Heat", &unlocks).map(|v| v.name), Some("Blast Furnace"));
        // nothing unlocked yet: the family's first vessel, to say what unlocks it
        assert_eq!(family_pick("Pressure", &unlocks).map(|v| v.name), Some("Autoclave"));
        let fams = families();
        assert_eq!(fams.first(), Some(&"Mix"));
        assert_eq!(fams.len(), 12);
        assert!(fams.iter().all(|f| !family_vessels(f).is_empty()));
    }
}
