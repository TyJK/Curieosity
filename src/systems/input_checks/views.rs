// src/systems/input_checks/views.rs
//
// Interaction checks for the views reworked from playing: the vessel picker's cards and tier
// lists, the notifications' long entries, the tech tree's search and its era percentages,
// and the library's count of uses still to discover. A child of input_checks.rs, so it
// shares its check language (targets, ops, verifies) and helpers.
use super::*;
use crate::data::common::ProcessType::*;
use crate::ui::codex::{CodexState, CodexUndiscovered};
use crate::ui::process_toolbar::{TierList, TierListScroll, VesselPicker, VesselPickerGrid};
use crate::ui::tech_tree::{
    percent, TechBandBar, TechBandCount, TechMode, TechSearch, TechSearchBox, TechSearchCount, TechSearchStep,
    TechTreeState,
};
use crate::ui::theme;
use crate::ui::toasts::{journal_brief, Journal, JournalRow, JournalRowText, JournalUi, ToastKind};

/// A node's rectangle on screen, in logical pixels.
fn rect(w: &mut World, e: Entity) -> Option<Rect> {
    let sf = w.query_filtered::<&Window, With<PrimaryWindow>>().iter(w).next().map(|w| w.scale_factor())?;
    let (cn, tf) = w.query::<(&ComputedNode, &UiGlobalTransform)>().get(w, e).ok()?;
    (cn.size.x > 0.0).then(|| Rect::from_center_size(tf.translation / sf, cn.size / sf))
}

fn all<C: Component>(w: &mut World) -> Vec<Entity> {
    w.query_filtered::<Entity, With<C>>().iter(w).collect()
}

fn ancestor_with<C: Component>(w: &World, mut e: Entity) -> Option<Entity> {
    while let Some(p) = w.get::<ChildOf>(e).map(|c| c.parent()) {
        if w.get::<C>(p).is_some() {
            return Some(p);
        }
        e = p;
    }
    None
}

/// Each letter of `word` as a key press.
fn type_word(word: &str) -> Vec<Op> {
    word.chars()
        .filter_map(|c| {
            let k = match c.to_ascii_lowercase() {
                'a' => KeyCode::KeyA,
                'b' => KeyCode::KeyB,
                'c' => KeyCode::KeyC,
                'd' => KeyCode::KeyD,
                'e' => KeyCode::KeyE,
                'f' => KeyCode::KeyF,
                'g' => KeyCode::KeyG,
                'h' => KeyCode::KeyH,
                'i' => KeyCode::KeyI,
                'l' => KeyCode::KeyL,
                'm' => KeyCode::KeyM,
                'n' => KeyCode::KeyN,
                'o' => KeyCode::KeyO,
                'p' => KeyCode::KeyP,
                'r' => KeyCode::KeyR,
                's' => KeyCode::KeyS,
                't' => KeyCode::KeyT,
                'u' => KeyCode::KeyU,
                'w' => KeyCode::KeyW,
                'y' => KeyCode::KeyY,
                _ => return None,
            };
            Some(Op::Key(k))
        })
        .collect()
}

/// Every tier button sits inside its card, and nothing sticks out of a card's edge.
fn tier_buttons_inside_cards() -> Verify {
    verify(|w| {
        let buttons = all::<PickTiers>(w);
        if buttons.is_empty() {
            return Err("no tier buttons".into());
        }
        for b in buttons {
            let fam = w.get::<PickTiers>(b).map(|t| t.0).unwrap_or_default();
            let card = ancestor_with::<PickFamily>(w, b).ok_or(format!("the {fam} tier button has no card"))?;
            let (Some(br), Some(cr)) = (rect(w, b), rect(w, card)) else { continue };
            if br.min.x < cr.min.x - 0.5 || br.max.x > cr.max.x + 0.5 || br.min.y < cr.min.y - 0.5 {
                return Err(format!("the {fam} tier button {br:?} sticks out of its card {cr:?}"));
            }
        }
        Ok(())
    })
}

