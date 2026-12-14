//! A battle file whose enemy list the autobalance changes (ticket 0509),
//! written back over the file's own text. Only the enemy list changes:
//! the rest of the file, comments too, stays as written. An enemy that
//! changes keeps its own text, only the changed fields rewritten; one
//! added is a copy of its original's text, put in at its place in the
//! list; one removed goes with its line, and the comment lines above it
//! stay (as `ron_text`'s `remove` leaves them: no author's words are
//! dropped by a tool). The whole change is one `ron_text::apply` (ticket
//! 1496): every edit lands or none does, and its undo is kept.
use crate::prelude::*;

use alloc::sync::Arc;
use core::fmt::Write as _;
use core::ops::Range;

use shuyi_assets::ron_text::{self, Applied, Edit, EditError, Pointer};
use trpg_core::{BattleDef, ItemId, Level, LoadoutDef};

use super::{BattleRefs, RawEnemy, from_source};
use crate::error::ContentError;
use crate::ron_loader::parse_ron;

/// One enemy entry, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its generic template, if it is one.
    pub template: Option<String>,
    /// Its `level`, if the file gives one.
    pub level: Option<Level>,
    /// Its tile.
    pub pos: (i32, i32),
    /// Its `loadout`, if the file gives one.
    pub loadout: Option<LoadoutDef>,
    /// A generic enemy the story doesn't name: a template with no `id`,
    /// no `name`, not a boss and not a green unit.
    pub unnamed: bool,
}

/// One enemy of the changed list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foe {
    /// The entry it is, or is a copy of: its index in the file's list.
    pub entry: usize,
    /// Added: a copy of the entry.
    pub copy: bool,
    /// Its generic template.
    pub template: Option<String>,
    /// Its level, `None` for its template's.
    pub level: Option<Level>,
    /// Its tile.
    pub pos: (i32, i32),
    /// Its loadout, `None` for its template's.
    pub loadout: Option<LoadoutDef>,
}

/// A battle file, its enemy list changed by [`foes`](Self::foes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleText {
    file: Arc<File>,
    /// The enemy list, in order: as authored, [`BattleText::parse`] gives
    /// one per entry.
    pub foes: Vec<Foe>,
}

/// What [`BattleText`] keeps of the file as authored.
#[derive(Debug, PartialEq, Eq)]
struct File {
    /// Its human-facing name.
    path: String,
    /// The battle's id (the file stem).
    stem: String,
    source: String,
    /// Each enemy entry's text, `(` to `)`.
    spans: Vec<Range<usize>>,
    entries: Vec<Entry>,
}

impl BattleText {
    /// Battle file `source` (named `path`, for battle `stem`), with its
    /// enemy list as authored.
    pub fn parse(path: &str, stem: &str, source: &str) -> Result<Self, ContentError> {
        let root = ron_text::parse(source).map_err(|e| {
            let (line, column) = e.line_column();
            let at = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            ContentError::new(path, e.message()).at(at(line), Some(at(column)))
        })?;
        let spans: Vec<Range<usize>> = root.at(&["enemies"]).map_or_else(Vec::new, |list| {
            list.items().iter().map(ron_text::Item::span).collect()
        });
        let entries = spans
            .iter()
            .map(|span| parse_ron::<RawEnemy>(path, &source[span.clone()]).map(|e| entry(&e)))
            .collect::<Result<Vec<_>, _>>()?;
        let foes = entries
            .iter()
            .enumerate()
            .map(|(i, e)| Foe {
                entry: i,
                copy: false,
                template: e.template.clone(),
                level: e.level,
                pos: e.pos,
                loadout: e.loadout.clone(),
            })
            .collect();
        let file = File {
            path: path.to_owned(),
            stem: stem.to_owned(),
            source: source.to_owned(),
            spans,
            entries,
        };
        Ok(Self {
            file: Arc::new(file),
            foes,
        })
    }

    /// The file's enemy entries as authored.
    pub fn entries(&self) -> &[Entry] {
        &self.file.entries
    }

    /// The battle as the content check loads it.
    pub fn load(&self, refs: &BattleRefs<'_>) -> Result<BattleDef, Vec<ContentError>> {
        let text = self.text().map_err(|e| vec![e])?;
        from_source(&self.file.path, &self.file.stem, &text, refs)
    }

    /// The file's text with the changed enemy list.
    ///
    /// # Errors
    ///
    /// The edit the file refused, naming it ([`written`](Self::written)).
    pub fn text(&self) -> Result<String, ContentError> {
        self.written().map(|applied| applied.text)
    }

