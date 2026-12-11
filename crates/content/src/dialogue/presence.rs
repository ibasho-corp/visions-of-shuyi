//! Who may be gone when a scene plays (ADR-0055). An `@if` block's steps
//! play only for a character who is [`Present`](super::Present) (the
//! engine's); [`check_presence`] keeps a script from showing someone who
//! may be gone: a character the army can lose ([`Cast::may_be_absent`])
//! appears only inside an `@if` block for them, or in a scene that can't
//! play without them ([`Cast::certain`]).
//!
//! Who is there:
//!
//! - Between battles (a chapter's scenes): the characters of the
//!   campaign's roster. A unit that died in Classic has left it; one that
//!   retreated in Casual is still in it.
//! - During a battle (a trigger's scene): the characters of the units on
//!   the map at that moment, on any side.
use crate::prelude::*;

use alloc::collections::{BTreeMap, BTreeSet};

use trpg_core::{
    BattleDef, CampEvent, CharacterId, LEAD_ID, Phase, SideQuest, SupportTable, TriggerWhen, Who,
};

use shuyi_assets::dialogue::StepAt;

use super::{ParsedScene, Stage, Step};
use crate::chapter::{ChapterDef, NewGameDef};
use crate::error::ContentError;

/// What [`check_presence`] knows about who can be missing from a scene.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cast {
    /// The characters the army can lose, so that a scene may play without
    /// them: the starting roster but the lead, and everyone a battle or a
    /// scene (`@joins`, [`Cast::with_joins`]) can recruit.
    pub may_be_absent: BTreeSet<CharacterId>,
    /// By scene id, the characters who are there whenever the scene plays:
    ///
    /// - those its battle trigger is about (the unit that enters, fights,
    ///   is hurt, talks or falls: a falling unit hears its own last
    ///   words);
    /// - the pair of its support conversation;
    /// - the characters its camp event needs ([`Cast::with_camp`]);
    /// - before anyone can have fallen, the starting roster: in the first
    ///   chapter's intro scenes, and (those of them the battle places) in
    ///   the scenes its battle plays as turn 1's player phase starts;
    /// - a scene's recruit, in every scene of the chapter that recruits
    ///   them ([`Cast::with_joins`]): the army can't have lost them yet.
    ///
    /// A scene played from several places keeps only those every one of
    /// them has; any other scene a chapter plays keeps nobody.
    pub certain: BTreeMap<String, BTreeSet<CharacterId>>,
}

impl Cast {
    /// The cast of a game that starts as `new_game` says and has these
    /// `battles`, `chapters` and `supports`.
    pub fn new(
        new_game: &NewGameDef,
        battles: &BTreeMap<String, BattleDef>,
        chapters: &BTreeMap<String, ChapterDef>,
        supports: &SupportTable,
    ) -> Self {
        let mut cast = Cast::default();
        let roster: BTreeSet<CharacterId> = new_game.roster.iter().cloned().collect();
        let army = roster.iter().filter(|c| c.0 != LEAD_ID);
        cast.may_be_absent.extend(army.cloned());
        let first = chapters.get(&new_game.first_chapter);
        for (id, battle) in battles {
            // Who the first battle's opening scenes can count on.
            let placed = battle.player_slots.iter().map(|s| &s.character);
            let opening: BTreeSet<CharacterId> = placed
                .filter(|c| first.is_some_and(|f| f.battle == *id) && roster.contains(c))
                .cloned()
                .collect();
            for trigger in &battle.triggers {
                let mut there = characters(&trigger.when);
                match &trigger.when {
                    TriggerWhen::UnitFell {
                        unit,
                        recruit: true,
                        ..
                    } => {
                        cast.may_be_absent.insert(unit.clone());
                    }
                    TriggerWhen::TurnStart {
                        turn: 1,
                        phase: Phase::Player,
                    } => there.extend(opening.iter().cloned()),
                    _ => {}
                }
                cast.played(&trigger.scene, there);
            }
        }
        for (id, chapter) in chapters {
            for scene in chapter.opening_scenes.iter().chain(&chapter.intro_scenes) {
                let is_first = *id == new_game.first_chapter;
                let there = if is_first {
                    roster.clone()
                } else {
                    BTreeSet::new()
                };
                cast.played(scene, there);
            }
            for scene in &chapter.victory_scenes {
                cast.played(scene, BTreeSet::new());
            }
        }
        for def in supports.pairs() {
            let c = &def.conversations;
            for scene in [&c.c, &c.b, &c.a] {
                cast.played(scene, def.pair.members().into_iter().cloned().collect());
            }
        }
        cast
    }

    /// The same, with the camp events in `camp`: each one's scene is
    /// played with the characters it needs (1003).
    #[must_use]
    pub fn with_camp(mut self, camp: &[CampEvent]) -> Self {
        for event in camp {
            self.played(&event.scene, event.units.iter().cloned().collect());
        }
        self
    }