/// The open tier list is a row of the grid: as wide as the grid, and no card over it.
fn tier_list_is_a_row(fam: &'static str) -> Verify {
    verify(move |w| {
        let list = all::<TierList>(w);
        let [l] = list.as_slice() else { return Err(format!("{} tier lists open", list.len())) };
        if w.get::<TierList>(*l).map(|t| t.0) != Some(fam) {
            return Err(format!("the open list isn't {fam}'s"));
        }
        let lr = rect(w, *l).ok_or("the list isn't laid out")?;
        let grid = first::<VesselPickerGrid>(w, |_| true).ok_or("no grid")?;
        let gr = rect(w, grid).ok_or("the grid isn't laid out")?;
        if lr.width() < gr.width() * 0.9 {
            return Err(format!("the list is {:.0} wide in a grid {:.0} wide", lr.width(), gr.width()));
        }
        for c in all::<PickFamily>(w) {
            if let Some(cr) = rect(w, c) {
                if !cr.intersect(lr).is_empty() {
                    return Err(format!("a card {cr:?} lies over the list {lr:?}"));
                }
            }
        }
        // every vessel in it shows inside the grid's view
        for v in all::<PickVessel>(w) {
            let vr = rect(w, v).ok_or("a tier row isn't laid out")?;
            if vr.max.y > gr.max.y + 1.0 || vr.min.y < gr.min.y - 1.0 {
                return Err(format!("a tier row {vr:?} is outside the grid's view {gr:?}"));
            }
        }
        Ok(())
    })
}

