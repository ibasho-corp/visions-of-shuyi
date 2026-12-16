//! The session's scene (`cargo shuyi scene`, the MCP server's `scene`):
//! the top screen of the stack that has one, read, never changed (tickets
//! 1181, 1202). Its shapes are in `docs/engine/README.md`, *The
//! session's scenes*.
//!
//! - **A battle** (`grid map`): its map scene as text, its state as data
//!   (1181), and the battles of the game's story by id, its test battles
//!   left out (`story_battles`, 1530: the ship bar's `levels`).
//! - **The world map** (`world map`): the army, the cursor, the shown
//!   places and the open roads by id, the saved random groups, and the
//!   list open over it: its menu, its Find list, or a town's list of its
//!   shops before one is chosen.
//! - **A town's shop** (`town shop`) and **Camp** (`camp`): what their
//!   own copy of the campaign and their view hold. They are found before
//!   the map below them, whose campaign is stale while they are open.
//!
//! Each screen's own data is read (its `campaign()` and `view()`), and a
//! place, a shop, a unit or an event goes by its id, its shown name beside
//! it; nothing is read from cells or colours.

use serde_json::{Value, json};
use shuyi_cli::prelude::Scene;
use trpg_content::{Content, bundle};
use trpg_core::{BattleState, NodeKind};
use trpg_ui::ShuyiCtx;
use trpg_ui::harness::{self, Core};
use trpg_ui::screens::camp::{Row, Section};
use trpg_ui::screens::shop::Tab;
use trpg_ui::screens::world_map::Opened;
use trpg_ui::screens::{BattleScreen, CampScreen, TownScreen, WorldMapScreen};
use trpg_ui::widgets::MenuView;

/// The screens with a scene, the top one of them on the stack shown.
const SHOWN: [&str; 4] = [
    TownScreen::NAME,
    CampScreen::NAME,
    WorldMapScreen::NAME,
    BattleScreen::NAME,
];

/// The scene of the top screen of `h`'s stack that has one ([`SHOWN`]),
/// on the top screen; or why there is none.
pub(super) fn scene(h: &Core) -> Result<Scene, String> {
    let screens = h.screens();
    let shown = screens.iter().rev().find(|s| SHOWN.contains(s));
    let none = || {
        format!(
            "no battle, world map, town shop or camp on screen (the top screen is `{}`)",
            h.top_screen()
        )
    };
    let (kind, text, data) = match shown.copied() {
        Some(TownScreen::NAME) => town(h).ok_or_else(none)?,
        Some(CampScreen::NAME) => camp(h).ok_or_else(none)?,
        Some(WorldMapScreen::NAME) => world_map(h).ok_or_else(none)?,
        Some(_) => {
            let battle = h.screen::<BattleScreen>().ok_or_else(none)?;
            let mut scene = Scene::new(h.top_screen(), "grid map", harness::map_text(h));
            scene.data = battle_data(battle.state());
            scene.data["story_battles"] = json!(story_battles(&h.game().ctx().game.content));
            return Ok(scene);
        }
        None => return Err(none()),
    };
    let mut scene = Scene::new(h.top_screen(), kind, text);
    scene.data = data;
    scene.data["stack"] = json!(screens);
    Ok(scene)
}

/// `state` as JSON: all of it but its map, which is the scene's text (JSON
/// can't key the map's features by tile).
fn battle_data(state: &BattleState) -> Value {
    json!({
        "turn": state.turn(),
        "phase": state.phase(),
        "units": state.units(),
        "fallen": state.fallen(),
        "down": state.down(),
        "escaped": state.escaped(),
        "outcome": state.outcome(),
    })
}

/// The battles of the game's story, by id, in its chapters' order: each
/// chapter's battle in `content`, the test chapters a debug build embeds
/// (`assets-test/`, ADR-0057) left out (ticket 1530, the ship bar's
/// `levels`).
pub(super) fn story_battles(content: &Content) -> Vec<&str> {
    let shipped = bundle::story_only(|| bundle::files_in("chapters"));
    let mut chapters: Vec<_> = content
        .chapters
        .values()
        .filter(|c| shipped.contains(&format!("chapters/{}.ron", c.id).as_str()))
        .collect();
    chapters.sort_by_key(|c| (c.number, c.id.as_str()));
    chapters.iter().map(|c| c.battle.as_str()).collect()
}

