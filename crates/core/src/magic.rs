//! Elements and affinities (`docs/design/magic.md`). Spells themselves are
//! in [`crate::spell`].

use serde::{Deserialize, Serialize};

/// The element of a spell or a weapon. How each one reacts with a tile is
/// data ([`crate::element`], `magic.md` *Element states on tiles*).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Element {
    /// Fire: burns forests, melts ice, makes steam of water.
    Fire,
    /// Ice: freezes water.
    Ice,
    /// Water: wets the ground, puts fires out.
    Water,
    /// Lightning: charges wet ground.
    Lightning,
    /// Wind: pushes, fans fires, spreads what lies on the ground.
    Wind,
    /// Oil: makes the ground oily.
    Oil,
    /// No element.
    None,
}

impl Element {
    /// The six elements, without [`Element::None`]: what a named character
    /// may carry (`magic.md`, *Who carries which element*).
    pub const SIX: [Element; 6] = [
        Element::Fire,
        Element::Ice,
        Element::Water,
        Element::Lightning,
        Element::Wind,
        Element::Oil,
    ];
}

/// How a unit takes damage from one element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Affinity {
    /// Spell might ×3 (counts as effectiveness).
    Weak,
    /// Damage halved.
    Resist,
    /// A hit heals instead of hurting.
    Absorb,
}
