//! What has happened, as long as it is worth telling: seals at the left, one hint at a time, the banner of a raid, and why an order
//! was refused.

use std::collections::{BTreeMap, VecDeque};
use ug_canvas::Banner;
use ug_contract::{Creature, CreatureId, Event, Goods, HEROES, KindId, News, Then, Tile, Whim};
use ug_text::{Lang, key, name, text, with};
use ug_view::Game;

#[derive(Clone, Debug)]
pub(crate) struct Item {
    pub nr: u32,
    /// Of the same sort only the newest stays.
    sort: String,
    pub icon: String,
    pub text: String,
    pub urgent: bool,
    pub at: Option<Tile>,
    pub who: Option<CreatureId>,
    pub born: f32,
    pub read: bool,
}
#[derive(Clone, Debug)]
pub(crate) struct Said {
    /// In ug-text; empty for a refusal.
    pub key: String,
    pub text: String,
    pub born: f32,
}
#[derive(Default)]
pub(crate) struct Log {
    /// The newest first.
    pub items: Vec<Item>,
    count: u32,
    pub notes: VecDeque<Said>,
    pub banner: Option<(Banner, f32)>,
    pub refused: Option<Said>,
    /// Creatures as they were: whoever dies is out of the table before we hear of it.
    known: BTreeMap<CreatureId, (KindId, u32)>,
}
/// Seconds a message is open, stays as a seal, a hint stays, a banner hangs, a refusal is shown.
pub(crate) const OPEN: f32 = 9.0;
const SEAL: f32 = 75.0;
pub(crate) const HANGS: f32 = 5.0;
const REFUSED: f32 = 1.8;

impl Log {
    /// Remembers who there is.
    pub fn look(&mut self, game: &Game) {
        if self.known.len() > 600 {
            self.known.retain(|id, _| game.sim.creatures.get(*id).is_some());
        }
        for (id, c) in game.sim.creatures.iter() {
            self.known.insert(id, (c.kind, c.seed));
        }
    }
    fn who(&self, game: &Game, id: CreatureId, lang: Lang) -> (String, String, String) {
        let now = game.sim.creatures.get(id).map(|c: &Creature| (c.kind, c.seed));
        let Some((kind, seed)) = now.or(self.known.get(&id).copied()) else {
            return (text(lang, "card.hero"), String::new(), "status.Unseen".into());
        };
        let row = &game.rules.kind(kind).id;
        (name(row, seed, lang), text(lang, &format!("kind.{row}")), format!("kind.{row}"))
    }
    fn tell(&mut self, now: f32, sort: &str, icon: String, text: String, urgent: bool, at: Option<Tile>, who: Option<CreatureId>) {
        self.items.retain(|i| i.sort != sort);
        self.count += 1;
        let item = Item { nr: self.count, sort: sort.into(), icon, text, urgent, at, who, born: now, read: false };
        self.items.insert(0, item);
        self.items.truncate(12);
    }
    pub fn note(&mut self, now: f32, key: &str, lang: Lang) {
        if self.notes.iter().any(|n| n.key == key) {
            return;
        }
        self.notes.push_back(Said { key: key.into(), text: text(lang, key), born: now });
    }
    /// The next hint begins its time when it is shown.
    pub fn next_note(&mut self) {
        self.notes.pop_front();
        if let Some(n) = self.notes.front_mut() {
            n.born = f32::NEG_INFINITY;
        }
    }
    /// Nobody needs to be told how to do what is done.
    pub fn forget(&mut self, tasks: &[(String, bool)]) {
        let first = self.notes.front().map(|n| n.key.clone());
        let done = |hint: &str| {
            let task = hint.strip_prefix("hint.").unwrap_or(hint);
            // The others come only when it is done.
            let how = ["dig", "vault", "den", "larder", "gate", "study"].contains(&task);
            how && tasks.iter().any(|(key, done)| *done && key.strip_prefix("task.") == Some(task))
        };
        self.notes.retain(|n| !done(&n.key));
        if let Some(n) = self.notes.front_mut().filter(|n| Some(&n.key) != first.as_ref()) {
            n.born = f32::NEG_INFINITY;
        }
    }
    /// Lets go of what is old. True if something has changed.
    pub fn age(&mut self, now: f32) -> bool {
        let before = (self.items.len(), self.notes.len(), self.banner.is_some(), self.refused.is_some());
        self.items.retain(|i| now - i.born < if i.urgent { SEAL * 1.5 } else { SEAL });
        let waits = self.notes.len() > 1;
        if let Some(n) = self.notes.front_mut() {
            if n.born == f32::NEG_INFINITY {
                n.born = now;
            }
            // Time to read it twice; once, when the next one waits.
            let long = 12.0 + n.text.chars().count() as f32 / 7.0;
            if now - n.born > if waits { long / 2.0 } else { long } {
                self.next_note();
            }
        }
        self.banner.take_if(|b| now - b.1 > HANGS);
        self.refused.take_if(|r| now - r.born > REFUSED);
        before != (self.items.len(), self.notes.len(), self.banner.is_some(), self.refused.is_some())
    }

