//! Every line of text the battle's views show, for tests asking whether
//! the screen shows something (`Harness::battle_shows`, ticket 1289).
//! Built for this crate's tests and for the `harness` feature only: it
//! reads names straight from the views, which the game itself never does.

use super::*;

impl BattleView {
    /// Every line of text the view shows, for tests asking whether the
    /// screen shows something.
    pub fn texts(&self) -> Vec<String> {
        let mut texts = vec![self.help.plain()];
        if let Some(t) = &self.toggles {
            texts.push(t.left.plain());
            texts.extend(t.auto_end.as_ref().map(|(a, _)| a.plain()));
        }
        texts.extend(self.tip.iter().map(|t| t.close.plain()));
        let how = self.tip.iter().flat_map(|t| &t.how);
        texts.extend(how.map(StyledText::plain));
        let items = self.lesson.iter().flat_map(|l| &l.items);
        texts.extend(items.map(|i| i.label.plain()));
        texts.extend(self.own_texts().into_iter().map(str::to_owned));
        if let Some(DialogView::Question(q)) = &self.dialog {
            texts.extend(q.keys.as_ref().map(StyledText::plain));
        }
        // The menu's lines, in English.
        let menu = self.menu.iter().flat_map(|m| &m.menu.items);
        texts.extend(menu.map(|i| crate::widgets::menu::english(&i.label)));
        texts.extend(self.forecast.iter().flat_map(ForecastView::texts));
        texts.extend(self.info.iter().flat_map(InfoView::texts));
        if let Some(b) = &self.fight_box {
            texts.extend(b.banner.clone());
            for side in &b.sides {
                texts.push(side.name.clone());
                texts.extend(side.result.clone());
            }
        }
        texts.extend(self.progress.iter().flat_map(ProgressView::texts));
        texts
    }

    /// The lines of text of the parts with no view type of their own.
    fn own_texts(&self) -> Vec<&str> {
        let mut texts: Vec<&str> = Vec::new();
        if let Some(h) = self.menu.as_ref().and_then(|m| m.header.as_ref()) {
            texts.push(&h.name);
            texts.extend(h.uses.as_ref().map(|u| u.text.as_str()));
        }
        if let Some(p) = &self.panel {
            if let Some(t) = &p.terrain {
                texts.extend([t.name.as_str(), &t.bonuses]);
                texts.extend(t.heals.as_deref());
            }
            if let Some(u) = &p.unit {
                texts.extend([u.name.as_str(), &u.class_level, &u.faction_name]);
                if let Some(line) = &u.element {
                    texts.extend([line.label.as_str(), line.name.as_str()]);
                }
            }
            texts.push(&p.gold);
        }
        match &self.dialog {
            Some(DialogView::Objective(o)) => {
                texts.push(o.title.as_str());
                texts.extend(o.lines.iter().flat_map(|l| [l.label.as_str(), &l.text]));
                texts.push(&o.turn);
                texts.extend(o.village.as_deref());
                if let Some(n) = &o.notes {
                    texts.extend(note_texts(n));
                }
            }
            Some(DialogView::Question(q)) => texts.push(&q.text),
            None => {}
        }
        if let Some(n) = &self.notes {
            texts.extend(note_texts(n));
        }
        if let Some(b) = &self.banner {
            texts.extend([b.title.as_str(), &b.subtitle]);
        }
        if let Some(t) = &self.tip {
            texts.extend([t.title.as_str(), &t.heading]);
            texts.extend(t.lines.iter().map(String::as_str));
        }
        if let Some(l) = &self.lesson {
            texts.extend([l.title.as_str(), &l.heading, &l.progress]);
            texts.extend(l.lines.iter().map(String::as_str));
        }
        texts.extend(self.message.as_ref().map(|m| m.text.as_str()));
        texts
    }

    /// Whether some text of the view ([`texts`](Self::texts)) contains
    /// `text`.
    pub fn shows(&self, text: &str) -> bool {
        self.texts().iter().any(|t| t.contains(text))
    }
}

/// The title and lines of `notes`.
fn note_texts(notes: &NotesView) -> impl Iterator<Item = &str> {
    std::iter::once(notes.title.as_str()).chain(notes.lines.iter().map(String::as_str))
}

impl ForecastView {
    /// Every line of text the forecast shows, for tests.
    pub fn texts(&self) -> Vec<String> {
        let mut texts = vec![self.title.clone(), self.total_name.clone()];
        texts.extend(self.skill.as_ref().map(|s| s.name.clone()));
        for side in &self.sides {
            texts.extend([side.name.clone(), side.weapon.clone()]);
            texts.extend(side.affinity.clone());
            if let Some(LeftView::Broken(b)) = &side.left {
                texts.push(b.clone());
            }
        }
        texts.extend(self.strikes.iter().map(|s| s.text.clone()));
        texts.extend(self.no_counter.clone());
        texts.extend(self.struck.iter().map(|s| s.name.clone()));
        texts.extend(self.notes.iter().cloned());
        texts
    }
}

