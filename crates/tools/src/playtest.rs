// engine-friction: engine#2532, moves (game 1207 deletes it)
//! `cargo xtask playtest` (tickets 0505 and 0506, ADR-0033): bots play a
//! battle file many times, each try with fresh luck, and the report says
//! how the tries went and whether each persona met its target
//! (`docs/playtesting.md`, `docs/design/playtest-bots.md`).
//!
//! The tries, the checks and the table are the engine's playtest runner
//! (`shuyi_core::bots::playtest`), with the game's bots, measures and
//! targets from `trpg-bots`. This wrapper keeps the options, the threads,
//! the clock, the history and the game's own report lines. A report
//! depends only on the arguments: every seed range is judged once, sorted
//! by seed, so the thread count changes nothing but the speed lines.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use shuyi_platform::prelude::test::{
    Check, Entrant as _, Found, PlaytestReport, Tried, judge, play_tries,
};
use trpg_bots::{
    BattleEntrant, BattleStage, Player, StageArmy, Standing, Targets, UNIT_DEALT, UNIT_EXP,
    UNIT_KILLS, UNIT_LEVELS, arrival, can_hurt, chapters_before, field_army, flags, is_hold,
    personas_from_ron, reference_pack, unit_measure,
};
use trpg_content::{Content, battle_campaign};
use trpg_core::{
    BattleDef, BattleSetup, BattleState, Faction, GameMode, LeadGender, LeadProfile, Turn,
};

/// The command's usage text.
pub const USAGE: &str = "usage: cargo xtask playtest <battle-id> [options]\n\n\
Bots play the battle assets/battles/<battle-id>.ron many times, each try\n\
with fresh luck, and report how the tries went and whether each persona\n\
met its target (docs/playtesting.md). Exits with 1 when the battle is\n\
blocked: Casual succeeds in under 20% of tries.\n\n\
options:\n  \
--bot <bot>        who plays the player's side: baseline (default), casual,\n                     \
normal, hardcore, or all (the three personas)\n  \
--runs <n>         tries per bot (default 100)\n  \
--seed <n>         seed of the first try; try i plays seed + i (default 1)\n  \
--mode <mode>      the baseline's mode: classic or casual (default classic);\n                     \
a persona plays its own\n  \
--turn-cap <n>     stop a try after this many turns (default 60)\n  \
--json <path>      also write the report as JSON\n  \
--history <dir>    where every run is kept, to compare the next one with\n                     \
(default target/playtest-history/)\n  \
--threads <n>      threads to play on (default: five sixths of the cores)\n  \
--until-sure       stop a persona once its share of successes is clearly\n                     \
inside or outside its band (checked every 10 tries\n                     \
from 20 on, by seed, with a 99% interval): a screen\n                     \
for trying a variant, never CI's verdict\n\n\
cargo xtask playtest --merge <json>...\n\n\
Joins the --json reports of one battle's parts (other seed ranges, the\n\
same arguments otherwise) into one report, judged as one run, and prints\n\
it. Exits with 1 when the battle is blocked.";

/// Where runs are kept, from the repo root. Not committed.
const DEFAULT_HISTORY: &str = "target/playtest-history";

/// The personas' settings and the targets, from the repo root (dev
/// tooling, not game content: ticket 0506).
pub const PERSONAS_FILE: &str = "crates/bots/personas.ron";
pub const TARGETS_FILE: &str = "crates/bots/targets.ron";

/// The lead's name in a playtest.
pub const LEAD_NAME: &str = "Lead";

/// Who plays the player's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bot {
    /// The enemy AI on the player's side.
    Baseline,
    /// The Casual persona.
    Casual,
    /// The Normal persona.
    Normal,
    /// The Hardcore persona.
    Hardcore,
    /// The three personas.
    All,
}

impl Bot {
    fn parse(name: &str) -> Option<Bot> {
        match name {
            "baseline" => Some(Bot::Baseline),
            "casual" => Some(Bot::Casual),
            "normal" => Some(Bot::Normal),
            "hardcore" => Some(Bot::Hardcore),
            "all" => Some(Bot::All),
            _ => None,
        }
    }

    /// Its name, as `--bot` takes it.
    pub fn name(self) -> &'static str {
        match self {
            Bot::Baseline => "baseline",
            Bot::Casual => "casual",
            Bot::Normal => "normal",
            Bot::Hardcore => "hardcore",
            Bot::All => "all",
        }
    }

    /// The entrants it stands for, by name.
    fn entrants(self) -> Vec<&'static str> {
        match self {
            Bot::All => vec!["casual", "normal", "hardcore"],
            one => vec![one.name()],
        }
    }
}