    /// True if there was something for us.
    pub fn hear(&mut self, game: &Game, lang: Lang, now: f32) -> bool {
        let mut heard = false;
        for e in &game.events {
            heard |= self.event(game, lang, now, e);
        }
        heard
    }
    fn event(&mut self, game: &Game, lang: Lang, now: f32, e: &Event) -> bool {
        let (w, me) = (&game.sim, game.me);
        let person = |log: &Log, id: CreatureId| log.who(game, id, lang);
        // What is said of one creature, with its face.
        let one = |log: &mut Log, sort: &str, id: CreatureId, urgent: bool, more: &[(&str, &str)]| {
            let (name, kind, icon) = person(log, id);
            let mut put = vec![("name", name.as_str()), ("kind", kind.as_str())];
            put.extend_from_slice(more);
            let line = with(lang, &format!("news.{sort}"), &put);
            let at = w.creatures.get(id).map(Creature::tile);
            log.tell(now, sort, icon, line, urgent, at, Some(id));
        };
        match *e {
            Event::Alarm(k, at, news) if k == me => {
                use News::*;
                let urgent = matches!(news, UnderAttack | CoreUnderAttack | HeroesCome | WallBroken | BreakOut);
                let key = key("news", news);
                self.tell(now, &key, key.clone(), text(lang, &key), urgent, Some(at), None);
            }
            Event::Say(row) => {
                let said = |t: &Then| if let Then::Say(k) = t { Some(k.clone()) } else { None };
                let keys: Vec<String> =
                    w.story.rows.get(usize::from(row)).map(|r| r.then.iter().filter_map(said).collect()).unwrap_or_default();
                for key in keys {
                    self.note(now, &key, lang);
                }
            }
            Event::WaveComes { wave, size, .. } => {
                let n = wave.to_string();
                let known = (w.town.knowledge / 10).min(100);
                let size_line =
                    if size == 1 { text(lang, "news.wave.one") } else { with(lang, "news.wave.size", &[("n", &size.to_string())]) };
                let knows = match known {
                    0 => text(lang, "news.wave.knows0"),
                    _ => with(lang, "news.wave.knows", &[("n", &known.to_string())]),
                };
                let banner = Banner { title: with(lang, "news.wave", &[("n", &n)]), lines: vec![size_line, knows], icon: "ui.wave".into() };
                self.banner = Some((banner, now));
            }
            Event::Escaped(id, 0) => one(self, "EscapedNone", id, false, &[]),
            Event::Escaped(id, tiles) => one(self, "Escaped", id, true, &[("n", &tiles.to_string())]),
            Event::Came(id, k) if k == me => {
                if w.creatures.get(id).is_none_or(|c| game.rules.kind(c.kind).worker) {
                    return false;
                }
                one(self, "Came", id, false, &[]);
            }
            Event::Left(id, k) if k == me => one(self, "Left", id, false, &[]),
            Event::LevelUp(id) => match w.creatures.get(id) {
                Some(c) if c.keeper == me && c.captive.is_none() => one(self, "LevelUp", id, false, &[("n", &c.level.to_string())]),
                _ => return false,
            },
            Event::Died { who, keeper, at, .. } if keeper == me => {
                one(self, "Died", who, false, &[]);
                if let Some(i) = self.items.first_mut() {
                    i.at = Some(at.tile());
                }
            }
            Event::Jailed(id, k) if k == me => one(self, "Jailed", id, false, &[]),
            Event::Withered { who, at, rises, .. } if game.sees(at.tile()) => {
                let (_, _, icon) = person(self, who);
                let sort = if rises { "news.Withered" } else { "news.WitheredOnly" };
                self.tell(now, sort, icon, text(lang, sort), false, Some(at.tile()), None);
            }
            Event::Turned(id, k) if k == me => one(self, "Turned", id, false, &[]),
            Event::BrokeOut(id, k) if k == me => one(self, "BrokeOut", id, true, &[]),
            Event::Learned(k, what) if k == me => {
                let (icon, what) = goods(what, lang);
                self.tell(now, "Learned", icon, with(lang, "news.Learned", &[("what", &what)]), false, None, None);
            }
            Event::Payday(k, paid, owed) if k == me && paid + owed > 0 => {
                let key = if owed > 0 { "news.PaydayOwed" } else { "news.Payday" };
                let line = with(lang, key, &[("n", &paid.to_string()), ("owed", &owed.to_string())]);
                self.tell(now, "Payday", if owed > 0 { "news.Unpaid" } else { "ui.payday" }.into(), line, owed > 0, None, None);
            }
            Event::DoorBroken(at) if w.map[at].owner == me => {
                self.tell(now, "DoorBroken", "door.Wood".into(), text(lang, "news.DoorBroken"), true, Some(at), None);
            }
            Event::Refused(k, why) if k == me => self.refused = Some(Said { key: String::new(), text: text(lang, &key("why", why)), born: now }),
            Event::Whim { who, what, whom } => {
                use Whim::*;
                let ours = w.creatures.get(who).is_some_and(|c| c.keeper == me);
                let seen = w.creatures.get(who).is_some_and(|c| c.keeper == HEROES && game.sees(c.tile()));
                let tells = matches!(what, Warn | Pinch | Catch | Quarrel) && ours || matches!(what, Astray | Rescue | Scout | Retreat | DigPast) && seen;
                if !tells {
                    return false;
                }
                let other = whom.map_or_else(String::new, |o| person(self, o).0);
                one(self, &format!("{what:?}"), who, matches!(what, Warn | Scout), &[("other", &other)]);
            }
            _ => return false,
        }
        true
    }
    /// Whether saving worked, and the like.
    pub fn notice(&mut self, now: f32, key: &str, lang: Lang) {
        let icon = if key.ends_with("failed") { "ui.close" } else { "ui.done" };
        self.tell(now, "notice", icon.into(), text(lang, key), false, None, None);
    }
}

/// Icon and name.
pub(crate) fn goods(what: Goods, lang: Lang) -> (String, String) {
    let key = match what {
        Goods::Room(r) => key("room", r),
        Goods::Spell(s) => key("spell", s),
        Goods::Device(ug_contract::Device::Door(d)) => key("door", d),
        Goods::Device(ug_contract::Device::Trap(t)) => key("trap", t),
    };
    let text = text(lang, &key);
    (key, text)
}
