// src/ui/toasts.rs
//
// Short-lived notifications stacked at the top of the lab bench: new discoveries, unlocked
// vessels, milestone messages, and "no reaction" hints. Anything can queue one through
// `ResMut<Toasts>`; `spawn_toasts_system` turns the queue into UI and `fade_toasts_system`
// slides them in and ages them out.
//
// The discoveries and milestones also go into the journal (kept in the save), which the
// bell in the header opens: every past notification, newest first, each in full (a pop-up
// may have said it shorter: "and 7 more on the shelf"). A long one shows its start, and a
// tap opens it. Hints about the reaction in hand are left out of it.
use crate::ui::{Button, Clicked};
use bevy::prelude::*;

use crate::resources::ui_fonts::UiFonts;
use crate::ui::settings::Settings;
use crate::ui::theme;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ToastKind {
    Discovery,
    Milestone,
    Hint,
}

impl ToastKind {
    fn accent(self) -> Color {
        match self {
            ToastKind::Discovery => theme::GREEN,
            ToastKind::Milestone => theme::GOLD,
            ToastKind::Hint => theme::CYAN,
        }
    }
    fn icon(self) -> &'static str {
        match self {
            ToastKind::Discovery => "flask",
            ToastKind::Milestone => "spark",
            ToastKind::Hint => "info",
        }
    }
    fn lifetime(self) -> f32 {
        match self {
            ToastKind::Discovery => 4.0,
            ToastKind::Milestone => 6.0,
            ToastKind::Hint => 4.5,
        }
    }
}

/// News waiting for a pop-up: (kind, what the pop-up says). The second list holds, for a
/// pop-up that says it shorter, the whole of it (pop-up text, full text), which the journal
/// keeps instead.
#[derive(Resource, Default)]
pub struct Toasts(pub Vec<(ToastKind, String)>, pub Vec<(String, String)>);

/// One past notification.
#[derive(Clone, Debug, PartialEq)]
pub struct JournalEntry {
    pub kind: ToastKind,
    pub text: String,
}

/// The past discoveries and milestones, oldest first (the save keeps the latest ones).
#[derive(Resource, Default, Debug)]
pub struct Journal(pub Vec<JournalEntry>);

/// How many entries the journal keeps.
pub const JOURNAL_MAX: usize = 300;

impl Journal {
    pub fn push(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.0.push(JournalEntry { kind, text: text.into() });
        let over = self.0.len().saturating_sub(JOURNAL_MAX);
        if over > 0 {
            self.0.drain(..over);
        }
    }

    /// As the save writes it: (kind, text) pairs.
    pub fn to_pairs(&self) -> Vec<(String, String)> {
        self.0.iter().map(|e| (format!("{:?}", e.kind), e.text.clone())).collect()
    }

    /// From the save (an entry of a kind this build doesn't know is read as a milestone).
    pub fn from_pairs(pairs: &[(String, String)]) -> Self {
        let mut j = Journal::default();
        for (k, t) in pairs {
            let kind = if k == "Discovery" { ToastKind::Discovery } else { ToastKind::Milestone };
            j.push(kind, t.clone());
        }
        j
    }
}

impl Toasts {
    pub fn push(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.0.push((kind, text.into()));
    }

    /// A pop-up that says it short, and the journal keeps the whole of it.
    pub fn push_full(&mut self, kind: ToastKind, short: impl Into<String>, full: impl Into<String>) {
        let short = short.into();
        self.1.push((short.clone(), full.into()));
        self.0.push((kind, short));
    }
}

#[derive(Component)]
pub struct ToastStack;

#[derive(Component)]
pub struct Toast {
    kind: ToastKind,
    age: f32,
    lifetime: f32,
    /// what it says: the same words again keep this one up instead of stacking a copy
    text: String,
}

/// A pop-up this young still takes on news of its kind when there's no room for another.
const FOLD_AGE: f32 = 1.5;
/// Each line folded into a pop-up keeps it up this much longer, to this most.
const FOLD_TIME: f32 = 1.5;
const FOLD_MAX: f32 = 12.0;

/// News that arrives together (a milestone's message, its vessels and materials, the goal it
/// reaches) when there's no room for a pop-up each: lines of one kind are told in one pop-up,
/// in order, instead of pushing each other out. Returns the queue that still needs pop-ups.
fn fold(queued: Vec<(ToastKind, String)>, room: usize) -> Vec<(ToastKind, String)> {
    if queued.len() <= room {
        return queued;
    }
    let mut out: Vec<(ToastKind, String)> = Vec::new();
    for (kind, text) in queued {
        match out.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, t)) => {
                t.push('\n');
                t.push_str(&text);
            }
            None => out.push((kind, text)),
        }
    }
    out
}

