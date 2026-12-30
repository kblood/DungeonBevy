//! What has happened, as long as it is worth telling: seals at the left, one hint at a time, the banner of a raid, and why an order
//! was refused.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use ug_canvas::{Banner, letter};
use ug_contract::{Creature, CreatureId, Event, Goods, HEROES, HZ, Keeper, KindId, News, RoomKind, Then, Tile, Whim};
use ug_text::{Lang, key, name, text, with};
use ug_view::{
    Game,
    net::{Notice, words::{NAME, Who}},
};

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
    raids: Raids,
    /// The hint about the Hollow Way was spoken, and nobody has shown yet where it is.
    gate: bool,
    /// The hint about more workers was given.
    workers: bool,
}
/// What is needed to say how a raid went.
#[derive(Default)]
struct Raids {
    /// Places in `Story::waves` of those that are over and told. `None` until the first look: what was over before is old news.
    told: Option<BTreeSet<usize>>,
    /// Thousandths the town knew when each came.
    knew: BTreeMap<u16, u16>,
    /// Who got home, and how many new tiles the town has of him.
    home: BTreeMap<CreatureId, u16>,
    /// The end of the newest raid, and from when it may hang.
    end: Option<(Banner, f32)>,
    /// A raid that has come and whose target is not yet known: the town chooses a tick after the wave comes.
    coming: Option<u16>,
}
/// The name of the person who keeps `k` at the table. None alone, and for computer keepers.
pub(crate) fn keeper_name(game: &Game, k: Keeper) -> Option<String> {
    let room = game.table.as_ref()?.room()?;
    room.seats.iter().find_map(|s| match &s.who {
        Who::Person { name, .. } if s.keeper == k => Some(drawable(name)),
        _ => None,
    })
}
/// The name of the person who sits as `person` of the dungeon of `k` at the table. None alone.
pub(crate) fn person_name(game: &Game, k: Keeper, person: u8) -> Option<String> {
    let room = game.table.as_ref()?.room()?;
    room.seats.iter().find_map(|s| match &s.who {
        Who::Person { name, .. } if s.keeper == k && s.person == person => Some(drawable(name)),
        _ => None,
    })
}
/// Whether the one who has just left has a partner still at the table in their dungeon: then the dungeon stays with them.
fn dungeon_stays(game: &Game, name: &str) -> bool {
    let Some(room) = game.room() else { return false };
    let gone = room.seats.iter().find(|s| matches!(&s.who, Who::Person { name: n, .. } if n == name));
    let Some(gone) = gone else { return false };
    room.seats.iter().any(|s| s.keeper == gone.keeper && s.person != gone.person && matches!(s.who, Who::Person { here: true, .. }))
}
/// Seconds from the end of a raid to its banner: when the level ends with it, nobody sees a banner flash by.
const PAUSE: f32 = 1.2;
/// So long the end of a raid waits for the place of another banner; then nobody asks any more.
const LATE: f32 = 12.0;
/// Seconds a message is open, stays as a seal, a hint stays, a banner hangs, a refusal is shown.
pub(crate) const OPEN: f32 = 9.0;
const SEAL: f32 = 75.0;
pub(crate) const HANGS: f32 = 5.0;
const REFUSED: f32 = 1.8;

