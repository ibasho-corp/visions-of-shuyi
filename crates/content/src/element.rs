//! Element states on tiles and their reactions (`assets/data/elements.ron`,
//! `docs/design/magic.md` *Element states on tiles*): becomes the
//! [`ElementRules`] of the terrain table.
use crate::prelude::*;

use alloc::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use trpg_core::{
    BurningRule, Element, ElementRules, KegRules, On, ReactionEffect, StatValue, StateDef, StateId,
    TerrainId, TerrainState,
};

use crate::bundle;
use crate::error::ContentError;
use crate::ron_loader::parse_ron;
use crate::terrain::{TerrainDef, line_of};

/// Path of the element file inside the asset bundle.
pub const ELEMENTS_PATH: &str = "data/elements.ron";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    ground: String,
    states: Vec<RawState>,
    terrains: Vec<RawTerrainState>,
    #[serde(default)]
    burning: Option<RawBurning>,
    reactions: Vec<(Element, RawOn, Vec<RawEffect>)>,
    /// Powder kegs' numbers (ticket 1443); the design's starting values
    /// if left out.
    #[serde(default)]
    keg: Option<RawKeg>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawKeg {
    reach: u32,
    damage: StatValue,
    fuse: u8,
    #[serde(default)]
    slick: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawState {
    id: String,
    rounds: Option<u8>,
    #[serde(default)]
    then: Option<String>,
    #[serde(default)]
    move_cost: u8,
    #[serde(default)]
    shock: StatValue,
    #[serde(default)]
    blocks_range: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTerrainState {
    terrain: String,
    state: String,
    #[serde(default)]
    over: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBurning {
    terrain: String,
    damage: StatValue,
    #[serde(default)]
    leaves: Vec<(String, String)>,
}

#[derive(Deserialize)]
enum RawOn {
    State(String),
    Terrain(String),
    Ground,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
enum RawEffect {
    Set(String),
    Clear,
    Ignite,
    PutOut,
    Longer(u8),
    Blaze { through: String, damage: StatValue },
    Bump(StatValue),
    Root,
    Shock { through: String, reach: u32 },
    Hurt(StatValue),
    HurtAround(StatValue),
    Swirl(String),
    Onward,
    Push(StatValue),
}

/// Loads the embedded element file into `terrain`'s rules. Terrain ids are
/// `terrain`'s; errors leave its rules without elements.
pub fn load_into(terrain: &mut TerrainDef) -> Result<(), Vec<ContentError>> {
    let display = bundle::display_path(ELEMENTS_PATH);
    let source = bundle::file(ELEMENTS_PATH).ok_or_else(|| {
        vec![ContentError::new(
            &display,
            "file not found in asset bundle",
        )]
    })?;
    terrain.rules.elements = from_source(&display, &source, terrain)?;
    Ok(())
}

/// Parses and validates element `source`, attributing errors to `file`,
/// with terrain and movement type ids from `terrain`. Reports every
/// problem found.
pub fn from_source(
    file: &str,
    source: &str,
    terrain: &TerrainDef,
) -> Result<ElementRules, Vec<ContentError>> {
    let raw: RawFile = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut v = Check {
        file,
        source,
        terrain,
        known: raw.states.iter().map(|s| s.id.clone()).collect(),
        errors: Vec::new(),
    };
    let ground = terrain.rules.movement_type(&raw.ground);
    if ground.is_none() {
        v.error(
            "ground",
            format!("unknown movement type \"{}\"", raw.ground),
        );
    }
    let mut states = BTreeMap::new();
    for s in raw.states {
        let needle = format!("id: \"{}\"", s.id);
        let then = s.then.as_deref().map(|t| v.state(&needle, t));
        let def = StateDef {
            rounds: s.rounds,
            then,
            move_cost: s.move_cost,
            shock: v.not_negative(&needle, s.shock),
            blocks_range: s.blocks_range,
        };
        if states.insert(StateId(s.id.clone()), def).is_some() {
            v.error(&needle, format!("duplicate state \"{}\"", s.id));
        }
    }
    let mut terrains = BTreeMap::new();
    for t in raw.terrains {
        let needle = format!("terrain: \"{}\"", t.terrain);
        let id = v.terrain(&needle, &t.terrain);
        let held = TerrainState {
            state: v.state(&needle, &t.state),
            over: t.over.iter().map(|o| v.terrain(&needle, o)).collect(),
        };
        if terrains.insert(id, held).is_some() {
            v.error(
                &needle,
                format!("terrain \"{}\" is listed twice", t.terrain),
            );
        }
    }
    let burning = raw.burning.map(|b| {
        let needle = "burning:";
        let rule = BurningRule {
            terrain: v.terrain(needle, &b.terrain),
            damage: v.not_negative(needle, b.damage),
            leaves: b
                .leaves
                .iter()
                .map(|(from, to)| (v.terrain(needle, from), v.terrain(needle, to)))
                .collect(),
        };
        if !terrains.contains_key(&rule.terrain) {
            v.error(needle, format!("terrain \"{}\" holds no state", b.terrain));
        }
        rule
    });
    let keg = v.keg(raw.keg);
    let mut reactions = BTreeMap::new();
    for (element, on, effects) in raw.reactions {
        let (on, label) = match on {
            RawOn::State(s) => (
                On::State(v.state("reactions", &s)),
                format!("State(\"{s}\")"),
            ),
            RawOn::Terrain(t) => (
                On::Terrain(v.terrain("reactions", &t)),
                format!("Terrain(\"{t}\")"),
            ),
            RawOn::Ground => (On::Ground, "Ground".to_owned()),
        };
        let needle = format!("({element:?}, {label}");
        if element == Element::None {
            v.error(&needle, "an element of None never reacts".into());
        }
        if effects.is_empty() {
            v.error(&needle, format!("{element:?} on {label} does nothing"));
        }
        let effects = effects.into_iter().map(|e| v.effect(&needle, e)).collect();
        if reactions.insert((element, on), effects).is_some() {
            v.error(&needle, format!("{element:?} on {label} is listed twice"));
        }
    }
    if v.errors.is_empty() {
        Ok(ElementRules {
            states,
            terrains,
            burning,
            ground,
            reactions,
            keg,
        })
    } else {
        Err(v.errors)
    }
}

/// Checks ids and numbers, gathering every problem.
struct Check<'a> {
    file: &'a str,
    source: &'a str,
    terrain: &'a TerrainDef,
    known: BTreeSet<String>,
    errors: Vec<ContentError>,
}

impl Check<'_> {
    /// An error at the first line holding `needle`.
    fn error(&mut self, needle: &str, message: String) {
        let e = ContentError::new(self.file, message);
        self.errors.push(match line_of(self.source, needle) {
            Some(l) => e.at(l, None),
            None => e,
        });
    }

    fn state(&mut self, needle: &str, id: &str) -> StateId {
        if !self.known.contains(id) {
            self.error(needle, format!("unknown state \"{id}\""));
        }
        StateId(id.to_owned())
    }

    fn terrain(&mut self, needle: &str, id: &str) -> TerrainId {
        self.terrain.display.id_of(id).unwrap_or_else(|| {
            self.error(needle, format!("unknown terrain \"{id}\""));
            TerrainId(0)
        })
    }

    /// The kegs' numbers of `raw`, the design's if left out.
    fn keg(&mut self, raw: Option<RawKeg>) -> KegRules {
        raw.map_or_else(KegRules::default, |k| KegRules {
            reach: k.reach,
            damage: self.not_negative("keg:", k.damage),
            fuse: k.fuse,
            slick: k.slick.map(|s| self.state("keg:", &s)),
        })
    }

    fn not_negative(&mut self, needle: &str, n: StatValue) -> StatValue {
        if n < 0 {
            self.error(needle, format!("{n} can't be negative"));
        }
        n
    }

    fn effect(&mut self, needle: &str, raw: RawEffect) -> ReactionEffect {
        match raw {
            RawEffect::Set(s) => ReactionEffect::Set(self.state(needle, &s)),
            RawEffect::Clear => ReactionEffect::Clear,
            RawEffect::Ignite => ReactionEffect::Ignite,
            RawEffect::PutOut => ReactionEffect::PutOut,
            RawEffect::Longer(n) => ReactionEffect::Longer(n),
            RawEffect::Blaze { through, damage } => ReactionEffect::Blaze {
                through: self.state(needle, &through),
                damage: self.not_negative(needle, damage),
            },
            RawEffect::Bump(n) => ReactionEffect::Bump(self.not_negative(needle, n)),
            RawEffect::Root => ReactionEffect::Root,
            RawEffect::Shock { through, reach } => ReactionEffect::Shock {
                through: self.state(needle, &through),
                reach,
            },
            RawEffect::Hurt(n) => ReactionEffect::Hurt(self.not_negative(needle, n)),
            RawEffect::HurtAround(n) => ReactionEffect::HurtAround(self.not_negative(needle, n)),
            RawEffect::Swirl(s) => ReactionEffect::Swirl(self.state(needle, &s)),
            RawEffect::Onward => ReactionEffect::Onward,
            RawEffect::Push(n) => ReactionEffect::Push(self.not_negative(needle, n)),
        }
    }
}

#[cfg(test)]
mod tests;