/// The command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The battle's id (its file stem).
    pub battle: String,
    /// Tries per bot.
    pub runs: u32,
    /// Seed of the first try.
    pub seed: u64,
    /// The baseline's mode.
    pub mode: GameMode,
    /// A try stops when this turn has passed.
    pub turn_cap: Turn,
    /// Who plays.
    pub bot: Bot,
    /// Where to write the report as JSON.
    pub json: Option<PathBuf>,
    /// Where runs are kept; `None` is [`DEFAULT_HISTORY`] in the repo.
    pub history: Option<PathBuf>,
    /// Threads to play on; `None` is [`default_threads`].
    pub threads: Option<usize>,
    /// Whether a persona stops once it is sure of its band (`sure`).
    pub until_sure: bool,
}

impl Options {
    /// The defaults, for `battle`.
    pub fn new(battle: impl Into<String>) -> Self {
        Self {
            battle: battle.into(),
            runs: 100,
            seed: 1,
            mode: GameMode::Classic,
            turn_cap: 60,
            bot: Bot::Baseline,
            json: None,
            history: None,
            threads: None,
            until_sure: false,
        }
    }
}

/// Parses the command's arguments.
pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut options = Options::new("");
    let mut battle: Option<&String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if !arg.starts_with("--") {
            if battle.is_some() {
                return Err(format!("unexpected argument: {arg}"));
            }
            battle = Some(arg);
            continue;
        }
        if arg == "--until-sure" {
            options.until_sure = true;
            continue;
        }
        let value = iter
            .next()
            .ok_or_else(|| format!("{arg} requires a value"))?;
        let bad = || format!("{arg}: bad value \"{value}\"");
        match arg.as_str() {
            "--runs" => options.runs = positive(value).ok_or_else(bad)?,
            "--seed" => options.seed = value.parse().map_err(|_| bad())?,
            "--mode" => options.mode = parse_mode(value).ok_or_else(bad)?,
            "--turn-cap" => options.turn_cap = positive(value).ok_or_else(bad)?,
            "--bot" => options.bot = Bot::parse(value).ok_or_else(bad)?,
            "--json" => options.json = Some(PathBuf::from(value)),
            "--history" => options.history = Some(PathBuf::from(value)),
            "--threads" => {
                let threads = positive(value).and_then(|n| usize::try_from(n).ok());
                options.threads = Some(threads.ok_or_else(bad)?);
            }
            _ => return Err(format!("unknown option: {arg}")),
        }
    }
    battle
        .ok_or("no battle given")?
        .clone_into(&mut options.battle);
    Ok(options)
}

/// A number of at least 1.
fn positive(value: &str) -> Option<u32> {
    value.parse().ok().filter(|&n| n > 0)
}

fn parse_mode(name: &str) -> Option<GameMode> {
    match name {
        "classic" => Some(GameMode::Classic),
        "casual" => Some(GameMode::Casual),
        _ => None,
    }
}

fn mode_name(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Classic => "Classic",
        GameMode::Casual => "Casual",
    }
}

/// One entrant of a run as the report shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Played {
    /// Its name.
    pub name: String,
    /// `Classic` or `Casual`.
    pub mode: String,
    /// Wall time per try, in seconds (the speed line; it differs between
    /// two runs with the same arguments).
    pub seconds_per_try: f64,
    /// Where `--until-sure` stopped it, if it did (none in a full run).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Stopped>,
}

/// Where `--until-sure` stopped an entrant (ticket 0537).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stopped {
    /// The tries it kept, the first ones by seed.
    pub at: u32,
    /// The tries asked for.
    pub of: u32,
    /// `inside` or `outside` its band.
    pub sure: String,
}

/// A run as kept in the history and written by `--json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// When it ran, e.g. `2026-10-01 14:05 UTC`.
    pub date: String,
    /// The git commit it ran on (short hash), or `unknown`.
    pub commit: String,
    /// The battle's id.
    pub battle: String,
    /// The battle's tier (its `difficulty`).
    pub tier: String,
    /// The turn cap.
    pub turn_cap: Turn,
    /// The army the bots fielded (none in a run kept before ticket 0520).
    #[serde(default)]
    pub army: Army,
    /// Who played, in order.
    pub played: Vec<Played>,
    /// Each player unit at the battle's start (none in a run kept before
    /// ticket 0527).
    #[serde(default)]
    pub units: Vec<UnitStart>,
    /// The engine's report: every try's measures and the checks.
    pub report: PlaytestReport,
}

/// The army a run fielded (ticket 0520): one, or one per line of the
/// bots' recorded wins (0531).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Army {
    /// Where it comes from: `campaign after ch01`, `reference army lv 35
    /// by ch02` or `fresh from the character data`.
    pub from: String,
    /// Each army, line 1's first. A run kept before 0531 has none.
    #[serde(default)]
    pub lines: Vec<ArmyLine>,
}

/// One army of an [`Army`]: Classic's units, pack and gold.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ArmyLine {
    /// Each unit in unit order, `Lead exile lv 1`.
    pub units: Vec<String>,
    /// The pack, by item id.
    pub pack: Vec<String>,
    /// The gold it has.
    pub gold: u32,
}

