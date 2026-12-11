//! Where an `@opening` may go (ticket 0734): at a scene's top level, on a
//! place from `assets/maps/`, and with something said after it before the
//! next one and before the scene ends. (Its file, and that it is on that
//! map: [`super::check_places`].)
use crate::prelude::*;

use shuyi_assets::dialogue::StepAt;

use super::{ParsedScene, PlaceLine, Stage, Step, setting};
use crate::error::ContentError;

/// One error for each `@opening` of `parsed` that is in a block, plays on
/// no map, or has nothing said after it.
pub(super) fn problems(parsed: &ParsedScene) -> Vec<ContentError> {
    let mut walk = Walk {
        file: &parsed.file,
        place: None,
        waiting: None,
        errors: Vec::new(),
    };
    parsed.walk(|at| walk.step(at));
    if let Some(line) = walk.waiting {
        walk.err(
            line,
            "nothing is said after this @opening; it plays before the next speech or \
             narration line"
                .to_owned(),
        );
    }
    walk.errors
}

/// What a walk through a scene's steps ([`ParsedScene::walk`]) knows at
/// the step reached.
struct Walk<'a> {
    file: &'a str,
    /// The place in force at the top-level step reached.
    place: Option<&'a PlaceLine>,
    /// The line of the last `@opening`, until a speech or narration line
    /// follows it.
    waiting: Option<u32>,
    errors: Vec<ContentError>,
}

impl<'a> Walk<'a> {
    fn err(&mut self, line: u32, message: String) {
        self.errors
            .push(ContentError::new(self.file, message).at(line, None));
    }

    /// Takes in one step of the walk. A block's steps come after it, so
    /// the place it leaves in force is taken at once: none of them reads
    /// it (an `@opening` in a block is refused first).
    fn step(&mut self, at: StepAt<'a, Stage>) {
        if let Step::Directive(Stage::Opening(_)) = at.step {
            self.opening(at.line, at.depth);
            return;
        }
        if at.step.text().is_some() {
            self.waiting = None;
        }
        if at.depth == 0 {
            self.place = setting::last_setting(at.step).or(self.place);
        }
    }

    /// Checks the `@opening` on `line`, `depth` blocks deep.
    fn opening(&mut self, line: u32, depth: usize) {
        if depth > 0 {
            self.err(
                line,
                "an @opening goes at a scene's top level, not in a reply's reaction or an @if \
                 block"
                    .to_owned(),
            );
            return;
        }
        if !matches!(self.place, Some(PlaceLine::Map { .. })) {
            self.err(
                line,
                "an @opening plays on a place from assets/maps/: put a \"@place <map> <x>,<y>\" \
                 line before it (not \"@place battle\" or \"@place none\")"
                    .to_owned(),
            );
        }
        if let Some(before) = self.waiting.replace(line) {
            self.err(
                line,
                format!(
                    "nothing is said between the @opening on line {before} and this one; an \
                     opening plays before the next speech or narration line"
                ),
            );
        }
    }
}
