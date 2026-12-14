//! `cargo shuyi autobalance --stage <battle-id>` (ticket 0509): the plan
//! the engine's command searches. The battle file, its kind's knobs
//! (`trpg_bots::knobs`), 0506's three personas judged by `targets.ron`'s
//! bands for the battle's tier, one try of a persona on a changed battle,
//! and `--apply` writing the battle file back. The options, the threads,
//! the search and the report are the engine's (engine#2127, engine#2541).

use std::path::Path;
use std::sync::Arc;

use shuyi_assets::ron_text::Edit;
use shuyi_cli::game::StageWrite;
use shuyi_cli::prelude::{AutobalanceInput, AutobalancePlan, Tunable};
use shuyi_platform::prelude::test::{Knob, play_try};
use trpg_bots::{BattleEntrant, Persona, Targets, TunedBattle, is_hold, knobs, personas_from_ron};
use trpg_content::battle::BATTLES_DIR;
use trpg_content::battle::tune::BattleText;
use trpg_content::bundle;

use crate::playtest::{PERSONAS_FILE, TARGETS_FILE, army, stage};

/// Who the search lands in their bands: the personas, never the baseline.
const ENTRANTS: [&str; 3] = ["casual", "normal", "hardcore"];

/// The battles `--stage` takes, by id.
pub fn stages() -> Vec<String> {
    let content = trpg_content::load_embedded();
    content.map_or_else(|_| Vec::new(), |c| c.battles.into_keys().collect())
}

/// The plan of battle `stage`, the personas' settings and targets read
/// from under `root`, where `--apply` writes the battle file too.
pub fn plan(
    root: &Path,
    stage_id: Option<&str>,
    input: &AutobalanceInput,
) -> Result<AutobalancePlan, String> {
    if let Some(option) = input.start.first() {
        return Err(format!(
            "autobalance takes no game option, not {}",
            option.flag
        ));
    }
    let id = stage_id.ok_or("name the battle to balance with --stage")?;
    let content = Arc::new(trpg_content::load_embedded().map_err(|e| format!("content: {e}"))?);
    let path = format!("{BATTLES_DIR}/{id}.ron");
    let source = bundle::file(&path).ok_or_else(|| format!("no battle \"{id}\""))?;
    let shown = bundle::display_path(&path);
    let text = BattleText::parse(&shown, id, &source).map_err(|e| e.to_string())?;
    let battle = TunedBattle::new(text, content);

    let knobs = knobs(&battle)?;
    let file = root.join(&shown);
    let write = Box::new(move |battle: &TunedBattle| write(&file, &shown, battle));
    tuned_plan(root, id, battle, knobs, write)
}

/// `--apply`: `battle` written to `file` (shown as `shown`), its undo
/// printed. An edit the file refuses is the error, and nothing is written.
fn write(file: &Path, shown: &str, battle: &TunedBattle) -> Result<Vec<String>, String> {
    let written = battle.text.written().map_err(|e| e.to_string())?;
    std::fs::write(file, &written.text).map_err(|e| format!("{shown}: {e}"))?;
    eprint!("{}", undo_text(shown, &written.inverse));
    Ok(vec![shown.to_owned()])
}

/// The edits that undo an `--apply` of `file`, one a line, as RFC 6902
/// names them, with RON values.
fn undo_text(file: &str, inverse: &[Edit]) -> String {
    let mut out = format!("undo of {file} ({} edits, in order):\n", inverse.len());
    for edit in inverse {
        let line = match edit {
            Edit::Replace { path, value, .. } => format!("replace {path} {value}"),
            Edit::Add { path, value, .. } => format!("add {path} {value}"),
            Edit::Remove { path, .. } => format!("remove {path}"),
            Edit::Move { from, path, .. } => format!("move {from} {path}"),
            other => format!("{other:?}"),
        };
        out += "  ";
        out += &line;
        out += "\n";
    }
    out
}

/// The plan of `battle`, of id `id`, changed by `knobs` and written by
/// `write`: the personas' settings and targets read from under `root`.
pub fn tuned_plan(
    root: &Path,
    id: &str,
    battle: TunedBattle,
    knobs: Vec<Box<dyn Knob<TunedBattle>>>,
    write: StageWrite<TunedBattle>,
) -> Result<AutobalancePlan, String> {
    let def = battle.load()?;
    let content = battle.content();
    let read =
        |file: &str| std::fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"));
    let all = personas_from_ron(&read(PERSONAS_FILE)?)?;
    let personas = ENTRANTS
        .iter()
        .map(|&name| all.get(name).cloned().ok_or(name))
        .collect::<Result<Vec<Persona>, _>>()
        .map_err(|name| format!("no persona \"{name}\" in {PERSONAS_FILE}"))?;
    let targets = Targets::from_ron(&read(TARGETS_FILE)?)?;
    let (tier, kind, hold) = (def.difficulty, def.kind, is_hold(&def));
    // The army is the battle's as authored: a knob changes only enemies.
    let fielded = army(&content, &def, &stage(&content, &def)?).line();

    let play = Box::new(move |battle: &TunedBattle, entrant: usize, seed, turns| {
        let stage = stage(&content, &battle.load()?)?;
        let name = ENTRANTS[entrant];
        let persona = BattleEntrant::persona(name, personas[entrant].clone(), content.ai, &stage);
        play_try(&stage, &persona, seed, turns).map_err(|e| e.to_string())
    });
    Ok(AutobalancePlan::new(
        format!("{id} · {tier:?} tier · {:?}\n{fielded}", def.kind),
        ENTRANTS.iter().map(|&n| (n.to_owned(), None)).collect(),
        Box::new(move |names| targets.checks_of(tier, kind, hold, names)),
        Box::new(Tunable::new(battle, knobs, play, write)),
    ))
}

#[cfg(test)]
mod tests;