impl ArmyLine {
    /// `Lead exile lv 1, … · pack potion, potion · gold 100`.
    fn text(&self) -> String {
        let pack = if self.pack.is_empty() {
            "empty".to_owned()
        } else {
            self.pack.join(", ")
        };
        format!(
            "{} · pack {pack} · gold {}",
            self.units.join(", "),
            self.gold
        )
    }
}

impl Army {
    /// `army · campaign after ch01 · Lead exile lv 1, … · pack potion,
    /// potion · gold 100` for one army. For several, which line a try
    /// fields, then a row per line and each unit's mean level:
    ///
    /// ```text
    /// army · campaign after ch01 · 24 lines: try N fields line (N − 1) mod 24 + 1
    ///   line 1 · Lead exile lv 5, … · pack potion · gold 100
    ///   mean · Lead 4.6, Hollis Marr 3.4, …
    /// ```
    ///
    /// Nothing for a run with no army kept.
    pub fn line(&self) -> String {
        match self.lines.as_slice() {
            _ if self.from.is_empty() => String::new(),
            [] => format!("army · {}", self.from),
            [one] => format!("army · {} · {}", self.from, one.text()),
            lines => {
                let n = lines.len();
                let mut out = format!(
                    "army · {} · {n} lines: try N fields line (N − 1) mod {n} + 1",
                    self.from
                );
                for (i, line) in lines.iter().enumerate() {
                    let _ = write!(
                        out,
                        "
  line {} · {}",
                        i + 1,
                        line.text()
                    );
                }
                let _ = write!(
                    out,
                    "
  mean · {}",
                    mean_levels(lines)
                );
                out
            }
        }
    }
}

/// Each unit's mean level over `lines`, by name, in the first line's order:
/// `Lead 4.6, Hollis Marr 3.4`. A unit shows as `<name> <class> lv <n>`.
fn mean_levels(lines: &[ArmyLine]) -> String {
    let level = |unit: &str| -> Option<(String, f64)> {
        let (name, lv) = unit.rsplit_once(" lv ")?;
        let name = name.rsplit_once(' ').map_or(name, |(n, _)| n);
        Some((name.to_owned(), lv.parse().ok()?))
    };
    let mut names: Vec<String> = Vec::new();
    let mut sums: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for line in lines {
        for (name, lv) in line.units.iter().filter_map(|u| level(u)) {
            if !names.contains(&name) {
                names.push(name.clone());
            }
            let sum = sums.entry(name).or_default();
            *sum = (sum.0 + lv, sum.1 + 1.0);
        }
    }
    let means = names.iter().map(|name| {
        let (sum, count) = sums.get(name).copied().unwrap_or((0.0, 1.0));
        format!("{name} {:.1}", sum / count)
    });
    means.collect::<Vec<_>>().join(", ")
}

/// A player unit at the battle's start (ticket 0527), in Classic: the
/// median over the stage's army lines (one per recorded win, ADR-0130).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitStart {
    /// Its name, as its measures name it.
    pub name: String,
    /// Its level arriving at the battle: the lower median over the lines.
    pub level: u32,
    /// The enemies on the map it can hurt ([`can_hurt`]): the lower median
    /// over the lines.
    pub hurt: u32,
    /// The enemies on the map.
    pub of: u32,
}

/// Each player unit of `stage` at the battle's start, in Classic, in line
/// 1's unit order: its level and the enemies it can hurt, the lower median
/// over the army lines it fights in.
pub fn unit_starts(stage: &BattleStage) -> Vec<UnitStart> {
    let mut order: Vec<String> = Vec::new();
    let mut seen: BTreeMap<String, (Vec<i64>, Vec<i64>, u32)> = BTreeMap::new();
    for army in stage.armies() {
        let battle = BattleState::new(army.classic.clone()).0;
        let players = battle
            .units()
            .iter()
            .filter(|u| u.faction == Faction::Player);
        for unit in players {
            let (hurt, of) = can_hurt(&battle, unit.id);
            if !order.contains(&unit.name) {
                order.push(unit.name.clone());
            }
            let (levels, hurts, most) = seen.entry(unit.name.clone()).or_default();
            levels.push(i64::from(unit.level));
            hurts.push(i64::from(hurt));
            *most = (*most).max(of);
        }
    }
    order
        .into_iter()
        .map(|name| {
            let (levels, hurts, of) = seen.remove(&name).unwrap_or_default();
            let at = |values| u32::try_from(median(values)).unwrap_or(0);
            UnitStart {
                level: at(levels),
                hurt: at(hurts),
                of,
                name,
            }
        })
        .collect()
}

/// What a run found: the report's text, and whether the battle is blocked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    /// The report's text.
    pub text: String,
    /// Whether a persona fell under its floor (the exit code is 1).
    pub blocked: bool,
}