pub(super) fn views_checks() -> Vec<Check> {
    let mut v = Vec::new();
    v.push(check(
        "Lab: vessels",
        "A card's tier button sits in its corner, and its tier list opens as a row of its own",
        vec![
            setup(new_game),
            setup(unlock_all),
            setup(|w| w.resource_mut::<VesselPicker>().open = true),
            Op::Wait(6),
            Op::Expect(tier_buttons_inside_cards()),
            Op::Click(target("the Heat card's tier button", |w| {
                let e = first::<PickTiers>(w, |t| t.0 == "Heat")?;
                point_in(w, e, 0.5, 0.5)
            })),
            Op::Until(state("the tier list opened", |w| w.resource::<VesselPicker>().tiers == Some("Heat")), 30),
            Op::Until(state("the list has settled", |w| w.resource::<TierListScroll>().0 == 0), 30),
            Op::Until(tier_list_is_a_row("Heat"), 30),
            Op::Expect(tier_buttons_inside_cards()),
            Op::Shot("the vessel picker with the Heat tiers open"),
            // the last family's list too, which has to scroll into view
            Op::Click(target("the Fabrication card's tier button", |w| {
                let e = first::<PickTiers>(w, |t| t.0 == "Fabrication")?;
                point_in(w, e, 0.5, 0.5)
            })),
            Op::Until(
                state("Fabrication's list opened", |w| w.resource::<VesselPicker>().tiers == Some("Fabrication")),
                30,
            ),
            Op::Until(state("the list has settled", |w| w.resource::<TierListScroll>().0 == 0), 30),
            Op::Until(tier_list_is_a_row("Fabrication"), 40),
            Op::Click(target("the Crystal Puller in the list", |w| {
                let e = first::<PickVessel>(w, |v| v.0 == CrystalPuller)?;
                point_in(w, e, 0.5, 0.5)
            })),
            Op::Until(
                verify(|w| card(w, CrystalPuller).map(|_| ()).ok_or_else(|| "no Crystal Puller on the bench".into())),
                60,
            ),
            setup(new_game),
            Op::Wait(6),
        ],
    ));
    const LONG: &str = "New materials: Sodium Chloride, Potassium Nitrate, Sulfur, Charcoal, Copper, Tin, Zinc, Lead, Iron, Silver, Gold, Mercury";
    const SHORT: &str =
        "New materials: Sodium Chloride, Potassium Nitrate, Sulfur, Charcoal, Copper and 7 more on the shelf";
    let row_text = |w: &mut World| -> Option<String> {
        let last = w.resource::<Journal>().0.len().checked_sub(1)?;
        let row = first::<JournalRow>(w, |r| r.0 == last)?;
        let kids: Vec<Entity> = w.get::<Children>(row)?.iter().collect();
        kids.into_iter()
            .find(|e| w.get::<JournalRowText>(*e).is_some())
            .and_then(|e| w.get::<Text>(e))
            .map(|t| t.0.clone())
    };
    v.push(check(
        "Notifications",
        "A pop-up that names a few keeps them all in the notifications, opened with a tap",
        vec![
            setup(|w| w.resource_mut::<Journal>().0.clear()),
            setup(|w| w.resource_mut::<crate::ui::toasts::Toasts>().push_full(ToastKind::Milestone, SHORT, LONG)),
            Op::Until(toast_says("New materials: Sodium Chloride"), 30),
            Op::Expect(verify(|w| {
                let j = &w.resource::<Journal>().0;
                match j.last() {
                    Some(e) if e.text == LONG => Ok(()),
                    other => Err(format!("the notifications keep {other:?}")),
                }
            })),
            setup(|w| w.resource_mut::<JournalUi>().open = true),
            Op::Wait(6),
            Op::Expect(verify(move |w| {
                let t = row_text(w).ok_or("no row for it")?;
                if Some(t.clone()) == journal_brief(LONG) {
                    Ok(())
                } else {
                    Err(format!("the row reads {t:?}, not its start"))
                }
            })),
            Op::Click(target("the shortened entry", |w| {
                let last = w.resource::<Journal>().0.len().checked_sub(1)?;
                let e = first::<JournalRow>(w, |r| r.0 == last)?;
                point_in(w, e, 0.5, 0.5)
            })),
            Op::Until(
                verify(move |w| match row_text(w) {
                    Some(t) if t == LONG => Ok(()),
                    t => Err(format!("opened, it reads {t:?}")),
                }),
                30,
            ),
            Op::Shot("a long notification opened"),
            Op::Click(target("the opened entry", |w| {
                let last = w.resource::<Journal>().0.len().checked_sub(1)?;
                let e = first::<JournalRow>(w, |r| r.0 == last)?;
                point_in(w, e, 0.5, 0.5)
            })),
            Op::Until(
                verify(move |w| match row_text(w) {
                    Some(t) if Some(t.clone()) == journal_brief(LONG) => Ok(()),
                    t => Err(format!("closed again, it reads {t:?}")),
                }),
                30,
            ),
            setup(|w| w.resource_mut::<JournalUi>().open = false),
            Op::Wait(4),
        ],
    ));

    let mut ops = vec![
        setup(new_game),
        setup(|w| {
            let mut t = w.resource_mut::<TechTreeState>();
            t.open = true;
            t.mode = TechMode::Graph;
            t.search.clear();
        }),
        Op::Wait(10),
        Op::Click(target("the tree's search", |w| {
            let e = first::<TechSearchBox>(w, |_| true)?;
            point_in(w, e, 0.5, 0.5)
        })),
    ];
    ops.extend(type_word("smelting"));
    ops.extend([
        Op::Until(
            verify(|w| {
                let s = w.resource::<TechSearch>();
                if s.matches.len() >= 3 {
                    Ok(())
                } else {
                    Err(format!("{} matches for smelting", s.matches.len()))
                }
            }),
            30,
        ),
        Op::Expect(verify(|w| {
            let first = w.resource::<TechSearch>().matches.first().copied();
            let sel = w.resource::<TechTreeState>().selected;
            if first.is_some() && sel == first {
                Ok(())
            } else {
                Err(format!("selected {sel:?}, first match {first:?}"))
            }
        })),
        Op::Wait(6),
        Op::Shot("the tree's search: a match ringed and selected"),
        Op::Click(target("the next match", |w| {
            let e = first::<TechSearchStep>(w, |s| s.0 == 1)?;
            point_in(w, e, 0.5, 0.5)
        })),
        Op::Until(
            verify(|w| {
                let s = w.resource::<TechSearch>();
                let t = w.resource::<TechTreeState>();
                if t.hit == 1 && t.selected == s.matches.get(1).copied() {
                    Ok(())
                } else {
                    Err(format!("on match {} with {:?} selected", t.hit, t.selected))
                }
            }),
            30,
        ),
        Op::Expect(verify(|w| {
            let n = w.resource::<TechSearch>().matches.len();
            let words: Vec<String> =
                w.query_filtered::<&Text, With<TechSearchCount>>().iter(w).map(|t| t.0.clone()).collect();
            if words.iter().any(|t| *t == format!("2 of {n}")) {
                Ok(())
            } else {
                Err(format!("the count reads {words:?}"))
            }
        })),
        // the list shows only the matches
        setup(|w| w.resource_mut::<TechTreeState>().mode = TechMode::List),
        Op::Wait(10),
        Op::Until(
            verify(|w| {
                let found = w.resource::<TechSearch>().found.clone();
                let rows: Vec<u32> = w.query::<&crate::ui::tech_tree::TechListEntry>().iter(w).map(|e| e.0).collect();
                if rows.is_empty() {
                    Err("no rows".into())
                } else if let Some(r) = rows.iter().find(|r| !found.contains(r)) {
                    Err(format!("step {r} shows, which doesn't match"))
                } else {
                    Ok(())
                }
            }),
            40,
        ),
        Op::Shot("the tree's list, searched"),
        setup(|w| {
            let mut t = w.resource_mut::<TechTreeState>();
            t.search.clear();
            t.mode = TechMode::Graph;
            t.open = false;
        }),
        Op::Wait(6),
    ]);
    v.push(check("Tech tree", "The search finds steps, rings them, and steps through them", ops));

    v.push(check(
        "Tech tree",
        "Each era shows its percentage, and a finished era turns gold",
        vec![
            setup(discover_everything),
            setup(|w| {
                // every step of the first era made
                let keys: Vec<String> =
                    w.resource::<RecipeDatabase>().authored.iter().filter(|r| r.epoch == 0).map(|r| r.key()).collect();
                w.resource_mut::<PlayerProgress>().made.extend(keys);
                let mut t = w.resource_mut::<TechTreeState>();
                t.open = true;
                t.mode = TechMode::Graph;
            }),
            Op::Wait(20),
            Op::Until(
                verify(|w| {
                    let counts: Vec<(String, Color)> = w
                        .query_filtered::<(&Text, &TextColor), With<TechBandCount>>()
                        .iter(w)
                        .map(|(t, c)| (t.0.clone(), c.0))
                        .collect();
                    let done = counts.iter().find(|(t, _)| t.ends_with("100%"));
                    match done {
                        Some((_, c)) if *c == theme::GOLD => {}
                        Some((t, _)) => return Err(format!("{t} isn't gold")),
                        None => return Err(format!("no era at 100%: {counts:?}")),
                    }
                    let bars: Vec<Color> =
                        w.query_filtered::<&BackgroundColor, With<TechBandBar>>().iter(w).map(|b| b.0).collect();
                    if bars.contains(&theme::GOLD) {
                        Ok(())
                    } else {
                        Err("no gold bar".into())
                    }
                }),
                60,
            ),
            Op::Expect(verify(|_| {
                if percent(0, 40) == 0 && percent(39, 40) == 97 && percent(40, 40) == 100 && percent(0, 0) == 0 {
                    Ok(())
                } else {
                    Err("percent() rounds wrongly".into())
                }
            })),
            Op::Shot("the tech tree with a finished era"),
            setup(|w| w.resource_mut::<TechTreeState>().open = false),
            setup(new_game),
            Op::Wait(6),
        ],
    ));

    v.push(check(
        "Library",
        "Recipes still to discover are counted in the discovery card's gold",
        vec![
            setup(new_game),
            setup(|w| {
                let id = sub_id(w, "Water").unwrap_or(1);
                w.resource_mut::<CodexState>().show(id);
            }),
            Op::Wait(12),
            Op::Until(
                verify(|w| {
                    let lines: Vec<(String, Color)> = w
                        .query_filtered::<(&Text, &TextColor), With<CodexUndiscovered>>()
                        .iter(w)
                        .map(|(t, c)| (t.0.clone(), c.0))
                        .collect();
                    if lines.is_empty() {
                        Err("no 'not discovered yet' line".into())
                    } else if lines.iter().all(|(_, c)| *c == theme::GOLD) {
                        Ok(())
                    } else {
                        Err(format!("not gold: {lines:?}"))
                    }
                }),
                40,
            ),
            setup(|w| w.resource_mut::<CodexState>().open = false),
            Op::Wait(4),
        ],
    ));
    v
}
