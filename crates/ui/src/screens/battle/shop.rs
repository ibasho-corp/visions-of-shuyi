//! The shop screen (ticket 0409, `docs/design/weapons-and-items.md`,
//! *Money and shops*): a player unit on an on-map Armoury, Vendor or
//! Blacksmith picks `Shop` in its action menu and this screen opens over
//! the battle. An Armoury or a Vendor has a Buy and a Sell tab, a
//! Blacksmith a Repair tab; so does a town's Alchemist or Tailor (0320).
//! Each line shows its gold (on the Sell tab, what this shop pays); a line
//! the party can't afford (or the core would refuse) is dimmed. An item a
//! specialty store won't take says why in place of what it is. The header shows the
//! shop and the party's gold as it would be after what was chosen so far.
//!
//! Nothing changes until the screen closes: every choice is collected
//! into one [`UnitAction::Shop`], which the battle sends then
//! ([`ShopVisit`]). Leaving with nothing chosen sends nothing, so the unit
//! hasn't acted and its action menu is back. What the screen shows after a
//! choice is the battle with those transactions applied to a copy
//! (`preview`); legality is the core's ([`BattleState::check`]).
//!
//! The lists, the questions before a sale and the view are the shared
//! shop flow's ([`crate::screens::shop`], 1216); this screen's trader
//! keeps the transactions and the preview.
//!
//! [`ShopScreen::view`] says what it shows; the battle skin paints it
//! (ADR-0054).

use crate::prelude::*;

use trpg_core::{
    BattleState, Command, Gold, ItemDef, ItemId, ItemTable, Pos, SellFrom, Shop, ShopKind, ShopTxn,
    UnitAction, UnitId, WEAPON_SLOTS, sell_price,
};

use super::glyph::shop as glyph;
use super::view::ShopScreenView;
use crate::audio::AudioQueue;
use crate::glyph_buffer::GlyphBuffer;
use crate::input::Action;
use crate::screen::{Ctx, FrameInput, Screen, Shuyi, Transition};
use crate::screens::shop::{
    SellConfirm, ShopHeader, ShopLines, ShopPicker, ShopRow, ShopStep, Tab, Trader, buy_rows,
    repair_row,
};

/// What the screen hands the battle when it closes: the unit's shop
/// visit, to send as one [`UnitAction::Shop`] unless `txns` is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopVisit {
    /// The unit.
    pub unit: UnitId,
    /// The shop's tile, where the unit stands.
    pub dest: Pos,
    /// What was chosen, in order.
    pub txns: Vec<ShopTxn>,
    /// The unit's change of mount after moving there (1455): the `Act`'s
    /// `mount`.
    pub mount: Option<bool>,
}

impl ShopVisit {
    /// The command it sends, if anything was chosen.
    pub fn command(&self) -> Option<Command> {
        (!self.txns.is_empty()).then(|| self.with(self.txns.clone()))
    }

    /// The command for `txns` at this shop.
    fn with(&self, txns: Vec<ShopTxn>) -> Command {
        Command::act(self.unit, self.dest, UnitAction::Shop { txns }).mount(self.mount)
    }
}

/// One line of a tab: the transaction choosing it adds, and for how much.
pub type Offer = ShopRow<ShopTxn>;

/// How many lines the shop's list shows.
const ROWS: usize = glyph::LIST_ROWS.cast_unsigned() as usize;

/// The battle's side of the shop: the transactions chosen and the battle
/// they leave, on a copy (`preview`); legality is the core's
/// ([`BattleState::check`]).
#[derive(Debug, Clone)]
struct BattleTrader {
    visit: ShopVisit,
    shop: Shop,
    /// The battle as it was when the screen opened.
    base: BattleState,
    /// The battle after `visit.txns`, on a copy.
    preview: BattleState,
}

impl BattleTrader {
    /// Whether the core takes `txn` after what was chosen.
    fn takes(&self, txn: &ShopTxn) -> bool {
        let mut txns = self.visit.txns.clone();
        txns.push(txn.clone());
        self.base.check(&self.visit.with(txns)).is_ok()
    }