/// Runs the command: plays the tries, keeps the run in the history, writes
/// the JSON file if asked, and returns the report.
pub fn run(repo_root: &Path, options: &Options) -> Result<Ran, String> {
    let content = trpg_content::load_embedded().map_err(|e| format!("content: {e}"))?;
    let read = |file: &str| {
        std::fs::read_to_string(repo_root.join(file)).map_err(|e| format!("{file}: {e}"))
    };
    let record = Record {
        date: utc_stamp(now()),
        commit: git_commit(repo_root),
        ..play(
            &content,
            &read(PERSONAS_FILE)?,
            &read(TARGETS_FILE)?,
            options,
        )?
    };
    let default_history = repo_root.join(DEFAULT_HISTORY);
    let history = options.history.as_deref().unwrap_or(&default_history);
    let file = history_file(history, options);
    let previous = last_record(&file);
    append(&file, &record).map_err(|e| format!("{}: {e}", file.display()))?;
    if let Some(path) = &options.json {
        let json = serde_json::to_string_pretty(&record).map_err(|e| e.to_string())?;
        std::fs::write(path, json + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(Ran {
        text: render(&record, previous.as_ref()),
        blocked: record.report.blocked,
    })
}

// engine-friction: engine#3447, moves (game 1404 deletes it)
/// `--merge` (ticket 0173): reads the `--json` reports at `paths`, the
/// parts of one battle's run, and joins them into one report.
pub fn merge_files(paths: &[PathBuf]) -> Result<Ran, String> {
    let records = paths
        .iter()
        .map(|path| {
            let text =
                std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
        })
        .collect::<Result<Vec<Record>, String>>()?;
    let record = merge(records)?;
    Ok(Ran {
        text: render(&record, None),
        blocked: record.report.blocked,
    })
}

// engine-friction: engine#3447, moves (game 1404 deletes it)
/// The parts of one battle's run (CI plays its slowest battles in two
/// seed ranges, ticket 0173) as one record: every part's tries judged
/// together by the first part's checks, so the checks and `blocked` are
/// those of one run over all the tries. The parts must agree on the
/// battle, tier, turn cap, army, who played and the checks; the time per
/// try is their average. The date and commit are the first part's.
pub fn merge(records: Vec<Record>) -> Result<Record, String> {
    let mut parts = records.into_iter();
    let first = parts.next().ok_or("--merge needs at least one report")?;
    let checks: Vec<Check> = first
        .report
        .checks
        .iter()
        .map(|j| j.check.clone())
        .collect();
    let names =
        |record: &Record| -> Vec<String> { record.played.iter().map(|p| p.name.clone()).collect() };
    let mut played = first.played.clone();
    let mut tries: Vec<NamedTries> = Vec::new();
    let mut count = 1.0;
    let mut add = |record: &Record| {
        tries.extend(
            record
                .report
                .entrants
                .iter()
                .map(|e| (e.name.clone(), e.tries.clone())),
        );
    };
    add(&first);
    for (index, part) in parts.enumerate() {
        let part_checks: Vec<Check> = part.report.checks.iter().map(|j| j.check.clone()).collect();
        let differs = [
            ("battle", part.battle != first.battle),
            ("tier", part.tier != first.tier),
            ("turn cap", part.turn_cap != first.turn_cap),
            ("army", part.army != first.army),
            ("units", part.units != first.units),
            ("bots", names(&part) != names(&first)),
            ("checks", part_checks != checks),
        ];
        if let Some((what, _)) = differs.iter().find(|(_, differs)| *differs) {
            return Err(format!(
                "part {} differs from part 1 in its {what}: not parts of one run",
                index + 2
            ));
        }
        for (sum, one) in played.iter_mut().zip(&part.played) {
            sum.seconds_per_try += one.seconds_per_try;
        }
        count += 1.0;
        add(&part);
    }
    for p in &mut played {
        p.seconds_per_try /= count;
    }
    let report = judge(tries, &checks).map_err(|e| e.to_string())?;
    Ok(Record {
        played,
        report,
        ..first
    })
}

/// The battle `def` as the bots play it, the same for the playtest and
/// the autobalance. The army: as its `bots_army` says (ticket 0510); else,
/// in a story chapter after the first, the armies the chapters before it
/// leave, one per line of the bots' recorded wins, each pack filled in
/// Preparations (`trpg_bots::arrival`, tickets 0520 and 0531); else the
/// characters of its player slots, fresh from the character data (as the
/// debug Quick Battle fields them).
pub fn stage(content: &Content, def: &BattleDef) -> Result<BattleStage, String> {
    let lead = LeadProfile::new(LEAD_NAME, LeadGender::Male);
    if def.bots_army.is_none()
        && let Some(classic) = arrival(content, def, GameMode::Classic, &lead)?
    {
        let casual = arrival(content, def, GameMode::Casual, &lead)?.unwrap_or_default();
        let mut armies = classic
            .into_iter()
            .zip(casual)
            .map(|(classic, casual)| StageArmy { classic, casual });
        let first = armies.next().ok_or("no army")?;
        return Ok(BattleStage::of_lines(first, armies.collect()));
    }
    let setup = |mode| -> BattleSetup {
        let mut campaign = battle_campaign(content, def, mode, lead.clone());
        let Some(army) = &def.bots_army else {
            return campaign.battle_setup(def, &content.tables());
        };
        field_army(&mut campaign, content, army);
        let mut setup = campaign.battle_setup(def, &content.tables());
        setup.pack.items = reference_pack(content, army, def.pack_cap);
        setup
    };
    Ok(BattleStage::new(
        setup(GameMode::Classic),
        setup(GameMode::Casual),
    ))
}

/// The army of `stage`, battle `def`'s, as the report shows it: where it
/// comes from, and each army's Classic units, pack and gold (Casual's are
/// the same but for the mode).
pub fn army(content: &Content, def: &BattleDef, stage: &BattleStage) -> Army {
    let before = chapters_before(content, &def.id);
    let from = match (&def.bots_army, before.last()) {
        (Some(army), _) => format!("reference army lv {} by {}", army.level, army.chapter),
        (None, Some(last)) => format!("campaign after {}", last.id),
        (None, None) => "fresh from the character data".to_owned(),
    };
    let line = |army: &StageArmy| {
        let setup = &army.classic;
        let players = setup.units.iter().filter(|u| u.faction == Faction::Player);
        ArmyLine {
            units: players
                .map(|u| format!("{} {} lv {}", u.name, u.class.0, u.level))
                .collect(),
            pack: setup.pack.items.iter().map(|i| i.0.clone()).collect(),
            gold: setup.gold,
        }
    };
    Army {
        from,
        lines: stage.armies().iter().map(line).collect(),
    }
}

/// Plays every try of `options` with the personas of `personas` (the text
/// of `personas.ron`) and judges them with `targets` (`targets.ron`'s):
/// the record, but for its date and commit.
pub fn play(
    content: &Content,
    personas: &str,
    targets: &str,
    options: &Options,
) -> Result<Record, String> {
    let Some(def) = content.battles.get(&options.battle) else {
        let known: Vec<&str> = content.battles.keys().map(String::as_str).collect();
        return Err(format!(
            "no battle \"{}\" in assets/battles (there: {})",
            options.battle,
            known.join(", ")
        ));
    };
    let stage = stage(content, def)?;
    let personas = personas_from_ron(personas)?;
    let targets = Targets::from_ron(targets)?;
    let entrants = options
        .bot
        .entrants()
        .into_iter()
        .map(|name| match personas.get(name) {
            Some(persona) => Ok(BattleEntrant::persona(
                name,
                persona.clone(),
                content.ai,
                &stage,
            )),
            None if name == "baseline" => Ok(BattleEntrant::new(
                name,
                options.mode,
                Player::Baseline,
                content.ai,
                &stage,
            )),
            None => Err(format!("no persona \"{name}\" in {PERSONAS_FILE}")),
        })
        .collect::<Result<Vec<_>, String>>()?;
    let names: Vec<&str> = entrants.iter().map(BattleEntrant::name).collect();
    let checks = targets.checks_of(def.difficulty, def.kind, is_hold(def), &names);

    // The most thinking first, so the longest tries don't start last.
    let thinking: Vec<u64> = entrants
        .iter()
        .map(|e| personas.get(e.name()).map_or(0, |p| thinking(p.settings)))
        .collect();
    let stops = options.until_sure.then_some(checks.as_slice());
    let ran = play_on_threads(&stage, &entrants, &thinking, stops, options)?;
    let played = entrants
        .iter()
        .zip(&ran)
        .map(|(entrant, ran)| Played {
            name: entrant.name().to_owned(),
            mode: mode_name(entrant.mode()).to_owned(),
            seconds_per_try: per_try(ran.took, ran.tries.1.len()),
            stopped: ran.stopped.map(|(at, sure)| Stopped {
                at,
                of: options.runs,
                sure: sure.name().to_owned(),
            }),
        })
        .collect();
    let tries = ran.into_iter().map(|r| r.tries).collect();
    let report = judge(tries, &checks).map_err(|e| e.to_string())?;
    Ok(Record {
        date: String::new(),
        commit: String::new(),
        battle: options.battle.clone(),
        tier: format!("{:?}", def.difficulty),
        turn_cap: options.turn_cap,
        army: army(content, def, &stage),
        played,
        units: unit_starts(&stage),
        report,
    })
}

/// One entrant's tries, by name.
type NamedTries = (String, Vec<Tried>);

/// The threads a run plays on by default: five sixths of the cores, at
/// least 1. On Nick's 24-thread laptop 20 threads play `ch01 --bot all`
/// within 15% of all 24's speed, and leave the machine some room; 12 take
/// half as long again (ticket 0537's threads table).
pub fn default_threads(cores: usize) -> usize {
    (cores - cores / 6).max(1)
}

/// How much a persona with `settings` thinks per decision: the copies it
/// plays a command on, at most.
fn thinking(settings: shuyi_core::PlanSettings) -> u64 {
    [
        settings.width,
        settings.candidates,
        settings.samples,
        settings.depth,
    ]
    .iter()
    .map(|&n| u64::from(n))
    .product()
}

/// One entrant's run: its tries by seed, the time they took, and where
/// `--until-sure` stopped it.
struct EntrantRun {
    tries: NamedTries,
    took: Duration,
    stopped: Option<(u32, sure::Sure)>,
}

/// Seconds per try of `tries` that `took` in all; all of it for none.
fn per_try(took: Duration, tries: usize) -> f64 {
    let tries = u32::try_from(tries.max(1)).unwrap_or(u32::MAX);
    took.as_secs_f64() / f64::from(tries)
}

/// The tries to play, `(entrant, try)` with the try counted from the
/// first seed: the entrants that think most first (`thinking`, ties in
/// their order), each one's tries in seed order. Every pair once.
fn work_order(thinking: &[u64], runs: u32) -> Vec<(usize, u32)> {
    let mut entrants: Vec<usize> = (0..thinking.len()).collect();
    entrants.sort_by_key(|&e| std::cmp::Reverse(thinking[e]));
    entrants
        .into_iter()
        .flat_map(|e| (0..runs).map(move |i| (e, i)))
        .collect()
}

/// The stoppers, locked; a thread that panicked holding them left them
/// whole (each change is one assignment).
fn lock(stoppers: &Mutex<Vec<sure::Stopper>>) -> std::sync::MutexGuard<'_, Vec<sure::Stopper>> {
    stoppers
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A try done on a thread: its entrant's index, its index from the first
/// seed, the try, and how long it took; or why it stopped.
type Done = Result<(usize, u32, Vec<Tried>, Duration), String>;

/// Every entrant's tries, played try by try on the threads, which take
/// the next try of one shared queue ([`work_order`]) as each is free;
/// each try is timed. With `stops` (the checks, for `--until-sure`), an
/// entrant's tries past its stop are left out: tries already started
/// finish and are dropped, so the stop is the same on any thread count.
fn play_on_threads(
    stage: &BattleStage,
    entrants: &[BattleEntrant],
    thinking: &[u64],
    stops: Option<&[Check]>,
    options: &Options,
) -> Result<Vec<EntrantRun>, String> {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let threads = options
        .threads
        .unwrap_or_else(|| default_threads(cores))
        .max(1);
    let work = work_order(thinking, options.runs);
    let next = AtomicUsize::new(0);
    let stoppers: Option<Mutex<Vec<sure::Stopper>>> = stops.map(|checks| {
        let each = entrants.iter();
        Mutex::new(
            each.map(|e| sure::Stopper::new(e.name(), checks, options.runs))
                .collect(),
        )
    });
    let (work, next, stoppers) = (&work, &next, &stoppers);
    let done: Vec<Done> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(move || {
                    let mut done = Vec::new();
                    while let Some(&(e, i)) = work.get(next.fetch_add(1, Ordering::Relaxed)) {
                        if stoppers.as_ref().is_some_and(|s| !lock(s)[e].wants(i)) {
                            continue;
                        }
                        let entrant = &entrants[e];
                        let seed = options.seed.wrapping_add(u64::from(i));
                        let started = Instant::now();
                        let one = play_tries(stage, entrant, seed..seed + 1, options.turn_cap)
                            .map_err(|err| format!("{}: try {seed}: {err}", entrant.name()));
                        if let (Some(s), Ok(tried)) = (stoppers, &one) {
                            for t in tried {
                                lock(s)[e].add(i, t);
                            }
                        }
                        done.push(one.map(|tried| (e, i, tried, started.elapsed())));
                    }
                    done
                })
            })
            .collect();
        let joined = workers.into_iter().flat_map(|worker| match worker.join() {
            Ok(done) => done,
            Err(panic) => std::panic::resume_unwind(panic),
        });
        joined.collect()
    });
    let stopped: Vec<Option<(u32, sure::Sure)>> = match stoppers {
        Some(s) => lock(s).iter().map(sure::Stopper::stopped).collect(),
        None => vec![None; entrants.len()],
    };
    let mut done = done.into_iter().collect::<Result<Vec<_>, String>>()?;
    done.sort_by_key(|&(e, i, _, _)| (e, i));
    let mut ran: Vec<EntrantRun> = entrants
        .iter()
        .zip(&stopped)
        .map(|(e, &stopped)| EntrantRun {
            tries: (e.name().to_owned(), Vec::new()),
            took: Duration::ZERO,
            stopped,
        })
        .collect();
    for (e, i, mut tried, elapsed) in done {
        let ran = &mut ran[e];
        if ran.stopped.is_none_or(|(at, _)| i < at) {
            ran.tries.1.append(&mut tried);
            ran.took += elapsed;
        }
    }
    Ok(ran)
}

