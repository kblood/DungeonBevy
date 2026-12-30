//! The card of one creature.

use super::{Make, small, thousandths};
use crate::clicks::Do;
use ug_canvas::{Card, Choice, Ink, Line, Need, Tip, skin};
use ug_contract::{
    AttackKind, AttackRow, Creature, CreatureId, Driver, Element, Goods, HEROES, KindRow, NOBODY, Plan, Reason, SpellKind, Status, Task,
};

impl Make<'_> {
    pub fn card(&self, id: CreatureId) -> Option<Card<Do>> {
        let game = self.game;
        let c = game.sim.creatures.get(id)?;
        let row = game.rules.kind(c.kind);
        let mine = c.keeper == game.me && c.captive.is_none();
        let captive = c.captive.filter(|p| p.of == game.me);
        let kind_key = format!("kind.{}", row.id);
        let kind = self.text(&kind_key);
        let side = match () {
            _ if captive.is_some() => Some("card.captive"),
            _ if mine => None,
            _ if c.keeper == HEROES => Some("card.hero"),
            _ if c.keeper == NOBODY => Some("card.asleep"),
            _ => Some("card.rival"),
        };
        let mut kind_tip = self.tip(&kind_key);
        if mine && row.pay > 0 {
            kind_tip.foot = self.count("card.wage", ug_rooms::wage(&game.rules, c.kind, c.level));
        }
        // What it does and the red ink say on whose side it is; the card is narrow.
        if let Some(side) = side {
            kind_tip.foot = self.text(side);
        }
        // Another person's creature names them, and says friend or foe.
        if !mine && captive.is_none() && c.keeper < HEROES {
            if let Some(who) = crate::log::keeper_name(game, c.keeper) {
                let key = if game.sim.company.friends(game.me, c.keeper) { "card.friend" } else { "card.foe" };
                kind_tip.foot = ug_text::with(self.lang, key, &[("name", &who)]);
            }
        }
        let warn = match () {
            _ if mine && c.life.owed > 0 => self.count("card.owed", c.life.owed),
            _ if !mine && !c.raid.seen.is_empty() => self.count("card.seen", c.raid.seen.len()),
            _ => String::new(),
        };
        let next = game.rules.base.xp * u32::from(c.level.max(1));
        let feels = mine && !row.worker;
        let buttons = match captive {
            Some(p) => self.fates(self.fate_of(id, &p), |f| Do::Judge(id, f)),
            None if mine => self.deeds(id, c),
            None => Vec::new(),
        };
        Some(Card {
            icon: kind_key,
            name: self.name(c),
            kind: kind,
            level: self.count("card.level", c.level),
            growth: match () {
                _ if !mine => -1,
                _ if c.level >= 10 => 1000,
                _ => thousandths(c.life.xp, next),
            },
            // The text under the key has a hole in it.
            level_tip: Tip { title: self.count("card.level", c.level), ..self.tip("card.level") },
            kind_tip,
            enemy: !mine && captive.is_none(),
            health: c.body.health.max(0) * 1000 / c.body.full.max(1),
            health_text: format!("{}/{}", c.body.health.max(0), c.body.full),
            statuses: self.signs(c),
            doing: match self.thought(id, c) {
                thought if thought.is_empty() => self.doing(id, c),
                thought => format!("{}. \"{thought}\"", self.doing(id, c)),
            },
            mood: feels.then(|| {
                let word = match c.life.mood {
                    0..200 => "furious",
                    200..450 => "sour",
                    450..800 => "content",
                    _ => "proud",
                };
                (format!("ui.{word}"), self.text(&format!("mood.{word}")), i32::from(c.life.mood))
            }),
            mood_tip: self.tip("card.mood"),
            reasons: if feels { self.reasons(c) } else { Vec::new() },
            needs: if feels { self.needs(c, row) } else { Vec::new() },
            warn,
            attacks_title: self.text("card.attacks"),
            attacks: if row.worker {
                Vec::new()
            } else {
                row.attacks.iter().filter(|a| !a.label.is_empty()).map(|a| self.attack(c, a)).collect()
            },
            buttons,
            close: (self.desk.chosen == Some(id)).then(|| small("ui.close", Some(Do::Close), false, Tip::new("", self.text("hud.close")))),
        })
    }

    fn deeds(&self, id: CreatureId, c: &Creature) -> Vec<Choice<Do>> {
        let mut all = vec![small("room.GuardPost", Some(Do::Find(id)), false, self.tip("card.find"))];
        // Looked through by the other person of my dungeon: it may be taken away from them, nothing else.
        let theirs = c.driver == Driver::Player && self.game.mine().magic.looks(id) != Some(self.game.person);
        if theirs {
            all.push(small("ui.hand", Some(Do::Pick(id)), false, self.tip("card.pick")));
        }
        if matches!(c.driver, Driver::Hand | Driver::Player) {
            return all;
        }
        all.push(small("ui.hand", Some(Do::Pick(id)), false, self.tip("card.pick")));
        if self.game.mine().knows(Goods::Spell(SpellKind::Possess)) {
            let mut tip = Tip::new(self.text("card.eyes"), self.text("spell.Possess.about"));
            let mana = self.game.rules.spell(SpellKind::Possess).mana;
            let dry = self.game.mine().magic.mana < mana * 10;
            tip.foot = format!("{}. {}", self.count("hud.price.mana", mana), self.count("hud.key", "P"));
            if dry {
                tip.warn = self.text("why.NoMana");
            }
            all.push(Choice { off: dry, ..small("spell.Possess", Some(Do::Eyes(id)), false, tip) });
        }
        all.push(small("status.Scolded", Some(Do::Scold(id)), c.body.has(Status::Scolded), self.tip("card.scold")));
        all
    }

    /// In the hand or under the eyes of the other person of my dungeon: their name says so. None for what I hold myself.
    fn partners_grip(&self, id: CreatureId, c: &Creature) -> Option<String> {
        let game = self.game;
        let partner = if game.person == 0 { 1 } else { 0 };
        let magic = &game.mine().magic;
        let key = match c.driver {
            Driver::Hand
                if magic.hand_of(partner).contains(&id) || magic.falling_of(partner).iter().any(|f| f.who == id) =>
            {
                "plan.hand.other"
            }
            Driver::Player if magic.looks(id) == Some(partner) => "plan.player.other",
            _ => return None,
        };
        let name = crate::log::person_name(game, c.keeper, partner).unwrap_or_else(|| self.text("plan.partner"));
        Some(self.with(key, &[("name", &name)]))
    }

    /// Effects on it, each once.
    fn signs(&self, c: &Creature) -> Vec<(String, Tip)> {
        let mut all: Vec<Status> = c.body.effects.iter().map(|e| e.status).collect();
        all.sort_unstable();
        all.dedup();
        // A pupil shows first that it costs gold: nobody finds a leak in the purse by himself.
        let pupil = c.keeper == self.game.me && c.captive.is_none() && c.life.lessons > c.level;
        let lessons = pupil.then(|| {
            let (n, gold) = (c.life.lessons.to_string(), self.game.rules.base.master_cost.to_string());
            let about = self.with("card.lessons.about", &[("n", &n), ("gold", &gold)]);
            ("news.Lessons".to_owned(), Tip::new(self.text("card.lessons"), about))
        });
        let others = all.into_iter().map(|s| {
            let key = ug_text::key("status", s);
            let about = format!("{key}.about");
            let about = if ug_text::knows(&about) { self.text(&about) } else { String::new() };
            (key.clone(), Tip::new(self.text(&key), about))
        });
        lessons.into_iter().chain(others).collect()
    }

    fn doing(&self, id: CreatureId, c: &Creature) -> String {
        if let Some(words) = self.partners_grip(id, c) {
            return words;
        }
        let key = match c.driver {
            Driver::Captive => return c.captive.map_or(String::new(), |p| self.key("plan", p.fate)),
            Driver::Hand => "plan.hand",
            Driver::Player => "plan.player",
            Driver::Down if c.keeper == self.game.me => "plan.down",
            Driver::Down => "plan.down.foe",
            Driver::Fight if c.fight.flees_until > self.game.sim.tick => "plan.flee",
            Driver::Fight => "plan.fight",
            Driver::Raid if c.raid.going_home => "plan.raid.home",
            Driver::Raid if c.raid.vault.is_some() => "plan.raid.gold",
            Driver::Raid => "plan.raid",
            Driver::Life if c.life.plan == Plan::Sleep && !c.life.there => "plan.FindBed",
            Driver::Life => return c.life.whim.map_or_else(|| self.key("plan", c.life.plan), |whim| self.key("whim", whim)),
            Driver::Work => match c.work.task {
                None => "work.none",
                Some(Task::Dig(_)) => "work.Dig",
                Some(Task::Mine(_)) => "work.Mine",
                Some(Task::Claim(_)) => "work.Claim",
                Some(Task::Fortify(_)) => "work.Fortify",
                Some(Task::Haul(_)) => "work.Haul",
                Some(Task::Install(_)) => "work.Install",
                Some(Task::Drag(_)) => "work.Drag",
                Some(Task::Bank) => "work.Bank",
            },
        };
        self.text(key)
    }

    /// The strongest first, at most four.
    fn reasons(&self, c: &Creature) -> Vec<Line> {
        let mut sums: Vec<(Reason, i32)> = Vec::new();
        for (reason, by, until) in &c.life.reasons {
            if *until < self.game.sim.tick {
                continue;
            }
            match sums.iter_mut().find(|s| s.0 == *reason) {
                Some(s) => s.1 += i32::from(*by),
                None => sums.push((*reason, i32::from(*by))),
            }
        }
        sums.retain(|s| s.1 != 0);
        sums.sort_by_key(|s| -s.1.abs());
        let line = |text: String, right: String, ink: Ink| Line { icon: String::new(), text, right, ink, tip: Tip::default() };
        if sums.is_empty() {
            return vec![line(self.text("mood.none"), String::new(), skin::SAND)];
        }
        let ink = |by: i32| if by < 0 { skin::BAD } else { skin::GOOD };
        // Mood goes to a thousand; tenths of that are easier to read.
        let tens = |by: i32| if by.abs() < 10 { by.signum() } else { by / 10 };
        sums.iter().take(4).map(|(r, by)| line(self.key("mood", r), format!("{:+}", tens(*by)), ink(*by))).collect()
    }
    fn needs(&self, c: &Creature, row: &KindRow) -> Vec<Need> {
        let l = &c.life;
        [
            ("ui.hungry", "card.hunger", l.hunger, row.eats > 0),
            ("ui.tired", "card.tired", l.tired, row.sleeps > 0),
            ("ui.bored", "card.bored", l.bored, true),
        ]
        .into_iter()
        .filter(|n| n.3)
        .map(|(icon, key, share, _)| Need {
            icon: icon.into(),
            share: share.into(),
            tip: Tip::new(self.text(key), format!("{}%", share / 10)),
        })
        .collect()
    }
    fn attack(&self, c: &Creature, a: &AttackRow) -> Line {
        let rules = &self.game.rules;
        let ready = c.level >= a.level;
        let harm = rules.grown(c.kind, rules.kind(c.kind).harm, c.level) * a.power / 100 * a.hits.len().max(1) as i32;
        let icon = match (a.status, a.element, a.kind) {
            (Some(s), ..) => ug_text::key("status", s),
            (_, Element::Fire, _) => "status.Burn".into(),
            (_, Element::Poison, _) => "status.Poison".into(),
            (_, Element::Cold, _) => "spell.Frost".into(),
            (_, _, AttackKind::Projectile) => "trap.Dart".into(),
            _ => "ui.fight".into(),
        };
        let from = self.count("card.attack.level", a.level);
        let named = format!("attack.{}", a.label);
        let name = if ug_text::knows(&named) { self.text(&named) } else { a.label.clone() };
        let about = a.status.map_or(String::new(), |s| self.key("status", s));
        Line {
            icon,
            text: name.clone(),
            right: match harm.abs() {
                _ if !ready => from.clone(),
                0 => String::new(),
                n => n.to_string(),
            },
            ink: if ready { skin::CREAM } else { skin::SEPIA },
            tip: Tip { warn: if ready { String::new() } else { from }, ..Tip::new(name, about) },
        }
    }
}
