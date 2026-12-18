//! Element states on tiles and their reactions (`assets/data/elements.ron`,
//! `docs/design/magic.md` *Element states on tiles*): becomes the
//! [`ElementRules`] of the terrain table.
use crate::prelude::*;

use alloc::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use trpg_core::{
    BurningRule, Element, ElementRules, KegRules, LeadSwitch, MarkEffect, MarkRules, On,
    PairReaction, ReactionEffect, ReactionId, StatKind, StatValue, StateDef, StateId, TerrainId,
    TerrainState,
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
    /// Marks on units and their pair reactions (ticket 1439); none if left
    /// out.
    #[serde(default)]
    marks: Option<RawMarks>,
    /// When the lead may change element (ticket 1441): `BeforeBattle` if
    /// left out.
    #[serde(default)]
    lead_switch: LeadSwitch,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMarks {
    phases: u8,
    #[serde(default)]
    tiles: Vec<(String, Element)>,
    #[serde(default)]
    slows: Vec<(Element, StatValue)>,
    pairs: Vec<RawPair>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPair {
    pair: (Element, Element),
    id: String,
    effects: Vec<RawMarkEffect>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
enum RawMarkEffect {
    Multiply(StatValue),
    Plus(StatValue),
    Burn,
    Root,
    Jump { mark: Element, reach: u32 },
    Stat(StatKind, StatValue),
    HurtAround(StatValue),
    PushAround,
    Spread(Element),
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
    let (keg, marks) = (v.keg(raw.keg), v.marks(raw.marks));
    let mut reactions = BTreeMap::new();
    for (element, on, effects) in raw.reactions {
        let (on, label) = v.on(on);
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
            marks,
            lead_switch: raw.lead_switch,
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

    /// What a reaction row is on, and how the file writes it (for errors).
    fn on(&mut self, on: RawOn) -> (On, String) {
        match on {
            RawOn::State(s) => (
                On::State(self.state("reactions", &s)),
                format!("State(\"{s}\")"),
            ),
            RawOn::Terrain(t) => (
                On::Terrain(self.terrain("reactions", &t)),
                format!("Terrain(\"{t}\")"),
            ),
            RawOn::Ground => (On::Ground, "Ground".to_owned()),
        }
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

    /// The marks' rules of `raw`: every element a real one, each pair of
    /// two different ones and listed once, a mark lasting at least a phase.
    /// None left out: no pairs.
    fn marks(&mut self, raw: Option<RawMarks>) -> MarkRules {
        let Some(raw) = raw else {
            return MarkRules::default();
        };
        let needle = "marks:";
        if raw.phases == 0 {
            self.error(needle, "a mark must last at least 1 phase".into());
        }
        let mut tiles = BTreeMap::new();
        for (state, element) in raw.tiles {
            let id = self.state(needle, &state);
            self.element(needle, element);
            if tiles.insert(id, element).is_some() {
                self.error(needle, format!("state \"{state}\" is listed twice"));
            }
        }
        let mut slows = BTreeMap::new();
        for (element, mov) in raw.slows {
            self.element(needle, element);
            let mov = self.not_negative(needle, mov);
            if slows.insert(element, mov).is_some() {
                self.error(needle, format!("{element:?} slows twice"));
            }
        }
        let mut pairs = BTreeMap::new();
        for p in raw.pairs {
            let (a, b) = p.pair;
            let needle = format!("id: \"{}\"", p.id);
            self.element(&needle, a);
            self.element(&needle, b);
            if a == b {
                self.error(&needle, format!("{a:?} with itself only renews its mark"));
            }
            let effects = p
                .effects
                .into_iter()
                .map(|e| self.mark_effect(&needle, e))
                .collect();
            let reaction = PairReaction {
                id: ReactionId(p.id.clone()),
                effects,
            };
            if pairs.insert(MarkRules::key(a, b), reaction).is_some() {
                self.error(&needle, format!("{a:?} with {b:?} is listed twice"));
            }
        }
        MarkRules {
            phases: raw.phases,
            tiles,
            slows,
            pairs,
        }
    }

    /// Refuses `None`, which never marks.
    fn element(&mut self, needle: &str, element: Element) {
        if element == Element::None {
            self.error(needle, "an element of None never marks".into());
        }
    }

    fn mark_effect(&mut self, needle: &str, raw: RawMarkEffect) -> MarkEffect {
        match raw {
            RawMarkEffect::Multiply(n) => MarkEffect::Multiply(self.not_negative(needle, n)),
            RawMarkEffect::Plus(n) => MarkEffect::Plus(self.not_negative(needle, n)),
            RawMarkEffect::Burn => MarkEffect::Burn,
            RawMarkEffect::Root => MarkEffect::Root,
            RawMarkEffect::Jump { mark, reach } => {
                self.element(needle, mark);
                MarkEffect::Jump { mark, reach }
            }
            RawMarkEffect::Stat(stat, n) => MarkEffect::Stat(stat, n),
            RawMarkEffect::HurtAround(n) => MarkEffect::HurtAround(self.not_negative(needle, n)),
            RawMarkEffect::PushAround => MarkEffect::PushAround,
            RawMarkEffect::Spread(element) => {
                self.element(needle, element);
                MarkEffect::Spread(element)
            }
        }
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