/// The report's text: a header, the engine's table (the checks and every
/// try), then the game's own lines per entrant, with `previous`' numbers
/// as `was …` if there was a run before.
pub fn render(record: &Record, previous: Option<&Record>) -> String {
    let mut out = String::new();
    let names: Vec<&str> = record.played.iter().map(|p| p.name.as_str()).collect();
    // Writing to a `String` can't fail.
    let _ = writeln!(
        out,
        "{} · {} tier · {} · turn cap {}",
        record.battle,
        record.tier,
        names.join(", "),
        record.turn_cap
    );
    let army = record.army.line();
    if !army.is_empty() {
        let _ = writeln!(out, "{army}");
    }
    let _ = write!(out, "{}", record.report);
    out.push('\n');
    let width = names.iter().map(|n| n.chars().count()).max().unwrap_or(0);
    for played in &record.played {
        let Some(entrant) = record
            .report
            .entrants
            .iter()
            .find(|e| e.name == played.name)
        else {
            continue;
        };
        let lines = Lines::of(&played.mode, &entrant.tries);
        let pad = " ".repeat(width + 13);
        let _ = writeln!(
            out,
            "{:<width$} · {:<7} · won {}/{} · {} per try  {} · most: {}",
            played.name,
            played.mode,
            lines.won,
            lines.count,
            lines.falls_name,
            lines.falls_per_try(),
            lines.fell_most.as_deref().unwrap_or("nobody"),
        );
        let _ = writeln!(
            out,
            "{pad}items per try  median {}  max {} · turns median {} · {:.2} s per try{}",
            lines.items_median,
            lines.items_max,
            lines.turns_median,
            played.seconds_per_try,
            was(&record.report, previous, &played.name),
        );
        if let Some(stopped) = &played.stopped {
            let _ = writeln!(
                out,
                "{pad}stopped at {} of {} (sure: {})",
                stopped.at, stopped.of, stopped.sure
            );
        }
    }
    for played in &record.played {
        if let Some(entrant) = record
            .report
            .entrants
            .iter()
            .find(|e| e.name == played.name)
        {
            out.push_str(&units_table(record, &played.name, &entrant.tries));
        }
    }
    if let Some(p) = previous {
        let _ = writeln!(out, "previous  {} · commit {}", p.date, p.commit);
    }
    out
}

