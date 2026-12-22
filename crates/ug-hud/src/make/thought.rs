//! What a creature thinks: the reason for what it does, in its own words.

use super::Make;
use ug_contract::{Creature, CreatureId, Driver, HZ, KindRow, PartyMood, Plan, Rumour, secs};

impl Make<'_> {
    /// Without quotation marks; empty when there is nothing in its head.
    pub(super) fn thought(&self, id: CreatureId, c: &Creature) -> String {
        let w = &self.game.sim;
        let row = self.game.rules.kind(c.kind);
        let other = |id: Option<CreatureId>| id.and_then(|o| w.creatures.get(o)).map_or_else(|| "?".to_owned(), |o| self.name(o));
        if let Some(cell) = c.captive {
            // Who is about to break out says so, for those who look.
            return self.text(&if cell.nerve > 600 { "think.cell.nerve".into() } else { ug_text::key("think.cell", cell.fate) });
        }
        // What has just come into its head goes first. At home that is a plan of its own.
        if let Some(whim) = c.life.whim.filter(|_| c.driver == Driver::Life) {
            return self.with(&ug_text::key("think", whim), &[("other", &other(c.life.whom))]);
        }
        if let Some((whim, since)) = c.life.last_whim
            && since + secs(7) > w.tick
            && matches!(c.driver, Driver::Fight | Driver::Raid | Driver::Work)
        {
            return self.with(&ug_text::key("think", whim), &[("other", &other(c.life.whom))]);
        }
        let key = match c.driver {
            Driver::Fight if c.fight.flees_until > w.tick => "think.flee".into(),
            Driver::Fight if row.worker => return String::new(),
            Driver::Fight => "think.fight".into(),
            Driver::Down if c.keeper == self.game.me => "think.down".into(),
            Driver::Raid => return self.hero_thinks(id, c, other),
            Driver::Life => self.at_home(c, row),
            Driver::Work if row.worker => format!("think.work.{}", (w.tick / secs(20) + id.0) % 5),
            _ => return String::new(),
        };
        self.text(&key)
    }

    fn at_home(&self, c: &Creature, row: &KindRow) -> String {
        let life = &c.life;
        if life.asked.is_some_and(|a| a.0 == life.plan) {
            return "think.asked".into();
        }
        let kind = format!("think.kind.{}", row.id);
        let quip = |otherwise: &str| if ug_text::knows(&kind) { kind.clone() } else { otherwise.to_owned() };
        match life.plan {
            Plan::Sleep if c.body.share() < 60 => "think.Sleep.hurt".into(),
            Plan::Eat if life.hunger > 850 => "think.Eat.starved".into(),
            Plan::FetchPay if life.missed > 0 => "think.FetchPay.late".into(),
            Plan::Idle | Plan::Wander => match () {
                _ if row.pay > 0 && life.missed > 0 => "think.unpaid".into(),
                _ if life.mood < 300 => "think.sour".into(),
                _ if life.bed.is_none() && life.tired > 200 => "think.homeless".into(),
                _ if life.bored > 600 => "think.bored".into(),
                _ => quip("think.bored"),
            },
            Plan::Train | Plan::Study | Plan::Craft | Plan::Guard | Plan::Pray | Plan::Bathe => {
                let room = life.place.and_then(|t| self.game.sim.room_at(t)).map(|(_, r)| r.kind);
                match () {
                    _ if life.mood < 400 => "think.grumbles".into(),
                    _ if row.likes.is_some() && room == row.likes => "think.likes".into(),
                    // Now and then the mind wanders.
                    _ if (life.plan_since / HZ).is_multiple_of(3) => quip("think.likes"),
                    _ => ug_text::key("think", life.plan),
                }
            }
            plan => ug_text::key("think", plan),
        }
    }

    fn hero_thinks(&self, id: CreatureId, c: &Creature, other: impl Fn(Option<CreatureId>) -> String) -> String {
        let w = &self.game.sim;
        let party = w.town.parties.iter().find(|p| p.members.contains(&id));
        let key = match party {
            // More than the purse he came with.
            _ if u32::from(c.raid.gold) > 100 + self.game.rules.kind(c.kind).pay / 2 => "think.raid.rich",
            _ if c.raid.going_home => "think.raid.home",
            _ if c.raid.vault.is_some() => "think.raid.gold",
            Some(p) => match p.mood {
                PartyMood::Gather => "think.raid.gather",
                PartyMood::Regroup => "think.raid.regroup",
                PartyMood::Retreat => "think.raid.home",
                PartyMood::Fight => "think.fight",
                PartyMood::March if w.core(p.against).is_some_and(|core| core.far(c.tile()) < 60) => "think.raid.core",
                PartyMood::March if p.leader != Some(id) => return self.with("think.raid.follow", &[("other", &other(p.leader))]),
                PartyMood::March if p.aim.is_some_and(|a| !matches!(w.town.known.get(w.map.nr(a)), None | Some(Rumour::Unknown))) => {
                    "think.raid.map"
                }
                PartyMood::March => "think.raid.lead",
            },
            None => "think.raid.home",
        };
        self.text(key)
    }
}