const MAX_VISIBLE: usize = 4;

/// How many pop-ups fit on the bench right now: four on a tall screen, fewer on a phone so
/// the stack never climbs over the header. Kept by the next-step card's system, which
/// knows how much room it takes itself.
#[derive(Resource)]
pub struct ToastRoom(pub usize);

impl Default for ToastRoom {
    fn default() -> Self {
        Self(MAX_VISIBLE)
    }
}

pub fn spawn_toast_stack(mut commands: Commands) {
    commands.spawn((
        ToastStack,
        GlobalZIndex(900),
        Pickable::IGNORE,
        // bottom-right of the bench, just above the shelf where discoveries land; newest
        // at the bottom, older ones rising above it
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(14.0),
            bottom: Val::Px(theme::DOCK_H + 14.0),
            width: Val::Px(460.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(6.0),
            ..default()
        },
        Name::new("ToastStack"),
    ));
}

pub fn spawn_toasts_system(
    mut commands: Commands,
    mut toasts: ResMut<Toasts>,
    settings: Option<Res<Settings>>,
    fonts: Option<Res<UiFonts>>,
    assets: Res<AssetServer>,
    stack_q: Query<(Entity, Option<&Children>), With<ToastStack>>,
    room: Res<ToastRoom>,
    mut journal: ResMut<Journal>,
    mut showing: Query<(&mut Toast, &Children)>,
    mut words: Query<&mut Text>,
) {
    let cap = room.0.clamp(1, MAX_VISIBLE);
    // the room shrank (a smaller screen, a bigger interface): the oldest go first
    if let Ok((_, Some(children))) = stack_q.single() {
        for child in children.iter().take(children.len().saturating_sub(cap)) {
            commands.entity(child).try_despawn();
        }
    }
    if toasts.0.is_empty() {
        return;
    }
    // the journal keeps every discovery and milestone, pop-ups or not, and each in full
    for (kind, text) in &toasts.0 {
        if *kind != ToastKind::Hint {
            let full = toasts.1.iter().find(|(s, _)| s == text).map_or(text, |(_, f)| f);
            journal.push(*kind, full.clone());
        }
    }
    toasts.1.clear();
    if settings.as_ref().is_some_and(|s| !s.notifications) {
        toasts.0.clear();
        return;
    }
    // discovery cards announce discoveries themselves (ui::discovery_card)
    if settings.as_ref().is_none_or(|s| s.discovery_cards) {
        toasts.0.retain(|(kind, _)| *kind != ToastKind::Discovery);
        if toasts.0.is_empty() {
            return;
        }
    }
    // the same words as a pop-up still up (a port tapped twice): it starts its time over,
    // still sliding in if it hasn't yet, and no copy stacks under it
    toasts.0.retain(|(_, text)| {
        let Some((mut t, _)) =
            showing.iter_mut().find(|(t, _)| t.text.lines().any(|l| l == text) && t.age < t.lifetime - 1.0)
        else {
            return true;
        };
        t.age = t.age.min(0.3);
        false
    });
    if toasts.0.is_empty() {
        return;
    }
    let (Some(fonts), Ok((stack, children))) = (fonts, stack_q.single()) else { return };

    // No room for them all: news joins a pop-up of its kind that has only just come up (the
    // goal a milestone reaches, the vessels it unlocks), rather than pushing it out
    let visible = children.map(|c| c.len()).unwrap_or(0).min(cap);
    let mut queued = std::mem::take(&mut toasts.0);
    if visible + queued.len() > cap {
        queued.retain(|(kind, text)| {
            let Some((mut t, kids)) = showing.iter_mut().find(|(t, _)| t.kind == *kind && t.age < FOLD_AGE) else {
                return true;
            };
            t.text.push('\n');
            t.text.push_str(text);
            t.lifetime = (t.lifetime + FOLD_TIME).min(FOLD_MAX);
            for k in kids.iter() {
                if let Ok(mut w) = words.get_mut(k) {
                    w.0 = t.text.clone();
                }
            }
            false
        });
    }
    // and what arrives together is told together, a pop-up a kind
    let queued = fold(queued, cap.saturating_sub(visible).max(1));
    if queued.is_empty() {
        return;
    }

    // Drop the oldest visible toasts if the queue would still overflow the stack.
    let incoming = queued.len().min(cap);
    let excess = (visible + incoming).saturating_sub(cap);
    if let Some(children) = children {
        for child in children.iter().take(excess) {
            commands.entity(child).try_despawn();
        }
    }

    let skip = queued.len().saturating_sub(cap);
    commands.entity(stack).with_children(|parent| {
        for (kind, text) in queued.into_iter().skip(skip) {
            let accent = kind.accent();
            parent
                .spawn((
                    Toast {
                        kind,
                        age: 0.0,
                        // a pop-up telling several things stays up long enough to read them
                        lifetime: (kind.lifetime() + FOLD_TIME * text.lines().count().saturating_sub(1) as f32)
                            .min(FOLD_MAX),
                        text: text.clone(),
                    },
                    Pickable::IGNORE,
                    Node {
                        border_radius: BorderRadius::all(Val::Px(theme::R_MD)),
                        padding: UiRect::new(Val::Px(12.0), Val::Px(16.0), Val::Px(9.0), Val::Px(9.0)),
                        border: UiRect::new(Val::Px(4.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
                        column_gap: Val::Px(10.0),
                        align_items: AlignItems::Center,
                        max_width: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(theme::mix(theme::SURFACE, accent, 0.10)),
                    BorderColor {
                        left: accent,
                        top: accent.with_alpha(0.35),
                        right: accent.with_alpha(0.35),
                        bottom: accent.with_alpha(0.35),
                    },
                    theme::shadow(18.0, 6.0, 0.5),
                    UiTransform::from_translation(Val2::px(0.0, 10.0)),
                ))
                .with_children(|t| {
                    t.spawn(theme::icon(&assets, kind.icon(), 18.0, accent));
                    t.spawn((
                        Text::new(text),
                        TextFont { font: fonts.semibold.clone().into(), font_size: FontSize::Px(14.0), ..default() },
                        TextColor(theme::TEXT),
                        TextLayout::linebreak(LineBreak::WordBoundary),
                        Node { max_width: Val::Px(400.0), ..default() },
                        Pickable::IGNORE,
                    ));
                });
        }
    });
}

/// Keeps the pop-ups below the header: while the stack reaches past it, the oldest pop-up
/// goes; a lone pop-up that still reaches past it (several pieces of news folded into one,
/// with little room) lets go of its oldest lines. The journal keeps them all.
pub fn toast_fit_system(
    mut commands: Commands,
    stack: Query<(&ComputedNode, &UiGlobalTransform, Option<&Children>), With<ToastStack>>,
    mut toasts: Query<(&mut Toast, &Children)>,
    mut words: Query<&mut Text>,
) {
    let Ok((cn, g, Some(kids))) = stack.single() else { return };
    let inv = cn.inverse_scale_factor();
    let top = (g.translation.y - cn.size.y / 2.0) * inv;
    if cn.size.y < 1.0 || top >= theme::HEADER_H + 6.0 {
        return;
    }
    let live: Vec<Entity> = kids.iter().filter(|e| toasts.contains(*e)).collect();
    if live.len() > 1 {
        commands.entity(live[0]).try_despawn();
    } else if let Some(&one) = live.first() {
        let Ok((mut t, parts)) = toasts.get_mut(one) else { return };
        if let Some((_, rest)) = t.text.split_once('\n') {
            t.text = rest.to_string();
            for p in parts.iter() {
                if let Ok(mut w) = words.get_mut(p) {
                    w.0 = t.text.clone();
                }
            }
        }
    }
}

/// Age toasts: slide them in, fade them over their last second, despawn them when they expire.
pub fn fade_toasts_system(
    mut commands: Commands,
    time: Res<Time>,
    mut toasts: Query<(Entity, &mut Toast, &mut BackgroundColor, &mut BorderColor, &mut UiTransform, &Children)>,
    mut texts: Query<&mut TextColor>,
    mut images: Query<&mut ImageNode>,
) {
    for (entity, mut toast, mut bg, mut border, mut tf, children) in &mut toasts {
        toast.age += time.delta_secs();
        if toast.age >= toast.lifetime {
            commands.entity(entity).try_despawn();
            continue;
        }
        let slide = (toast.age / 0.18).min(1.0);
        tf.translation = Val2::px(0.0, 10.0 * (1.0 - slide));
        let alpha = (toast.lifetime - toast.age).clamp(0.0, 1.0).min(slide);
        bg.0.set_alpha(alpha * 0.97);
        let b = &mut *border;
        b.left.set_alpha(alpha);
        b.top.set_alpha(alpha * 0.35);
        b.right.set_alpha(alpha * 0.35);
        b.bottom.set_alpha(alpha * 0.35);
        for child in children.iter() {
            if let Ok(mut tc) = texts.get_mut(child) {
                tc.0.set_alpha(alpha);
            }
            if let Ok(mut img) = images.get_mut(child) {
                img.color.set_alpha(alpha);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// The journal: every past notification
// ---------------------------------------------------------------------------------------
#[derive(Resource, Default)]
pub struct JournalUi {
    pub open: bool,
    /// the long entries opened to their whole text (by place in the journal)
    pub expanded: std::collections::HashSet<usize>,
}

/// An entry this long, or of several lines, shows its start until it is tapped open.
pub const JOURNAL_BRIEF: usize = 110;

/// What a long entry shows until it is opened: its first line, cut at a word to about
/// JOURNAL_BRIEF letters, and an ellipsis. None when it is short enough to show whole.
pub fn journal_brief(text: &str) -> Option<String> {
    let first = text.lines().next().unwrap_or_default();
    if first.chars().count() <= JOURNAL_BRIEF && !text.contains('\n') {
        return None;
    }
    let mut out = String::new();
    for word in first.split(' ') {
        if !out.is_empty() && out.chars().count() + 1 + word.chars().count() > JOURNAL_BRIEF {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    Some(format!("{}…", out.trim_end_matches([',', '.', ':', ';'])))
}

#[derive(Component)]
pub struct JournalRoot;
#[derive(Component)]
pub struct JournalBackdrop;
#[derive(Component)]
pub struct JournalClose;
/// The list (rebuilt while the dialog is open and the journal changes).
#[derive(Component)]
pub struct JournalList;
/// One entry in the list (the checks read them); a long one opens and closes with a tap.
#[derive(Component)]
pub struct JournalRow(pub usize);
/// The words of an entry.
#[derive(Component)]
pub struct JournalRowText;

pub fn spawn_journal(mut commands: Commands, fonts: Res<UiFonts>, assets: Res<AssetServer>) {
    commands
        .spawn((
            JournalRoot,
            // the keyboard stays inside the dialog while it shows
            crate::ui::focus::FocusCover,
            GlobalZIndex(940),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
            Name::new("Journal"),
        ))
        .with_children(|root| {
            root.spawn((
                JournalBackdrop,
                Button,
                crate::ui::focus::NoFocus,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.02, 0.62)),
            ));
            root.spawn((
                Node {
                    border_radius: BorderRadius::all(Val::Px(theme::R_LG)),
                    width: Val::Px(620.0),
                    max_width: Val::Percent(94.0),
                    max_height: Val::Percent(90.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(20.0)),
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(1.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(theme::SURFACE),
                BorderColor::all(theme::LINE_STRONG),
                theme::shadow(40.0, 14.0, 0.6),
                Pickable::default(),
            ))
            .with_children(|dialog| {
                dialog
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_children(|h| {
                        h.spawn(Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() })
                            .with_children(|t| {
                                t.spawn(theme::icon(&assets, "bell", 22.0, theme::GOLD));
                                t.spawn(theme::label(
                                    &fonts,
                                    "Notifications",
                                    theme::XL,
                                    theme::Weight::Semibold,
                                    theme::TEXT,
                                ));
                            });
                        theme::spawn_icon_button(h, &assets, "close", 32.0, theme::TEXT_2, JournalClose);
                    });
                dialog.spawn(theme::label(
                    &fonts,
                    "Every discovery and milestone so far, newest first. Tap a shortened one to read all of it.",
                    theme::XS,
                    theme::Weight::Regular,
                    theme::TEXT_3,
                ));
                dialog.spawn((
                    JournalList,
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        flex_shrink: 1.0,
                        min_height: Val::Px(0.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollPosition::default(),
                    Pickable::default(),
                ));
            });
        });
}

pub fn journal_input_system(
    mut ui: ResMut<JournalUi>,
    closers: Query<(), (With<Clicked>, Or<(With<JournalClose>, With<JournalBackdrop>)>)>,
    rows: Query<&JournalRow, With<Clicked>>,
    mut was_open: Local<bool>,
) {
    // each opening starts with every entry closed
    if ui.open && !*was_open {
        ui.expanded.clear();
    }
    *was_open = ui.open;
    for r in &rows {
        if !ui.expanded.remove(&r.0) {
            ui.expanded.insert(r.0);
        }
    }
    if !closers.is_empty() {
        ui.open = false;
    }
}

/// Shows the dialog while open, and lists the journal newest first.
pub fn journal_view_system(
    mut commands: Commands,
    ui: Res<JournalUi>,
    journal: Res<Journal>,
    fonts: Option<Res<UiFonts>>,
    assets: Res<AssetServer>,
    mut root: Query<&mut Node, With<JournalRoot>>,
    mut list: Query<(Entity, &mut ScrollPosition), With<JournalList>>,
    mut shown: Local<bool>,
) {
    if let Ok(mut n) = root.single_mut() {
        let d = if ui.open { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    if !ui.open {
        *shown = false;
        return;
    }
    if !(ui.is_changed() || journal.is_changed()) {
        return;
    }
    let (Some(fonts), Ok((list, mut scroll))) = (fonts, list.single_mut()) else { return };
    // opening starts at the top; opening an entry keeps the list where it is
    if ui.is_changed() && !*shown {
        scroll.0 = Vec2::ZERO;
    }
    *shown = true;
    commands.entity(list).despawn_children();
    commands.entity(list).with_children(|l| {
        if journal.0.is_empty() {
            l.spawn(theme::label(
                &fonts,
                "Nothing yet: your discoveries will be listed here.",
                theme::SM,
                theme::Weight::Regular,
                theme::TEXT_3,
            ));
        }
        for (i, e) in journal.0.iter().enumerate().rev() {
            let accent = e.kind.accent();
            let brief = journal_brief(&e.text);
            let open = ui.expanded.contains(&i);
            let mut row = l.spawn((
                JournalRow(i),
                Node {
                    border_radius: BorderRadius::all(Val::Px(theme::R_SM)),
                    flex_shrink: 0.0,
                    column_gap: Val::Px(10.0),
                    align_items: AlignItems::Center,
                    padding: UiRect::new(Val::Px(10.0), Val::Px(10.0), Val::Px(6.0), Val::Px(6.0)),
                    border: UiRect::left(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(theme::mix(theme::RAISED, accent, 0.06)),
                BorderColor::all(accent),
            ));
            // a shortened entry is a button that opens (and closes) it
            if brief.is_some() {
                row.insert((Button, crate::ui::focus::NoFocus, Pickable::default()));
            }
            row.with_children(|r| {
                r.spawn(theme::icon(&assets, e.kind.icon(), 16.0, accent));
                let text = match (&brief, open) {
                    (Some(b), false) => b.clone(),
                    _ => e.text.clone(),
                };
                r.spawn((
                    JournalRowText,
                    Text::new(text),
                    TextFont { font: fonts.main.clone().into(), font_size: FontSize::Px(theme::SM), ..default() },
                    TextColor(theme::TEXT),
                    TextLayout::linebreak(LineBreak::WordBoundary),
                    Node { flex_shrink: 1.0, flex_grow: 1.0, ..default() },
                    Pickable::IGNORE,
                ));
                if brief.is_some() {
                    // the dropdown's chevron: down to open, up to close
                    r.spawn((
                        theme::icon(&assets, "chevron", 14.0, theme::TEXT_2),
                        UiTransform::from_rotation(Rot2::degrees(if open { -90.0 } else { 90.0 })),
                    ));
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn news_that_arrives_together_folds_into_a_pop_up_a_kind_only_without_room() {
        let m = |t: &str| (ToastKind::Milestone, t.to_string());
        let h = |t: &str| (ToastKind::Hint, t.to_string());
        let burst = vec![m("Goal reached: Bronze."), h("Nothing happened."), m("New materials: Grapes")];
        // room for them all: each its own pop-up, in order
        assert_eq!(fold(burst.clone(), 3), burst);
        // room for two: the milestones share one, their lines in the order they came
        assert_eq!(fold(burst, 2), vec![m("Goal reached: Bronze.\nNew materials: Grapes"), h("Nothing happened.")]);
    }

    #[test]
    fn a_long_entry_shows_its_start_until_opened() {
        assert_eq!(journal_brief("Discovered Ammonia"), None);
        let names: Vec<String> = (1..=30).map(|i| format!("Material {i}")).collect();
        let long = format!("New materials: {}", names.join(", "));
        let b = journal_brief(&long).unwrap();
        assert!(b.ends_with('…') && b.chars().count() <= JOURNAL_BRIEF + 1, "{b}");
        assert!(long.starts_with(b.trim_end_matches('…')), "cut mid-word: {b}");
        // several lines folded together open too
        assert!(journal_brief("Goal reached: Bronze.\nNew materials: Grapes").is_some());
    }
}