impl Log {
    /// Remembers who there is, and sees what no event tells.
    pub fn look(&mut self, game: &Game, lang: Lang, now: f32) {
        self.ends(game, lang, now);
        self.aim(game, lang);
        self.guide(game, lang, now);
        if self.known.len() > 600 {
            self.known.retain(|id, _| game.sim.creatures.get(*id).is_some());
        }
        for (id, c) in game.sim.creatures.iter() {
            self.known.insert(id, (c.kind, c.seed));
        }
    }
    /// A raid is over when nobody of it is on his feet any more.
    fn ends(&mut self, game: &Game, lang: Lang, now: f32) {
        let w = &game.sim;
        let first = self.raids.told.is_none();
        let told = self.raids.told.get_or_insert_default();
        let up = |id: &CreatureId| w.creatures.get(*id).is_some_and(Creature::about);
        let mut newest = None;
        for (i, note) in w.story.waves.iter().enumerate().filter(|(_, n)| n.beaten) {
            if first {
                told.insert(i);
            } else if !note.members.is_empty() && !told.contains(&i) && !note.members.iter().any(up) {
                told.insert(i);
                newest = Some((i, note));
            }
        }
        let Some((i, note)) = newest.filter(|_| w.over.is_none()) else { return };
        let wave = i as u16 + 1;
        let home: Vec<u16> = note.members.iter().filter_map(|id| self.raids.home.get(id).copied()).collect();
        let (beaten, got_home) = (note.members.len() - home.len(), home.len());
        let went = match got_home {
            0 => text(lang, "news.over.none"),
            _ => with(lang, "news.over.count", &[("a", &beaten.to_string()), ("b", &got_home.to_string())]),
        };
        let knows = (w.town.knowledge / 10).min(100);
        // Without its beginning, as in a game loaded in the middle of a raid, nobody here knows who has slipped away.
        let knew = self.raids.knew.get(&wave).copied();
        let more = knew.map_or(0, |then| knows.saturating_sub(then / 10));
        let learned = match () {
            _ if more > 0 => with(lang, "news.over.more", &[("n", &knows.to_string()), ("m", &more.to_string())]),
            _ if home.iter().any(|tiles| *tiles > 0) || knew.is_none() && knows > 0 => {
                with(lang, "news.over.knows", &[("n", &knows.to_string())])
            }
            _ => text(lang, "news.over.same"),
        };
        let title = with(lang, "news.over", &[("n", &wave.to_string())]);
        let lines = if knew.is_some() { vec![went, learned] } else { vec![learned] };
        self.raids.end = Some((Banner { title, lines, icon: "ui.wave".into() }, now + PAUSE));
    }
    /// Names the target of a raid that has come, once the town has chosen it. Raids on me stay as they are.
    fn aim(&mut self, game: &Game, lang: Lang) {
        let Some(wave) = self.raids.coming else { return };
        let Some(party) = game.sim.town.parties.iter().find(|p| p.wave == wave) else { return };
        self.raids.coming = None;
        if party.against == game.me {
            return;
        }
        let Some(target) = keeper_name(game, party.against) else { return };
        if let Some((banner, _)) = self.banner.as_mut() {
            banner.title = with(lang, "news.wave.for", &[("n", &wave.to_string()), ("name", &target)]);
        }
    }
    /// Shows where the Hollow Way is once it has been spoken of, and tells beginners how to get more workers.
    fn guide(&mut self, game: &Game, lang: Lang, now: f32) {
        let (w, me) = (&game.sim, game.me);
        let gates = || w.rooms.iter().map(|(_, r)| r).filter(|r| r.kind == RoomKind::Gate);
        if gates().any(|r| r.owner == me) {
            self.gate = false;
            self.items.retain(|i| i.sort != "gate");
        } else if self.gate
            && let Some(core) = w.core(me)
        {
            let far = |t: &Tile| (i32::from(t.x) - i32::from(core.x)).pow(2) + (i32::from(t.y) - i32::from(core.y)).pow(2);
            let seen = gates().filter(|r| r.tiles.iter().any(|t| w.map[*t].seen.has(me)));
            if let Some(at) = seen.filter_map(|r| r.tiles.get(r.tiles.len() / 2).copied()).min_by_key(far) {
                self.gate = false;
                self.tell(now, "gate", "room.Gate".into(), text(lang, "news.gate"), false, Some(at), None);
            }
        }
        // Said here and not by the level: only the HUD knows whether another hint is up.
        let beginner = matches!(w.story.level.as_str(), "cellar" | "meadow") && w.tick < 8 * 60 * HZ;
        if !self.workers && beginner && self.notes.is_empty() && w.rooms_of(me, RoomKind::Vault).next().is_some() {
            let workers = w.creatures.iter().filter(|(_, c)| c.keeper == me && !c.gone && game.rules.kind(c.kind).worker).count();
            let rich = game.mine().stock.gold >= 2 * ug_magic::worker_price(w, &game.rules, me);
            if workers > usize::from(game.rules.base.free_workers) {
                self.workers = true;
            } else if rich {
                self.workers = true;
                self.note(now, "hint.moldlings", lang);
            }
        }
    }
    pub fn refuse(&mut self, now: f32, key: &str, lang: Lang) {
        self.refused = Some(Said { key: String::new(), text: text(lang, key), born: now });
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
        // One banner at a time: the end of a raid waits until the place is free.
        self.raids.end.take_if(|e| now - e.1 > LATE);
        if self.banner.is_none()
            && let Some((banner, _)) = self.raids.end.take_if(|e| now >= e.1)
        {
            self.banner = Some((banner, now));
        }
        self.banner.take_if(|b| now - b.1 > HANGS);
        self.refused.take_if(|r| now - r.born > REFUSED);
        before != (self.items.len(), self.notes.len(), self.banner.is_some(), self.refused.is_some())
    }