/// The world map: its places by id, the army's and the cursor's, and the
/// list open over it.
fn world_map(h: &Core) -> Option<(&'static str, String, Value)> {
    let screen = h.screen::<WorldMapScreen>()?;
    let ctx = h.game().ctx();
    let campaign = screen.campaign();
    let world = campaign.world.as_ref()?;
    let def = ctx.game.content.worldmaps.get(&world.map)?;
    let map = &def.map;
    let places: Vec<Value> = map
        .shown_nodes(campaign)
        .map(|node| {
            let kind = match &node.kind {
                NodeKind::StoryBattle(_) => "story_battle",
                NodeKind::SideQuest(_) => "side_quest",
                NodeKind::FixedSkirmish { .. } => "fixed_skirmish",
                NodeKind::Town { capital: true, .. } => "capital",
                NodeKind::Town { .. } => "town",
                NodeKind::Delve { .. } => "delve",
                NodeKind::Empty => "empty",
            };
            json!({
                "id": node.id,
                "name": ctx.words().place_name(def, &node.id),
                "kind": kind,
                "open": map.is_open(&node.id, campaign),
                "cleared": map.is_cleared(&node.id, campaign),
            })
        })
        .collect();
    let list = screen.view(ctx).list;
    let (title, menu) = list.map_or((None, None), |l| (Some(l.title), Some(l.menu)));
    let open = match screen.opened() {
        Opened::Nothing => Value::Null,
        Opened::Menu => json!({ "list": "menu" }),
        Opened::Find => json!({ "list": "find" }),
        Opened::Town(town) => {
            let shops = map.town_shops(town, campaign);
            let kinds: Vec<_> = shops.iter().map(|s| s.kind).collect();
            json!({ "list": "town", "town": town, "shops": kinds })
        }
    };
    let open = match (open, menu) {
        (Value::Object(mut o), Some(menu)) => {
            o.insert("title".into(), json!(title));
            o.extend(
                menu_data(ctx, &menu)
                    .as_object()
                    .cloned()
                    .unwrap_or_default(),
            );
            Value::Object(o)
        }
        (open, _) => open,
    };
    let text = format!(
        "map {}\narmy {}\ncursor {}\nopen {}",
        world.map,
        screen.army_at(),
        screen.cursor(),
        open["list"].as_str().unwrap_or("nothing"),
    );
    let data = json!({
        "map": world.map,
        "at": world.at,
        "army": screen.army_at(),
        "cursor": screen.cursor(),
        "walking": screen.walking(),
        "chapter": campaign.chapter,
        "gold": campaign.gold,
        "places": places,
        "roads": map.open_roads(campaign).collect::<Vec<_>>(),
        "random_groups": world.skirmishes,
        "open": open,
    });
    Some(("world map", text, data))
}

/// A menu's rows, by their shown text, and the focused one's index.
fn menu_data(ctx: &trpg_ui::Ctx, menu: &MenuView) -> Value {
    let rows: Vec<String> = menu.items.iter().map(|i| ctx.label(&i.label)).collect();
    let focus = menu.items.iter().position(|i| i.focused);
    json!({ "rows": rows, "focus": focus })
}

/// A town's shop: the town and the shop by id, the tab, its deals, the
/// highlighted one, the party's gold and stock, and a sale being asked
/// about.
fn town(h: &Core) -> Option<(&'static str, String, Value)> {
    let screen = h.screen::<TownScreen>()?;
    let ctx = h.game().ctx();
    let campaign = screen.campaign();
    // A town opens where the army is: on arriving, or Confirm on its place.
    let world = campaign.world.as_ref()?;
    let town = world.at.as_str();
    let shop = screen.shop();
    let index = ctx.game.content.worldmaps.get(&world.map).and_then(|def| {
        let shops = def.map.town_shops(town, campaign);
        shops.iter().position(|s| s.kind == shop.kind)
    });
    let tab = match screen.tab() {
        Tab::Buy => "buy",
        Tab::Sell => "sell",
        Tab::Repair => "repair",
    };
    let view = screen.view(ctx);
    let deals: Vec<Value> = screen
        .deals(ctx)
        .iter()
        .zip(&view.lines)
        .map(|(deal, line)| {
            json!({
                "item": deal.item,
                "name": line.name,
                "count": deal.count,
                "gold": deal.gold,
                "enabled": deal.enabled,
            })
        })
        .collect();
    let selling = view
        .selling
        .as_ref()
        .map(|s| json!({ "count": s.count, "max": s.max }));
    let text = format!(
        "town {town}\nshop {:?}\ntab {tab}\nfocus {}\ngold {}",
        shop.kind, view.focus, campaign.gold
    );
    let data = json!({
        "town": town,
        "shop": shop.kind,
        "shop_index": index,
        "name": view.shop,
        "tab": tab,
        "deals": deals,
        "focus": (!deals.is_empty()).then_some(view.focus),
        "selling": selling,
        "asking_special": view.special.is_some(),
        "gold": campaign.gold,
        "stock": campaign.stock,
    });
    Some(("town shop", text, data))
}

/// Camp: the section, where the focus is, and the list's rows by id.
fn camp(h: &Core) -> Option<(&'static str, String, Value)> {
    let screen = h.screen::<CampScreen>()?;
    let ctx = h.game().ctx();
    let content = &ctx.game.content;
    let section = match screen.section() {
        Section::Supports => "supports",
        Section::Events => "events",
        Section::Leave => "leave",
    };
    let view = screen.view(ctx);
    let labels = view
        .list
        .as_ref()
        .map_or_else(Vec::new, |l| l.items.clone());
    let rows: Vec<Value> = screen
        .rows()
        .iter()
        .zip(labels.iter().map(|i| ctx.label(&i.label)))
        .map(|(row, name)| match row {
            Row::Unit(unit) => json!({ "unit": unit, "name": name }),
            Row::Talk(t) => json!({
                "talk": { "unit": t.unit, "partner": t.partner, "rank": t.rank },
                "new": t.new,
                "name": name,
            }),
            Row::Event(i) => json!({ "event": content.camp.get(*i).map(|e| &e.id), "name": name }),
        })
        .collect();
    let focus = if view.sections_focused {
        "sections"
    } else {
        "list"
    };
    let row = labels.iter().position(|i| i.focused);
    let text = format!(
        "camp\nsection {section}\nfocus {focus}\nrows {}",
        rows.len()
    );
    let data = json!({
        "section": section,
        "focus": focus,
        "row": row,
        "list": view.list_title,
        "rows": rows,
        "sections": menu_data(ctx, &view.sections)["rows"],
    });
    Some(("camp", text, data))
}