    /// The same, with the scenes' recruits: `joins` has, by scene id, the
    /// characters each scene's `@joins` lines add to the army (0848). The
    /// army can lose them once they are in it, but not in the chapter that
    /// recruits them before its battle is fought: before the join they
    /// aren't in the army (a script that names them there before the join
    /// says lines that play anyway). One who joins after the battle is
    /// certain in all the chapter's scenes and its battle's; one who
    /// joins before it (0851) only in the scenes
    /// before it and, if the battle places them, as turn 1's player phase
    /// starts: they can fall in the battle.
    #[must_use]
    pub fn with_joins(
        mut self,
        joins: &BTreeMap<String, Vec<CharacterId>>,
        battles: &BTreeMap<String, BattleDef>,
        chapters: &BTreeMap<String, ChapterDef>,
    ) -> Self {
        for chapter in chapters.values() {
            let before = chapter.opening_scenes.iter().chain(&chapter.intro_scenes);
            let early = joiners(joins, before.clone());
            let late = joiners(joins, &chapter.victory_scenes);
            self.may_be_absent
                .extend(early.iter().chain(&late).cloned());
            let battle = battles.get(&chapter.battle);
            let triggers = battle.into_iter().flat_map(|b| &b.triggers);
            let placed = |c: &CharacterId| {
                battle.is_some_and(|b| b.player_slots.iter().any(|s| s.character == *c))
            };
            for scene in chapter.scenes().chain(triggers.clone().map(|t| &t.scene)) {
                self.also_certain(scene, &late);
            }
            for scene in before {
                self.also_certain(scene, &early);
            }
            let first_turn = triggers.filter(|t| {
                matches!(
                    t.when,
                    TriggerWhen::TurnStart {
                        turn: 1,
                        phase: Phase::Player
                    }
                )
            });
            let on_the_map: BTreeSet<CharacterId> = early.into_iter().filter(placed).collect();
            for trigger in first_turn {
                self.also_certain(&trigger.scene, &on_the_map);
            }
        }
        self
    }

    /// The same, with the world maps' battles (`places`, their scenes):
    /// a place's intro scenes play before its battle, which is won once,
    /// so they can count on the named characters it fields as
    /// enemies (1071). Its victory scenes count on nobody.
    #[must_use]
    pub fn with_places(
        mut self,
        places: &[SideQuest],
        battles: &BTreeMap<String, BattleDef>,
    ) -> Self {
        for place in places {
            let enemies = battles.get(&place.battle).into_iter().flat_map(|b| {
                b.enemies
                    .iter()
                    .chain(b.reinforcements.iter().map(|r| &r.unit))
                    .filter_map(|e| e.character.clone())
            });
            let enemies: BTreeSet<CharacterId> = enemies.collect();
            for scene in &place.intro_scenes {
                self.played(scene, enemies.clone());
            }
            for scene in &place.victory_scenes {
                self.played(scene, BTreeSet::new());
            }
        }
        self
    }

    /// Adds `who` to those certain in `scene`, if a chapter or a battle
    /// plays it.
    fn also_certain(&mut self, scene: &str, who: &BTreeSet<CharacterId>) {
        if let Some(certain) = self.certain.get_mut(scene) {
            certain.extend(who.iter().cloned());
        }
    }

    /// Records that `scene` is played somewhere `there` are certain to be.
    pub(super) fn played(&mut self, scene: &str, there: BTreeSet<CharacterId>) {
        match self.certain.get_mut(scene) {
            Some(certain) => certain.retain(|c| there.contains(c)),
            None => {
                self.certain.insert(scene.to_owned(), there);
            }
        }
    }
}

/// The characters the `@joins` lines of `scenes` add to the army.
fn joiners<'a>(
    joins: &BTreeMap<String, Vec<CharacterId>>,
    scenes: impl IntoIterator<Item = &'a String>,
) -> BTreeSet<CharacterId> {
    let joined = scenes.into_iter().filter_map(|scene| joins.get(scene));
    joined.flatten().cloned().collect()
}

/// The characters a trigger is about: on the map when its scene plays.
fn characters(when: &TriggerWhen) -> BTreeSet<CharacterId> {
    let about: Vec<&CharacterId> = match when {
        TriggerWhen::TurnStart { .. } => vec![],
        TriggerWhen::UnitEntersArea { who, .. } => match who {
            Who::Character(c) => vec![c],
            Who::Faction(_) => vec![],
        },
        TriggerWhen::CombatStart { unit, against } => {
            core::iter::once(unit).chain(against).collect()
        }
        TriggerWhen::UnitFell { unit, .. } | TriggerWhen::HalfHp { unit } => vec![unit],
        TriggerWhen::Talk { a, b } => vec![a, b],
    };
    about.into_iter().cloned().collect()
}