/// The units table of entrant `name`'s `tries` (ticket 0527): a line per
/// player unit at the battle's start, its level, the enemies it can hurt,
/// the medians of what it did per try, its share of the army's EXP over
/// every try, and its flags (`trpg_bots::flags`). Nothing for a run kept
/// without its units.
fn units_table(record: &Record, name: &str, tries: &[Tried]) -> String {
    let units = &record.units;
    if units.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "
{} · units ({name}, {} tries)",
        record.battle,
        tries.len()
    );
    let per_try = |what: &str, unit: &str| -> Vec<i64> {
        tries
            .iter()
            .map(|t| unit_measure(&t.measures, what, unit))
            .collect()
    };
    let total = |unit: &str| -> u64 {
        let sum: i64 = per_try(UNIT_EXP, unit).iter().sum();
        u64::try_from(sum).unwrap_or(0)
    };
    let army_exp: u64 = units.iter().map(|u| total(&u.name)).sum();
    let army_level = median(units.iter().map(|u| i64::from(u.level)).collect());
    let width = units
        .iter()
        .map(|u| u.name.chars().count())
        .max()
        .unwrap_or(0);
    for unit in units {
        let exp = total(&unit.name);
        let share = (exp * 100 + army_exp / 2)
            .checked_div(army_exp)
            .map_or_else(|| "-".to_owned(), |pct| format!("{pct}%"));
        let standing = Standing {
            can_hurt: (unit.hurt, unit.of),
            level: i64::from(unit.level),
            army_level,
            exp,
            army_exp,
            army_size: u64::try_from(units.len()).unwrap_or(u64::MAX),
        };
        let flagged: Vec<&str> = flags(&standing)
            .into_iter()
            .map(trpg_bots::Flag::text)
            .collect();
        let hurt = format!("{}/{}", unit.hurt, unit.of);
        let mut line = format!(
            "{:<width$}  lv {:<2}  can hurt {hurt:<5}  dealt med {:<3}  kills med {:<2}  \
             levels med +{:<2}  exp share {share:<4}",
            unit.name,
            unit.level,
            median(per_try(UNIT_DEALT, &unit.name)),
            median(per_try(UNIT_KILLS, &unit.name)),
            median(per_try(UNIT_LEVELS, &unit.name)),
        );
        if !flagged.is_empty() {
            let _ = write!(line, "  ⚑ {}", flagged.join(" · "));
        }
        let _ = writeln!(out, "{}", line.trim_end());
    }
    out
}