    /// Adds `txn` to what was chosen, if the core takes it, and updates
    /// the preview. Returns whether it was taken.
    fn take(&mut self, txn: ShopTxn) -> bool {
        self.visit.txns.push(txn);
        let mut preview = self.base.clone();
        if preview
            .apply(&self.visit.with(self.visit.txns.clone()))
            .is_err()
        {
            self.visit.txns.pop();
            return false;
        }
        self.preview = preview;
        true
    }

    /// What the unit wears and carries, then the battle pack's items (a
    /// line per item, its copies counted). Seals are never listed: no
    /// shop buys them.
    fn sells(&self) -> Vec<Offer> {
        let items = self.preview.items();
        let Some(unit) = self.preview.unit(self.visit.unit) else {
            return vec![];
        };
        let loadout = &unit.loadout;
        let weapons = (0..WEAPON_SLOTS)
            .filter_map(|slot| Some((SellFrom::Weapon(slot), loadout.weapon(slot)?.def.clone())));
        let worn = [
            (SellFrom::Armour, loadout.armour.clone()),
            (SellFrom::Accessory, loadout.accessory.clone()),
        ];
        let worn = worn
            .into_iter()
            .filter_map(|(from, item)| Some((from, item?)));
        let kind = self.shop.kind;
        let line = |from, item: &ItemId, def| {
            Offer::new(ShopTxn::Sell { from }, item, sell_price(kind, def))
        };
        let mut out: Vec<Offer> = vec![];
        for (from, item) in weapons.chain(worn) {
            if let Some(def) = items.get(&item).filter(|d| !is_seal(d)) {
                out.push(line(from, &item, def));
            }
        }
        let first = out.len();
        for (index, item) in self.preview.pack().items.iter().enumerate() {
            let Some(def) = items.get(item).filter(|d| !is_seal(d)) else {
                continue;
            };
            if let Some(o) = out[first..].iter_mut().find(|o| &o.item == item) {
                o.count += 1;
            } else {
                out.push(line(SellFrom::Pack(index), item, def));
            }
        }
        out
    }

    /// The unit's weapons that lost durability.
    fn repairs(&self) -> Vec<Offer> {
        let items = self.preview.items();
        let Some(unit) = self.preview.unit(self.visit.unit) else {
            return vec![];
        };
        (0..WEAPON_SLOTS)
            .filter_map(|slot| {
                repair_row(items, unit.loadout.weapon(slot)?, ShopTxn::Repair { slot })
            })
            .collect()
    }

    /// The Sell transaction of the pack's next copy of `item`, looked up
    /// again after a copy was sold (the indices moved).
    fn next_in_pack(&self, item: &ItemId) -> Option<ShopTxn> {
        let from_pack = |o: &Offer| {
            matches!(
                o.trade,
                ShopTxn::Sell {
                    from: SellFrom::Pack(_)
                }
            )
        };
        let mut sells = self.sells().into_iter();
        sells
            .find(|o| &o.item == item && from_pack(o))
            .map(|o| o.trade)
    }
}

impl ShopLines for BattleTrader {
    type Trade = ShopTxn;

    fn kind(&self) -> ShopKind {
        self.shop.kind
    }

    fn items(&self) -> &ItemTable {
        self.preview.items()
    }

    fn gold(&self) -> Gold {
        self.preview.gold()
    }

    fn rows(&self, tab: Tab) -> Vec<Offer> {
        let items = self.preview.items();
        let mut offers = match tab {
            Tab::Buy => buy_rows(&self.shop.stock, items, |item| ShopTxn::Buy { item }),
            Tab::Sell => self.sells(),
            Tab::Repair => self.repairs(),
        };
        for offer in &mut offers {
            offer.enabled = self.takes(&offer.trade);
        }
        offers
    }
}

impl Trader for BattleTrader {
    /// Takes `count` of `row`'s transaction, one at a time: a pack item's
    /// next copy is looked up again after each. Whether any was taken.
    fn make(&mut self, row: &Offer, count: usize) -> bool {
        let from_pack = matches!(
            row.trade,
            ShopTxn::Sell {
                from: SellFrom::Pack(_)
            }
        );
        let mut sold = 0;
        let mut txn = row.trade.clone();
        while sold < count && self.take(txn) {
            sold += 1;
            match self.next_in_pack(&row.item).filter(|_| from_pack) {
                Some(next) => txn = next,
                None => break,
            }
        }
        sold > 0
    }
}

