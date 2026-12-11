//! Character portraits (ADR-0043): one sidecar file per character,
//! `assets/portraits/<id>.ron`, the engine's picture set
//! ([`shuyi_assets::picture_set`]) of its expressions by name. `content`
//! reads only each image's size, from the image table; `app` decodes and
//! draws it. The format is documented in `assets/portraits/README.md`.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use shuyi_assets::picture_set::{
    NameProblem, NamedPicture, PictureRules, PictureSet, PictureSetDef, name_problem,
};

use crate::bundle;
use crate::error::ContentError;
use crate::image::ImageTable;

/// Directory of portrait files inside the asset bundle. The image paths in
/// a sidecar are relative to it.
pub const PORTRAITS_DIR: &str = "portraits";
/// The space a portrait is drawn in, in console pixels, width × height:
/// 32×16 cells (ADR-0018). An image must fit it at a scale of at least 1.
pub const FRAME_PX: (u32, u32) = (256, 256);
/// The expressions every portrait has (ADR-0018), and the ones a script
/// may use for a character without a portrait.
pub const EXPRESSIONS: [&str; 5] = ["neutral", "happy", "angry", "sad", "surprised"];
/// What every sidecar must be: [`EXPRESSIONS`], each image within
/// [`FRAME_PX`].
pub const RULES: PictureRules<'static> = PictureRules::new(&EXPRESSIONS, FRAME_PX);

/// A validated portrait: the expressions of [`EXPRESSIONS`] first, in
/// that order, then any others by name.
pub type Portrait = PictureSet;
/// One expression of a portrait: a name and its image.
pub type Expression = NamedPicture;
/// Portraits by character id.
pub type PortraitTable = BTreeMap<String, Portrait>;

/// Loads every sidecar in the bundle's portraits directory, keyed by file
/// stem, checking each image it names against `images`. Reports every error
/// of every file.
pub fn load_all(images: &ImageTable) -> Result<PortraitTable, Vec<ContentError>> {
    bundle::load_each(PORTRAITS_DIR, "ron", |f| {
        PictureSetDef::from_source(f.path, f.stem, f.text, &RULES)?.resolve(
            f.path,
            PORTRAITS_DIR,
            images,
            Some(bundle::install()),
            &RULES,
        )
    })
}

/// What is wrong with a character whose portraits are `portraits` (the
/// lead has two) wearing `expression`, if anything: it must be one of
/// each portrait's, or with no portrait one of [`EXPRESSIONS`].
pub fn expression_problem(portraits: &[&Portrait], expression: &str) -> Option<String> {
    let (start, names): (String, Vec<&str>) =
        match name_problem(portraits, expression, &EXPRESSIONS)? {
            NameProblem::NotInSet(p) => (
                format!("\"{}\"'s portrait has no expression \"{expression}\"", p.id),
                p.pictures.iter().map(|e| e.name.as_str()).collect(),
            ),
            NameProblem::NotAllowed(names) => (
                format!("unknown expression \"{expression}\""),
                names.to_vec(),
            ),
            other => return Some(other.to_string()),
        };
    Some(format!("{start}; use one of {}", names.join(", ")))
}

#[cfg(test)]
mod tests;