/// The game's numbers of one entrant's tries.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Lines {
    count: usize,
    won: i64,
    /// `deaths` in Classic, `retreats` in Casual.
    falls_name: &'static str,
    /// Tries in which 0, 1, 2, and 3 or more player units fell.
    falls: [u32; 4],
    /// The unit that fell in the most tries, and how many (`Kael 41×`).
    fell_most: Option<String>,
    items_median: i64,
    items_max: i64,
    turns_median: i64,
}

impl Lines {
    fn of(mode: &str, tries: &[Tried]) -> Lines {
        let falls_name = if mode == "Casual" {
            "retreats"
        } else {
            "deaths"
        };
        let measure = |name: &str| -> Vec<i64> {
            tries
                .iter()
                .map(|t| t.measures.get(name).copied().unwrap_or(0))
                .collect()
        };
        let mut falls = [0; 4];
        for n in measure(falls_name) {
            falls[usize::try_from(n.clamp(0, 3)).unwrap_or(3)] += 1;
        }
        let mut fell: BTreeMap<&str, u32> = BTreeMap::new();
        for t in tries {
            let units = t.measures.keys().filter_map(|k| k.strip_prefix("fell "));
            for unit in units.filter(|u| !u.ends_with(" turn")) {
                *fell.entry(unit).or_default() += 1;
            }
        }
        // Most often first, then by name.
        let most = fell
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)));
        let items = measure("items");
        Lines {
            count: tries.len(),
            won: measure("won").iter().sum(),
            falls_name,
            falls,
            fell_most: most.map(|(unit, n)| format!("{unit} {n}×")),
            items_median: median(items.clone()),
            items_max: items.into_iter().max().unwrap_or(0),
            turns_median: median(measure("turns")),
        }
    }

    /// `0: 30  1: 21  2: 25  3+: 24`.
    fn falls_per_try(&self) -> String {
        let [none, one, two, more] = self.falls;
        format!("0: {none}  1: {one}  2: {two}  3+: {more}")
    }
}