    /// True if there was something for us.
    pub fn hear(&mut self, game: &Game, lang: Lang, now: f32) -> bool {
        let mut heard = false;
        for news in &game.notices {
            self.table_news(game, now, news, lang);
            heard = true;
        }
        if let Some(why) = game.ended {
            let why = text(lang, &format!("net.why.{}", format!("{why:?}").to_lowercase()));
            self.tell(now, "net.ended", "ui.close".into(), with(lang, "net.ended", &[("why", &why)]), true, None, None);
            heard = true;
        }
        for e in &game.events {
            heard |= self.event(game, lang, now, e);
        }
        heard
    }
    /// Who came and went, and who holds time.
    fn table_news(&mut self, game: &Game, now: f32, news: &Notice, lang: Lang) {
        let (key, icon, name) = match news {
            Notice::Came(name) => ("net.came", "ui.creatures", name),
            Notice::Left(name) if dungeon_stays(game, name) => ("net.left.dungeon", "ui.close", name),
            Notice::Left(name) => ("net.left", "ui.close", name),
            Notice::Back(name) => ("net.back", "ui.done", name),
            Notice::Paused(name) => ("net.paused", "ui.pause", name),
            Notice::GoesOn(name) => ("net.goeson", "ui.play", name),
            // What differed is for the log file.
            Notice::Mended(_) => return self.tell(now, "net.mended", "ui.done".into(), text(lang, "net.mended"), false, None, None),
        };
        let name = drawable(name);
        // Only the newest of each person, and only the newest word about time.
        let sort = match news {
            Notice::Paused(_) | Notice::GoesOn(_) => "net.time".to_owned(),
            _ => format!("net.who.{name}"),
        };
        self.tell(now, &sort, icon.into(), with(lang, key, &[("", &name)]), false, None, None);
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
                    self.gate |= key == "hint.gate";
                    self.note(now, &key, lang);
                }
            }
            Event::WaveComes { wave, size, .. } => {
                self.raids.knew.insert(wave, w.town.knowledge);
                let n = wave.to_string();
                let known = (w.town.knowledge / 10).min(100);
                let size_line =
                    if size == 1 { text(lang, "news.wave.one") } else { with(lang, "news.wave.size", &[("n", &size.to_string())]) };
                let knows = match known {
                    0 => text(lang, "news.wave.knows0"),
                    _ => with(lang, "news.wave.knows", &[("n", &known.to_string())]),
                };
                let mut lines = vec![size_line, knows];
                // In a shared game of a goal: how many raids are still to beat.
                let goal = w.company.goal;
                if goal > 0 {
                    let beaten = w.story.waves.iter().filter(|note| note.beaten).count() as u16;
                    let left = goal.saturating_sub(beaten);
                    lines.push(with(lang, "news.goal", &[("left", &left.to_string()), ("goal", &goal.to_string())]));
                }
                let banner = Banner { title: with(lang, "news.wave", &[("n", &n)]), lines, icon: "ui.wave".into() };
                self.banner = Some((banner, now));
                self.raids.coming = Some(wave);
            }
            // Whose Ember is out: a jolly word for a foe, a sad one for a friend. Our own is told by the end of the game.
            Event::CoreLost(k) if k != me && k < HEROES => {
                let Some(who) = keeper_name(game, k) else { return false };
                let friend = w.company.friends(me, k);
                let (line, icon) = if friend { ("news.CoreLost.friend", "ui.close") } else { ("news.CoreLost.foe", "ui.done") };
                self.tell(now, &format!("CoreLost.{}", k.0), icon.into(), with(lang, line, &[("name", &who)]), friend, None, None);
            }
            Event::Escaped(id, tiles) => {
                self.raids.home.insert(id, tiles);
                match tiles {
                    0 => one(self, "EscapedNone", id, false, &[]),
                    _ => one(self, "Escaped", id, true, &[("n", &tiles.to_string())]),
                }
            }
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
            // At this moment nobody has been paid yet: they fetch it. It is bad news only when there is not enough.
            Event::Payday(k, _, owed) if k == me && owed > 0 => {
                let gold = game.mine().stock.gold;
                let short = owed > gold;
                let line = match short {
                    true => with(lang, "news.PaydayOwed", &[("owed", &owed.to_string()), ("gold", &gold.to_string())]),
                    false => with(lang, "news.Payday", &[("owed", &owed.to_string())]),
                };
                self.tell(now, "Payday", if short { "news.Unpaid" } else { "ui.payday" }.into(), line, short, None, None);
            }
            Event::DoorBroken(at) if w.map[at].owner == me => {
                self.tell(now, "DoorBroken", "door.Wood".into(), text(lang, "news.DoorBroken"), true, Some(at), None);
            }
            Event::Refused(k, person, why) if game.refuses_me(k, person) => self.refused = Some(Said { key: String::new(), text: text(lang, &key("why", why)), born: now }),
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

/// A name somebody else has typed: not too long, and only letters that can be drawn.
pub(crate) fn drawable(name: &str) -> String {
    let unknown = letter('\u{1}');
    name.chars().take(NAME).map(|c| if letter(c) == unknown { '?' } else { c }).collect()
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
