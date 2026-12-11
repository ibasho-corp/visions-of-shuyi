//! What the voice says in place of the player's name (ticket 0754,
//! ADR-0107 rule 4): a line writes `{lead|the exile}`, the text box shows
//! the name the player typed and the voice says "the exile". The stand-in
//! is taken out of the line as the script is read ([`take`]), so the line's
//! text, its id and its translations (ADR-0045) are those of `{lead}`; the
//! lines as written are kept apart ([`StandIns`]) for the voice
//! ([`written`], `voice::spoken_text`).
use crate::prelude::*;

use alloc::collections::BTreeMap;

use trpg_core::lead::{self, Part};

use super::{DialogueTable, LineId, ParsedScene, Scene, Step};
use crate::error::ContentError;

/// The lines written with a stand-in, by id: each line's text as written,
/// `{lead|<words>}` and all.
pub type StandIns = BTreeMap<LineId, String>;

/// The words the voice says for token `token` (the text between the
/// braces) if it is the name with a stand-in, `lead|<words>`.
pub fn stand_in(token: &str) -> Option<&str> {
    let (name, words) = token.split_once('|')?;
    (name == lead::NAME_TOKEN && !words.trim().is_empty() && !words.contains('{')).then_some(words)
}

/// `text` with each `{lead|<words>}` written `{lead}`, or `None` if it has
/// no stand-in.
fn strip(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut found = false;
    for part in lead::split_tokens(text) {
        match part {
            Part::Token(t) if stand_in(t).is_some() => {
                found = true;
                out.push('{');
                out.push_str(lead::NAME_TOKEN);
                out.push('}');
            }
            Part::Token(t) => {
                out.push('{');
                out.push_str(t);
                out.push('}');
            }
            Part::Text(t) | Part::Unclosed(t) => out.push_str(t),
        }
    }
    found.then_some(out)
}

/// `scene` as the text box shows it: each `{lead|<words>}` written
/// `{lead}`, every line keeping the id it was read with (the writer's
/// preview, ticket 0764, follows the line on screen by that id).
pub fn as_shown(scene: &Scene) -> Scene {
    let mut shown = scene.clone();
    texts_mut(&mut shown, |text| {
        if let Some(stripped) = strip(text) {
            *text = stripped;
        }
    });
    shown
}

/// Whether `text` says the name with no stand-in: a bare `{lead}`.
fn says_bare_name(text: &str) -> bool {
    lead::split_tokens(text).any(|part| matches!(part, Part::Token(lead::NAME_TOKEN)))
}

// engine-friction: 1476
/// Calls `f` on the text of every line of `scene` (speech, narration,
/// replies and their reactions), in the order of [`Scene::lines`]: the
/// engine's [`Scene::texts_mut`] without the captions, which have no line
/// id and no voice. A caption is told from a line by where its text is
/// kept, as two texts may be the same.
fn texts_mut(scene: &mut Scene, mut f: impl FnMut(&mut String)) {
    let lines: Vec<*const u8> = scene.lines().iter().map(|l| l.text.as_ptr()).collect();
    let mut lines = lines.into_iter().peekable();
    scene.texts_mut(|text| {
        if lines.next_if_eq(&text.as_ptr()).is_some() {
            f(text);
        }
    });
}

/// Takes the stand-ins out of the lines of `parsed` (each `{lead|<words>}`
/// becomes `{lead}`) and gives the lines their ids again from what is
/// left. Returns the lines that had one, as written.
pub(super) fn take(parsed: &mut ParsedScene) -> StandIns {
    let mut written = Vec::new();
    texts_mut(&mut parsed.scene, |text| {
        written.push(strip(text).map(|shown| core::mem::replace(text, shown)));
    });
    if written.iter().all(Option::is_none) {
        return StandIns::new();
    }
    parsed.scene.assign_line_ids();
    let lines = parsed.scene.lines();
    lines
        .iter()
        .zip(written)
        .filter_map(|(line, written)| Some((line.id.clone(), written?)))
        .collect()
}

/// `dialogue` with the lines of `stand_ins` as written: the words a voice
/// says, which `voice::spoken_text` reads the stand-ins from. Line ids are
/// unchanged.
pub fn written(dialogue: &DialogueTable, stand_ins: &StandIns) -> DialogueTable {
    let mut out = dialogue.clone();
    if stand_ins.is_empty() {
        return out;
    }
    for scene in out.scenes.values_mut() {
        let ids: Vec<LineId> = scene.lines().iter().map(|l| l.id.clone()).collect();
        let mut ids = ids.iter();
        texts_mut(scene, |text| {
            if let Some(as_written) = ids.next().and_then(|id| stand_ins.get(id)) {
                text.clone_from(as_written);
            }
        });
    }
    out
}

/// One error for each speech or narration line of `parsed` that says the
/// player's name with no stand-in: its voice could say nothing there.
/// Replies are silent, so they need none.
pub fn missing(parsed: &ParsedScene, stand_ins: &StandIns) -> Vec<ContentError> {
    let mut errors = Vec::new();
    parsed.walk(|at| {
        let (Step::Say { text, line: id, .. } | Step::Narrate { text, line: id, .. }) = at.step
        else {
            return;
        };
        let as_written = stand_ins.get(id).unwrap_or(text);
        if says_bare_name(as_written) {
            errors.push(
                ContentError::new(
                    &parsed.file,
                    "the voice can't say the name the player typed: write the words it says \
                     instead after a bar, {lead|the exile} (docs/voice.md)",
                )
                .at(at.line, None),
            );
        }
    });
    errors
}

#[cfg(test)]
mod tests;