    /// The file's text with the changed enemy list, and the edits that undo
    /// it: one [`ron_text::apply`] of the edits from the file to the foes, every edit
    /// kept or none.
    ///
    /// # Errors
    ///
    /// The edit the file refused, naming it.
    pub fn written(&self) -> Result<Applied, ContentError> {
        let File { path, source, .. } = &*self.file;
        let refused =
            |e: EditError| ContentError::new(path, format!("the enemy list can't be written: {e}"));
        ron_text::apply(source, &self.edits().map_err(refused)?).map_err(refused)
    }

    /// The edits from the file as authored to [`foes`](Self::foes): each
    /// entry no foe keeps removed, then the list put in order (an entry
    /// moved, a copy added with its original's text), then each foe's
    /// changed fields set.
    fn edits(&self) -> Result<Vec<Edit>, EditError> {
        let File {
            source,
            spans,
            entries,
            ..
        } = &*self.file;
        let kept: Vec<bool> = (0..entries.len())
            .map(|i| self.foes.iter().any(|f| f.entry == i && !f.copy))
            .collect();
        let mut edits = Vec::new();
        for i in (0..entries.len()).rev().filter(|&i| !kept[i]) {
            edits.push(Edit::remove(Pointer::parse(&format!("/enemies/{i}"))?));
        }
        // The entry each item of the list is, as the edits so far leave it.
        let mut list: Vec<usize> = (0..entries.len()).filter(|&i| kept[i]).collect();
        for (k, foe) in self.foes.iter().enumerate() {
            let here = list
                .iter()
                .skip(k)
                .position(|&e| e == foe.entry && !foe.copy);
            match here.map(|j| j + k) {
                Some(j) if j == k => {}
                Some(j) => {
                    edits.push(Edit::move_to(
                        Pointer::parse(&format!("/enemies/{j}"))?,
                        Pointer::parse(&format!("/enemies/{k}"))?,
                    ));
                    let e = list.remove(j);
                    list.insert(k, e);
                }
                None => {
                    let original = &source[spans[foe.entry].clone()];
                    edits.push(Edit::add(
                        Pointer::parse(&format!("/enemies/{k}"))?,
                        original,
                    ));
                    list.insert(k, foe.entry);
                }
            }
            self.field_edits(k, foe, &mut edits)?;
        }
        Ok(edits)
    }

    /// The edits that set the fields `foe`, item `k` of the list, changed
    /// from its entry's.
    fn field_edits(&self, k: usize, foe: &Foe, edits: &mut Vec<Edit>) -> Result<(), EditError> {
        let authored = &self.file.entries[foe.entry];
        let mut set = |field: &str, given: bool, value: String| -> Result<(), EditError> {
            let path = Pointer::parse(&format!("/enemies/{k}/{field}"))?;
            edits.push(if given {
                Edit::replace(path, value)
            } else {
                Edit::add(path, value)
            });
            Ok(())
        };
        if foe.template != authored.template
            && let Some(t) = &foe.template
        {
            set("template", authored.template.is_some(), format!("\"{t}\""))?;
        }
        if foe.level != authored.level
            && let Some(level) = foe.level
        {
            set("level", authored.level.is_some(), format!("Some({level})"))?;
        }
        if foe.pos != authored.pos {
            set("pos", true, format!("({}, {})", foe.pos.0, foe.pos.1))?;
        }
        if foe.loadout != authored.loadout
            && let Some(loadout) = &foe.loadout
        {
            let value = format!("Some({})", loadout_text(loadout));
            set("loadout", authored.loadout.is_some(), value)?;
        }
        Ok(())
    }
}

fn entry(e: &RawEnemy) -> Entry {
    Entry {
        template: e.template.clone(),
        level: e.level,
        pos: e.pos,
        loadout: e.loadout.clone(),
        unnamed: e.template.is_some()
            && e.id.is_none()
            && e.name.is_none()
            && !e.boss
            && e.faction == trpg_core::Faction::Enemy,
    }
}

/// `(weapons: ["a"], armour: Some("b"))`, as a battle file writes a loadout.
fn loadout_text(loadout: &LoadoutDef) -> String {
    let quoted = |id: &ItemId| format!("\"{}\"", id.0);
    let weapons: Vec<String> = loadout.weapons.iter().map(quoted).collect();
    let mut text = format!("(weapons: [{}]", weapons.join(", "));
    for (key, item) in [
        ("armour", &loadout.armour),
        ("accessory", &loadout.accessory),
    ] {
        if let Some(item) = item {
            let _ = write!(text, ", {key}: Some({})", quoted(item));
        }
    }
    text + ")"
}

#[cfg(test)]
mod tests;