/// The open shop screen.
#[derive(Debug, Clone)]
pub struct ShopScreen {
    trader: BattleTrader,
    picker: ShopPicker,
}

impl ShopScreen {
    /// Name reported by [`Screen::name`].
    pub const NAME: &'static str = "shop";

    /// The shop on `dest` for `unit` of `state`, on its first tab; `None`
    /// if there is no shop there.
    pub fn new(state: &BattleState, unit: UnitId, dest: Pos) -> Option<Self> {
        Self::visited(state, unit, (dest, None))
    }

    /// [`Self::new`], the unit changing its mount there (`mount`, the
    /// visit's `Act`'s: 1455).
    pub fn visited(
        state: &BattleState,
        unit: UnitId,
        (dest, mount): (Pos, Option<bool>),
    ) -> Option<Self> {
        let shop = state.map().shop(dest)?.clone();
        let picker = ShopPicker::new(shop.kind, ROWS);
        let trader = BattleTrader {
            visit: ShopVisit {
                unit,
                dest,
                txns: vec![],
                mount,
            },
            shop,
            base: state.clone(),
            preview: state.clone(),
        };
        Some(Self { trader, picker })
    }

    /// The tab shown.
    pub fn tab(&self) -> Tab {
        self.picker.tab()
    }

    /// The highlighted line.
    pub fn focus(&self) -> usize {
        self.picker.focus()
    }

    /// What was chosen so far.
    pub fn visit(&self) -> &ShopVisit {
        &self.trader.visit
    }

    /// The sale being asked about, if any.
    pub fn selling(&self) -> Option<SellConfirm> {
        self.picker.selling()
    }

    /// The Sell line of the special weapon whose sale is asked about, if
    /// any.
    pub fn selling_special(&self) -> Option<usize> {
        self.picker.selling_special()
    }

    /// The party's gold after what was chosen.
    pub fn gold(&self) -> Gold {
        self.trader.preview.gold()
    }

    /// The lines of the tab shown, for the battle after what was chosen.
    pub fn offers(&self) -> Vec<Offer> {
        self.trader.rows(self.tab())
    }

    /// Handles one action, with its menu sound on `audio`
    /// ([`ShopPicker::step`]).
    pub fn step(&mut self, action: Action, audio: &mut AudioQueue) -> ShopStep {
        self.picker.step(&mut self.trader, action, audio)
    }

    /// The whole screen (ADR-0054), in the player's language and with
    /// their keys.
    pub fn view(&self, ctx: &Ctx) -> ShopScreenView {
        let unit = self.trader.preview.unit(self.trader.visit.unit);
        let header = ShopHeader {
            name: unit.map_or_default(|u| ctx.words().unit(u).to_owned()),
            empty: "battle.shop.empty",
            standalone: true,
        };
        self.picker.view(ctx, &self.trader, header)
    }
}

fn is_seal(def: &ItemDef) -> bool {
    matches!(def, ItemDef::Seal(_))
}

/// The shop's skins (ADR-0083): the PC's, and the Playdate's (1066).
const SKINS: crate::screens::Skins<ShopScreenView> = crate::screens::Skins {
    glyph: glyph::paint,
    playdate: crate::screens::battle::playdate::shop::paint,
};

impl Screen<Shuyi> for ShopScreen {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn actions(&self) -> Option<Vec<crate::input::Action>> {
        Some(crate::screens::actions::SHOP.to_vec())
    }

    /// Steps the screen for each action, with its menu sound; Cancel pops
    /// back to the battle with the [`ShopVisit`].
    fn update(&mut self, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        for &action in &input.actions {
            if self.step(action, &mut ctx.audio) == ShopStep::Leave {
                return Transition::pop_with(self.trader.visit.clone());
            }
        }
        Transition::None
    }

    /// Paints the whole screen: the battle under it isn't drawn.
    fn draw(&self, ctx: &Ctx, buf: &mut GlyphBuffer) {
        SKINS.paint(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