/// The median of `values`, the lower middle one of an even count; 0 for
/// none.
fn median(mut values: Vec<i64>) -> i64 {
    values.sort_unstable();
    values
        .get(values.len().saturating_sub(1) / 2)
        .copied()
        .unwrap_or(0)
}

/// ` · was 47/100 succeed` (or ` · was won 63/100` for an entrant with no
/// check): `name`'s headline number in `previous`, if it played there.
fn was(report: &PlaytestReport, previous: Option<&Record>, name: &str) -> String {
    let Some(previous) = previous else {
        return String::new();
    };
    let rate = |report: &PlaytestReport| {
        report
            .checks
            .iter()
            .find_map(|j| match (&j.check, &j.found) {
                (
                    Check::Rate { entrant, .. },
                    Found::Rate {
                        successes, count, ..
                    },
                ) if entrant == name => Some((*successes, *count)),
                _ => None,
            })
    };
    if rate(report).is_some() {
        return rate(&previous.report)
            .map_or_else(String::new, |(s, n)| format!(" · was {s}/{n} succeed"));
    }
    let Some(entrant) = previous.report.entrants.iter().find(|e| e.name == name) else {
        return String::new();
    };
    let won: i64 = entrant
        .tries
        .iter()
        .filter_map(|t| t.measures.get("won"))
        .sum();
    format!(" · was won {won}/{}", entrant.tries.len())
}

/// The history file of `options`' battle and bot in `dir` (and mode, for
/// the baseline): one run per line, oldest first.
fn history_file(dir: &Path, options: &Options) -> PathBuf {
    let name = match options.bot {
        Bot::Baseline => format!(
            "{}-baseline-{}.jsonl",
            options.battle,
            mode_name(options.mode).to_lowercase()
        ),
        bot => format!("{}-{}.jsonl", options.battle, bot.name()),
    };
    dir.join(name)
}

/// The last run kept in `file`, if any.
fn last_record(file: &Path) -> Option<Record> {
    let text = std::fs::read_to_string(file).ok()?;
    text.lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
}

/// Adds `record` to `file`, creating it and its folder if needed.
fn append(file: &Path, record: &Record) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let line = serde_json::to_string(record)?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    writeln!(file, "{line}")
}

/// The short hash of the commit checked out in `repo_root`, or `unknown`.
fn git_commit(repo_root: &Path) -> String {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["rev-parse", "--short", "HEAD"])
        .output();
    let hash = output
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    hash.filter(|h| !h.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

/// Seconds since 1970-01-01 00:00 UTC.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// `secs` since 1970-01-01 00:00 UTC as `2026-10-01 14:05 UTC`.
fn utc_stamp(secs: u64) -> String {
    let leap =
        |year: u64| year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    let mut days = secs / 86_400;
    let mut year = 1970;
    // Bounded, so a wrong count of days can't spin forever.
    for candidate in 1970..=9999 {
        year = candidate;
        let length = if leap(year) { 366 } else { 365 };
        if days < length {
            break;
        }
        days -= length;
    }
    let february = if leap(year) { 29 } else { 28 };
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    let minutes = secs % 86_400 / 60;
    format!(
        "{year}-{month:02}-{:02} {:02}:{:02} UTC",
        days + 1,
        minutes / 60,
        minutes % 60
    )
}

mod sure;

#[cfg(test)]
mod tests;
