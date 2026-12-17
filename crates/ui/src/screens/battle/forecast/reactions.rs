//! The forecast's reaction lines (ticket 1440; `magic.md`, *The forecast
//! always shows it*): every reaction an attack would cause, shown before
//! the player commits, like Into the Breach. For each side whose hit would
//! react: the pair reaction with the target's mark, its name and its
//! numbers, then what the hit does to the tile under the target, a row
//! each, every row after the first starting `· ` (read down:
//! `Melt ×1.5 · water freezes · rooted`), so each fits the panel. The
//! counter's first row starts `Counter:`. Shown as what happens *if* the
//! strike hits; nothing here is computed, it is read from
//! [`AttackPreview`] and the element rules.

use crate::prelude::*;

use trpg_core::{
    AttackPreview, BattleState, MarkEffect, ReactionEffect, ReactionPreview, StateId,
    TileReactionPreview, UnitId,
};

use shuyi_ui::text::ToArg;

use super::super::info::{element_name, stat_name};
use crate::words::Words;

/// The reaction lines of `p`, an attack by `attacker`: its own, then its
/// target's counter's.
pub(super) fn reaction_notes(
    (state, words): (&BattleState, Words<'_>),
    p: &AttackPreview,
    attacker: UnitId,
) -> Vec<String> {
    let mut sides: Vec<UnitId> = Vec::new();
    let strikers = p
        .reactions
        .iter()
        .map(|r| r.by)
        .chain(p.tiles.iter().map(|t| t.by));
    for by in strikers {
        if !sides.contains(&by) {
            sides.push(by);
        }
    }
    sides.sort_by_key(|&by| by != attacker);
    sides
        .into_iter()
        .flat_map(|by| {
            let mut parts: Vec<String> = Vec::new();
            for r in p.reactions.iter().filter(|r| r.by == by) {
                parts.extend(pair_parts((state, words), r));
            }
            for t in p.tiles.iter().filter(|t| t.by == by) {
                parts.extend(tile_parts((state, words), t));
            }
            let mut rows: Vec<String> = Vec::new();
            for (i, part) in parts.into_iter().enumerate() {
                rows.push(match (i, by == attacker) {
                    (0, true) => part,
                    (0, false) => words.text_with("battle.forecast.counter", &[("what", &part)]),
                    _ => format!("· {part}"),
                });
            }
            rows
        })
        .collect()
}

/// A pair reaction's name, by its id in `elements.ron` (`melt`), if it is
/// one of the game's.
pub fn reaction_name<'a>(words: Words<'a>, id: &str) -> Option<&'a str> {
    let key = match id {
        "melt" => "battle.reaction.melt",
        "vaporize" => "battle.reaction.vaporize",
        "overload" => "battle.reaction.overload",
        "ignite" => "battle.reaction.ignite",
        "frozen" => "battle.reaction.frozen",
        "charged" => "battle.reaction.charged",
        "brittle" => "battle.reaction.brittle",
        "washed_off" => "battle.reaction.washed_off",
        "swirl" => "battle.reaction.swirl",
        _ => return None,
    };
    Some(words.text(key))
}

/// The forecast's words of a tile state `id`: its name (`wet`), a tile
/// holding it (`wet ground`), and a tile getting it (`{tile} gets wet`).
fn state_keys(id: &StateId) -> Option<[&'static str; 3]> {
    Some(match id.0.as_str() {
        "wet" => [
            "battle.state.wet",
            "battle.state.wet_tile",
            "battle.forecast.tile_wet",
        ],
        "burning" => [
            "battle.state.burning",
            "battle.state.burning_tile",
            "battle.forecast.tile_burning",
        ],
        "frozen" => [
            "battle.state.frozen",
            "battle.state.frozen_tile",
            "battle.forecast.tile_frozen",
        ],
        "steam" => [
            "battle.state.steam",
            "battle.state.steam_tile",
            "battle.forecast.tile_steam",
        ],
        "charged" => [
            "battle.state.charged",
            "battle.state.charged_tile",
            "battle.forecast.tile_charged",
        ],
        "oily" => [
            "battle.state.oily",
            "battle.state.oily_tile",
            "battle.forecast.tile_oily",
        ],
        _ => return None,
    })
}

/// `percent` as a multiplier: `150` → `1.5`, `200` → `2`.
fn times(percent: i32) -> String {
    let (whole, tenths) = (percent / 100, (percent % 100) / 10);
    if tenths == 0 {
        format!("{whole}")
    } else {
        format!("{whole}.{tenths}")
    }
}