/// Checks that scene `parsed` never shows someone who may be gone. One
/// error for each line that:
///
/// - places, or gives a line to, a character who [`Cast::may_be_absent`]
///   outside an `@if` block for them, unless they are [`Cast::certain`]
///   for the scene;
/// - places, or gives a line to, a character in the `@else` of their own
///   `@if` block;
/// - opens an `@if` block for a character already known to be there or
///   gone at that line (the lead always is there), which could only ever
///   play one of its parts.
pub fn check_presence(parsed: &ParsedScene, cast: &Cast) -> Vec<ContentError> {
    let lead = CharacterId(LEAD_ID.to_owned());
    let certain = cast.certain.get(&parsed.scene.id);
    let mut walk = Walk {
        file: &parsed.file,
        cast,
        certain: core::iter::once(&lead)
            .chain(certain.into_iter().flatten())
            .collect(),
        blocks: Vec::new(),
        errors: Vec::new(),
    };
    parsed.walk(|at| walk.step(at));
    walk.errors
}

/// What a walk through a scene's steps ([`ParsedScene::walk`]) knows at
/// the step reached.
struct Walk<'a> {
    file: &'a str,
    cast: &'a Cast,
    /// Who is there at every step: the lead, and those the scene can't
    /// play without.
    certain: Vec<&'a CharacterId>,
    /// The `@if <character>` blocks the step reached is in, outermost
    /// first.
    blocks: Vec<IfBlock<'a>>,
    errors: Vec<ContentError>,
}

// engine-friction: 1475
/// An `@if <character>` block a walk is in.
struct IfBlock<'a> {
    /// How many blocks deep its `@if` is.
    depth: usize,
    character: &'a CharacterId,
    /// The line of the first step of its `@else`: from there on, its steps
    /// play without them.
    otherwise_from: u32,
    /// Whether the walk has reached its `@else`'s steps.
    in_else: bool,
}

impl<'a> Walk<'a> {
    fn err(&mut self, line: u32, message: String) {
        self.errors
            .push(ContentError::new(self.file, message).at(line, None));
    }

    /// Takes in one step of the walk.
    fn step(&mut self, at: StepAt<'a, Stage>) {
        self.blocks.retain(|block| block.depth < at.depth);
        if let Some(block) = self.blocks.last_mut()
            && block.depth + 1 == at.depth
            && at.line >= block.otherwise_from
        {
            block.in_else = true;
        }
        match at.step {
            Step::Place { character, .. } => self.appears(character, at.line),
            Step::Say { speaker, .. } => self.appears(speaker, at.line),
            Step::If { character, .. } => {
                self.settled(character, at.line);
                let otherwise = at.parts.get(1).and_then(|part| part.lines.steps.first());
                self.blocks.push(IfBlock {
                    depth: at.depth,
                    character,
                    otherwise_from: otherwise.copied().unwrap_or(u32::MAX),
                    in_else: false,
                });
            }
            // An `@if <test>` (refused, ADR-0055) credits no one; captions,
            // clears, narration, music, directives, `@set` and the steps
            // the format grows later bring no one in.
            _ => {}
        }
    }

    /// Whether `character` is known to be there at the step reached.
    fn here(&self, character: &CharacterId) -> bool {
        self.certain.contains(&character)
            || self
                .blocks
                .iter()
                .any(|block| !block.in_else && block.character == character)
    }

    /// Whether `character` is known to be gone at the step reached.
    fn gone(&self, character: &CharacterId) -> bool {
        self.blocks
            .iter()
            .any(|block| block.in_else && block.character == character)
    }

    /// Reports an `@if` block for `character` on `line` where it is
    /// already known whether they are there.
    fn settled(&mut self, character: &CharacterId, line: u32) {
        let id = &character.0;
        if self.gone(character) {
            self.err(
                line,
                format!(
                    "\"{id}\" is known to be gone here (this is inside the @else of an \
                     \"@if {id}\"); this block's first part would never play"
                ),
            );
        } else if self.here(character) {
            let why = if id == LEAD_ID {
                "the lead is in every scene's army"
            } else {
                "this is inside an \"@if\" for them, or the scene can't play without them"
            };
            self.err(
                line,
                format!(
                    "\"{id}\" is always here at this line ({why}); this block's @else would \
                     never play"
                ),
            );
        }
    }

    /// Reports `character` placed or speaking on `line` where they may be,
    /// or are, gone.
    fn appears(&mut self, character: &CharacterId, line: u32) {
        let id = &character.0;
        if self.gone(character) {
            self.err(
                line,
                format!("\"{id}\" is gone here: this is the @else of \"@if {id}\""),
            );
        } else if self.cast.may_be_absent.contains(character) && !self.here(character) {
            self.err(
                line,
                format!(
                    "\"{id}\" may have fallen or left the army by now; put their lines inside \
                     \"@if {id}\" ... \"@endif\" (assets/dialogue/README.md, \"Who is still \
                     there\")"
                ),
            );
        }
    }
}