impl GuidesView {
    /// Every line of text the list shows, for tests.
    pub fn texts(&self) -> Vec<String> {
        let mut texts = vec![self.title.clone(), self.heading.clone()];
        texts.extend(self.topics.iter().cloned());
        texts.extend(self.lines.iter().cloned());
        texts
    }
}

impl InfoView {
    /// Every line of text the info screen shows, for tests.
    pub fn texts(&self) -> Vec<String> {
        let mut texts = vec![
            self.portrait.clone(),
            self.name.clone(),
            self.class_level.clone(),
            format!("{} {}/{}", self.hp_name, self.hp, self.max),
            self.stats_title.clone(),
            self.skills_title.clone(),
            self.ranks_title.clone(),
            self.weapons_title.clone(),
            self.armour.title.clone(),
            self.accessory.title.clone(),
            self.spells_title.clone(),
        ];
        texts.push(format!("{} {}", self.mov_name, self.mov));
        texts.extend(self.movement.clone());
        texts.extend(self.tags.iter().cloned());
        let stats = self.stats.iter().map(|s| format!("{} {}", s.name, s.value));
        texts.extend(stats);
        for e in &self.effects {
            texts.extend([e.name.clone(), e.mods.clone(), e.until.clone()]);
        }
        if !self.effects.is_empty() {
            texts.push(self.effects_title.clone());
        }
        for s in &self.skills {
            texts.extend([s.name.clone(), s.effect.clone()]);
            texts.extend(s.cost.clone());
        }
        for r in &self.ranks {
            texts.extend([r.kind.clone(), r.rank.clone()]);
            texts.extend(r.trait_.clone());
        }
        if let Some(line) = &self.element {
            texts.extend([line.label.clone(), line.name.clone()]);
        }
        for (kind, rank) in &self.affinities {
            texts.extend([kind.clone(), rank.clone()]);
        }
        if !self.affinities.is_empty() {
            texts.push(self.affinities_title.clone());
        }
        for w in self.weapons.iter().flatten() {
            texts.extend([w.name.clone(), w.numbers.clone()]);
            texts.extend(w.broken.clone());
        }
        for (name, bonus) in [&self.armour, &self.accessory]
            .into_iter()
            .filter_map(|g| g.item.as_ref())
        {
            texts.extend([name.clone(), bonus.clone()]);
        }
        let spells = self.spells.iter();
        texts.extend(spells.map(|s| format!("{} {}/{}", s.name, s.left, s.uses)));
        texts
    }
}

impl ProgressView {
    /// Every line of text the page shows, for tests.
    pub fn texts(&self) -> Vec<String> {
        match self {
            Self::Exp(e) => vec![e.name.clone(), e.exp_name.clone(), e.exp.to_string()],
            Self::Gains(g) => {
                let mut texts = vec![g.banner.clone(), g.name.clone(), g.line.clone()];
                texts.extend(g.face.is_none().then(|| g.placeholder.clone()));
                texts.extend(g.stats.iter().map(|s| {
                    let parts = crate::screens::battle::progress::stat_row_parts;
                    let (row, gain) = parts(&s.name, s.before, s.gain);
                    row + &gain.unwrap_or_default()
                }));
                texts
            }
            Self::Class(c) => {
                let mut texts = vec![c.name.clone(), c.line.clone()];
                texts.extend(c.mastered.clone());
                texts.extend(c.lines.iter().cloned());
                texts
            }
        }
    }
}

impl RewindView {
    /// Every line of text the screen shows, for tests.
    pub fn texts(&self) -> Vec<String> {
        let mut texts = vec![self.title.clone(), self.charges.clone()];
        texts.extend(self.entries.iter().cloned());
        texts.extend(self.nothing.clone());
        texts.extend(self.prompt.clone());
        texts
    }
}

impl ShopScreenView {
    /// Every line of text the screen shows, for tests.
    pub fn texts(&self) -> Vec<String> {
        let mut texts = vec![self.shop.clone(), self.gold.clone(), self.unit.clone()];
        texts.extend(self.tabs.iter().cloned());
        for l in &self.lines {
            texts.extend([l.name.clone(), l.gold.clone(), l.detail.clone()]);
        }
        if let Some(sell) = &self.selling {
            texts.extend([sell.question.clone(), sell.gold.clone()]);
        }
        if let Some(ask) = &self.special {
            texts.push(ask.text.clone());
            texts.extend(ask.answers.iter().map(|a| a.label.clone()));
        }
        texts.push(self.help.plain());
        texts
    }
}