/// The parts of pair reaction `r`: its name with its damage change first,
/// then what else it does.
fn pair_parts((state, words): (&BattleState, Words<'_>), r: &ReactionPreview) -> Vec<String> {
    let Some(name) = reaction_name(words, &r.id.0).map(str::to_owned) else {
        return Vec::new();
    };
    let rules = &state.terrain().elements.marks;
    let effects = rules
        .pair(r.pair.0, r.pair.1)
        .map_or_else(Vec::new, |pair| pair.effects.clone());
    let mut head = name;
    let mut rest = Vec::new();
    let others = r.others.len().to_string();
    let first = r.others.first().map_or(0, |&(_, n)| n).to_string();
    for effect in &effects {
        match *effect {
            MarkEffect::Multiply(percent) => {
                let n = times(percent);
                head = format!(
                    "{head} {}",
                    words.text_with("battle.forecast.times", &[("n", &n)])
                );
            }
            MarkEffect::Plus(plus) => {
                let n = plus.to_string();
                head = format!(
                    "{head} {}",
                    words.text_with("battle.forecast.plus", &[("n", &n)])
                );
            }
            // The tile's own line says it catches fire.
            MarkEffect::Burn => {}
            MarkEffect::Root => rest.push(words.text("battle.forecast.rooted").to_owned()),
            MarkEffect::Jump { mark, .. } => rest.push(words.text_with(
                "battle.forecast.jump",
                &[
                    ("n", &first),
                    ("count", &others),
                    ("element", &element_name(words, mark)),
                ],
            )),
            MarkEffect::Stat(stat, n) => {
                let n = signed(n);
                let stat = stat_name(words, stat);
                rest.push(words.text_with("battle.forecast.stat", &[("stat", &stat), ("n", &n)]));
            }
            MarkEffect::HurtAround(_) => rest.push(words.text_with(
                "battle.forecast.around",
                &[("n", &first), ("count", &others)],
            )),
            MarkEffect::PushAround => {
                rest.push(words.text("battle.forecast.pushed_away").to_owned());
            }
            MarkEffect::Spread(element) => rest.push(words.text_with(
                "battle.forecast.spread",
                &[
                    ("element", &element_name(words, element)),
                    ("count", &others),
                ],
            )),
        }
    }
    core::iter::once(head).chain(rest).collect()
}

/// `n` with its sign, the minus a real one: `+2`, `−3`.
fn signed(n: i32) -> String {
    if n < 0 {
        format!("−{}", n.unsigned_abs())
    } else {
        format!("+{n}")
    }
}

/// The name of tile state `id` (`wet`).
fn state_word<'a>(words: Words<'a>, id: &StateId) -> Option<&'a str> {
    state_keys(id).map(|[name, _, _]| words.text(name))
}

/// How the forecast names the tile `t` reacts with: the state it holds of
/// its own (`wet ground`), else its terrain's name (`water`).
fn tile_name((state, words): (&BattleState, Words<'_>), t: &TileReactionPreview) -> String {
    let stored = state.map().states.states.contains_key(&t.pos);
    if let Some([_, held, _]) = t.state.as_ref().filter(|_| stored).and_then(state_keys) {
        return words.text(held).to_owned();
    }
    let terrain = state.terrain().get(t.terrain);
    terrain.map_or_else(String::new, |r| words.terrain(r).to_lowercase())
}

/// What hit `t` does to its tile, a part per effect of its row.
fn tile_parts((state, words): (&BattleState, Words<'_>), t: &TileReactionPreview) -> Vec<String> {
    let tile = tile_name((state, words), t);
    let with = |key: &str, args: &[(&str, &str)]| {
        let mut all: Vec<(&str, &dyn ToArg)> = vec![("tile", &tile)];
        for (name, value) in args {
            all.push((name, value));
        }
        words.text_with(key, &all)
    };
    t.effects
        .iter()
        .filter_map(|effect| {
            Some(match effect {
                ReactionEffect::Set(to) => with(state_keys(to)?[2], &[]),
                ReactionEffect::Clear => with("battle.forecast.tile.clear", &[]),
                ReactionEffect::Ignite => with("battle.forecast.tile.ignite", &[]),
                ReactionEffect::PutOut => with("battle.forecast.tile.put_out", &[]),
                ReactionEffect::Longer(n) => {
                    with("battle.forecast.tile.longer", &[("n", &n.to_string())])
                }
                ReactionEffect::Blaze { damage, .. } => {
                    with("battle.forecast.tile.blaze", &[("n", &damage.to_string())])
                }
                ReactionEffect::Bump(n) => {
                    with("battle.forecast.tile.bump", &[("n", &n.to_string())])
                }
                ReactionEffect::Root => words.text("battle.forecast.rooted").to_owned(),
                ReactionEffect::Shock { .. } => with("battle.forecast.tile.shock", &[]),
                ReactionEffect::Hurt(n) => {
                    with("battle.forecast.tile.hurt", &[("n", &n.to_string())])
                }
                ReactionEffect::HurtAround(n) => {
                    with("battle.forecast.tile.hurt_around", &[("n", &n.to_string())])
                }
                ReactionEffect::Swirl(s) => {
                    let what = state_word(words, s)?;
                    // check-text: not player text (a placeholder's name)
                    with("battle.forecast.tile.swirl", &[("state", what)])
                }
                ReactionEffect::Onward => with("battle.forecast.tile.onward", &[]),
                ReactionEffect::Push(n) => {
                    with("battle.forecast.tile.push", &[("n", &n.to_string())])
                }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_percent_reads_as_a_multiplier() {
        assert_eq!(times(150), "1.5");
        assert_eq!(times(200), "2");
        assert_eq!(times(125), "1.2");
        assert_eq!(signed(-3), "−3");
        assert_eq!(signed(2), "+2");
    }

    #[test]
    fn every_reaction_and_state_has_its_words() {
        let words = Words::ENGLISH;
        for id in [
            "melt", "vaporize", "overload", "ignite", "frozen", "charged", "brittle",
        ] {
            assert!(reaction_name(words, id).is_some(), "{id}");
        }
        for id in ["washed_off", "swirl"] {
            assert!(reaction_name(words, id).is_some(), "{id}");
        }
        for id in ["wet", "burning", "frozen", "steam", "charged", "oily"] {
            let keys = state_keys(&StateId::new(id)).unwrap();
            for key in keys {
                assert!(!words.text(key).is_empty(), "{key}");
            }
        }
        assert_eq!(state_keys(&StateId::new("mud")), None);
    }
}
