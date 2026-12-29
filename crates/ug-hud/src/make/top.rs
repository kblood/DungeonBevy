//! Above: purse, mana, creatures, payday; the town; tasks, messages and hints; and the map.

use super::{Make, clock, small, thousandths};
use crate::{
    clicks::{Do, heroes},
    log::{OPEN, drawable, goods},
};
use ug_canvas::{Gauge, Guide, NewsList, Note, Plot, Report, Tasks, Tip, Top, Town, skin};
use ug_contract::{Device, Goods, HZ, RoomKind, SpellKind};
use ug_view::{Tool, net::Who};

impl Make<'_> {
    pub fn top(&self) -> Top<Do> {
        let (game, mine) = (self.game, self.game.mine());
        let (base, stock) = (&game.rules.base, &mine.stock);
        let (mut folk, mut workers) = (0u32, 0u32);
        for (_, c) in game.sim.creatures.iter().filter(|(_, c)| c.keeper == game.me && c.captive.is_none() && !c.gone) {
            if game.rules.kind(c.kind).worker { workers += 1 } else { folk += 1 }
        }
        let most = u32::from(base.most_creatures);
        let payday = stock.next_payday.saturating_sub(game.sim.tick) / HZ;
        let owed = if stock.owed > 0 { self.count("card.owed", stock.owed) } else { String::new() };
        let full = stock.gold >= stock.room_for_gold;
        let price = ug_magic::worker_price(&game.sim, &game.rules, game.me);
        Top {
            gauges: vec![
                Gauge {
                    icon: "ui.gold".into(),
                    text: format!("{}/{}", self.desk.gold, stock.room_for_gold),
                    share: Some(thousandths(stock.gold, stock.room_for_gold)),
                    ink: skin::GOLD,
                    warn: full && stock.room_for_gold > 0,
                    slim: false,
                    act: None,
                    tip: Tip { warn: if full { self.text("news.NowhereForGold") } else { String::new() }, ..self.tip("hud.gold") },
                },
                Gauge {
                    icon: "ui.mana".into(),
                    text: (mine.magic.mana / 10).to_string(),
                    share: Some(thousandths(mine.magic.mana, base.most_mana.into())),
                    ink: skin::MANA,
                    warn: false,
                    slim: false,
                    act: None,
                    tip: Tip { foot: format!("{}/{}", mine.magic.mana / 10, base.most_mana / 10), ..self.tip("hud.mana") },
                },
                Gauge {
                    icon: "ui.creatures".into(),
                    text: format!("{folk}/{most}"),
                    share: None,
                    ink: skin::CREAM,
                    warn: false,
                    slim: false,
                    act: Some(Do::Tab(super::Tab::Creatures)),
                    tip: Tip {
                        foot: self.with("hud.beds", &[("n", &stock.beds_free.to_string()), ("m", &stock.meals.to_string())]),
                        ..self.tip("hud.creatures")
                    },
                },
                Gauge {
                    icon: format!("kind.{}", game.rules.kind(game.rules.worker()).id),
                    text: workers.to_string(),
                    share: None,
                    ink: skin::CREAM,
                    warn: false,
                    slim: true,
                    act: Some(Do::Take(Tool::Cast(SpellKind::CallWorker))),
                    tip: Tip {
                        foot: self.count("hud.price.gold", price),
                        warn: if stock.gold < price { self.text("why.NoGold") } else { String::new() },
                        ..self.tip("hud.workers")
                    },
                },
                Gauge {
                    icon: "ui.payday".into(),
                    // The arena never pays.
                    text: if stock.next_payday == u32::MAX { "-".into() } else { clock(payday) },
                    share: None,
                    ink: skin::CREAM,
                    warn: stock.due + stock.owed > stock.gold && payday < 60 && folk > 0,
                    slim: false,
                    act: None,
                    tip: Tip { warn: owed, ..Tip::new(self.text("hud.payday"), self.count("hud.payday.about", stock.due)) },
                },
            ],
        }
    }

    /// The hook of the game: what the town knows, when it comes, and what a head of ours is worth.
    pub fn town(&self) -> Town<Do> {
        let (game, town) = (self.game, &self.game.sim.town);
        let knows = (town.knowledge / 10).min(100);
        let raiders = heroes(game).len();
        let left = town.next_wave.saturating_sub(game.sim.tick) / HZ;
        let coming = town.next_wave != u32::MAX;
        let wave = match raiders {
            1 => self.text("hud.wave.one"),
            2.. => self.count("hud.wave.now", raiders),
            _ if coming => self.with("hud.wave", &[("n", &town.wave.max(1).to_string()), ("time", &clock(left))]),
            _ => self.text("hud.wave.none"),
        };
        let about = self.with("hud.wave.about", &[("n", &town.escaped.to_string()), ("m", &town.slain.to_string())]);
        let known = if knows == 0 { self.text("hud.town.knows0") } else { self.count("hud.town.knows", knows) };
        let mut knows_tip = Tip::new(known.clone(), self.text("hud.town.knows.about"));
        knows_tip.foot = self.count("hud.key", "Tab");
        Town {
            knowledge: town.knowledge.into(),
            wave_tip: Tip { foot: if raiders > 0 { self.text("hud.wave.look") } else { String::new() }, ..Tip::new(wave.clone(), about) },
            wave_act: (raiders > 0).then_some(Do::NextHero),
            wave,
            soon: raiders > 0 || coming && left < 30,
            bounty: self.text("hud.bounty"),
            bounty_share: town.bounty.into(),
            act: Some(Do::TownMap),
            on: self.town,
            knows: known,
            knows_tip,
            bounty_tip: Tip { foot: format!("{}%", (town.bounty / 10).min(100)), ..self.tip("hud.bounty") },
        }
    }

    pub fn tasks(&self) -> Option<Tasks> {
        let all = &self.game.sim.story.tasks;
        if all.iter().all(|t| t.1) {
            return None;
        }
        // The last one done stays above, so that one sees the tick.
        let first = all.iter().position(|t| !t.1).unwrap_or(0).saturating_sub(1);
        let most = if self.h < 420 { 3 } else { 5 };
        let shown = || all.iter().skip(first).take(most);
        Some(Tasks {
            title: self.text("hud.tasks"),
            rows: shown().map(|(key, done)| (self.text(key), *done)).collect(),
            tips: shown().map(|(key, _)| self.how(key)).collect(),
        })
    }

    /// How a task is done: the hint about it, for whoever has clicked it away.
    fn how(&self, task: &str) -> Tip {
        let hint = match task {
            "task.dig" => "hint.dig",
            "task.vault" => "hint.vault",
            "task.den" => "hint.den",
            "task.larder" => "hint.larder",
            "task.gate" | "task.creature" => "hint.gate",
            "task.study" => "hint.study",
            "task.captive" => "hint.cells",
            "task.rival" => "hint.rival",
            "task.yard" => "hint.train",
            "task.whisper.told" => "hint.whisper.plan",
            "task.whisper.captain" => "hint.whisper.come",
            "task.bones.first" => "hint.bones.wither",
            "task.bones.half" | "task.bones.all" => "hint.bones.order",
            "task.siege.gates" => "hint.siege.gates",
            "task.siege.marshal" => "hint.siege.marshal",
            _ => "hint.wave_soon",
        };
        Tip::new(self.text(task), self.text(hint))
    }

    /// What the tool in hand is for, whom the hand holds, or that time stands still.
    pub fn guide(&self) -> Option<Guide> {
        let (game, held) = (self.game, self.game.mine().magic.hand.len());
        let done = |key: &str| format!("{} {}", self.text(key), self.text("tool.done"));
        if self.tool == Tool::Hand
            && held == 0
            && !self.town
            && let Some(line) = self.table_line()
        {
            return Some(line);
        }
        let (icon, title, text) = match self.tool {
            Tool::Hand if held > 0 => ("ui.hand".into(), self.count("tool.holds", held), self.text("tool.holds.about")),
            Tool::Hand if self.town => ("ui.town".into(), self.text("hud.town"), self.text("hud.town.guide")),
            Tool::Hand if game.speed == 0 => ("ui.pause".into(), self.text("hud.paused"), self.text("hud.paused.about")),
            Tool::Hand => return None,
            Tool::Sell => ("ui.sell".into(), self.text("hud.sell"), done("tool.Sell")),
            Tool::Flag => ("ui.flag".into(), self.text("hud.flag"), self.text("tool.Flag")),
            Tool::Build(room) => {
                let (icon, name) = goods(Goods::Room(room), self.lang);
                let price = self.count("tool.Build", game.rules.room(room).cost);
                (icon, name, format!("{price} {}", self.text("tool.done")))
            }
            Tool::Place(device) => {
                let (icon, name) = goods(Goods::Device(device), self.lang);
                (icon, name, done(if matches!(device, Device::Door(_)) { "tool.Door" } else { "tool.Trap" }))
            }
            Tool::Cast(spell) => {
                use SpellKind::*;
                let (icon, name) = goods(Goods::Spell(spell), self.lang);
                let key = match spell {
                    CallWorker => return None,
                    Possess | Mend | Hurry | Ward => "tool.Friend",
                    Spark => "tool.Foe",
                    Firestorm | Frost | Dread => "tool.Floor",
                    CaveIn => "tool.CaveIn",
                    Reveal => "tool.Reveal",
                };
                (icon, name, done(key))
            }
        };
        let no_forge = matches!(self.tool, Tool::Place(_)) && game.sim.rooms_of(game.me, RoomKind::Forge).next().is_none();
        let warn = if no_forge { self.text("tool.noforge") } else { String::new() };
        Some(Guide { icon, title, text, warn })
    }

    /// In a shared game: who has stopped time, whom the game waits for, or that the host's world is on the way.
    fn table_line(&self) -> Option<Guide> {
        let room = self.game.room()?;
        let who = |seat: u8| match room.seats.get(usize::from(seat)).map(|s| &s.who) {
            Some(Who::Person { name, .. }) => drawable(name),
            _ => "?".into(),
        };
        let line = |icon: &str, title: &str, text: String| {
            Some(Guide { icon: icon.into(), title: self.text(title), text, warn: String::new() })
        };
        if self.game.fetching() {
            line("ui.pause", "net.fetching", self.text("net.fetching.about"))
        } else if let Some(seat) = room.paused {
            let text = format!("{} {}", self.with("net.paused", &[("", &who(seat))]), self.text("net.paused.about"));
            line("ui.pause", "hud.paused", text)
        } else if let Some(seat) = room.waits_for {
            line("ui.pause", "net.waits", self.with("net.waits.about", &[("", &who(seat))]))
        } else {
            None
        }
    }

    /// `top`: how far down the list begins.
    pub fn news(&self, top: i32) -> Option<NewsList<Do>> {
        let room = ((self.h - 130 - top) / 26).clamp(1, 8) as usize;
        let rows: Vec<Report<Do>> = (self.desk.log.items.iter().take(room).enumerate())
            .map(|(i, item)| {
                let open = self.now - item.born < OPEN && i < 3;
                Report {
                    icon: item.icon.clone(),
                    text: item.text.clone(),
                    open,
                    urgent: item.urgent && !item.read,
                    act: Some(if item.at.is_some() || item.who.is_some() { Do::Look(item.nr) } else { Do::Drop(item.nr) }),
                    alt: Some(Do::Drop(item.nr)),
                    tip: Tip::new(
                        item.text.clone(),
                        self.text(if item.at.is_some() || item.who.is_some() { "hud.look" } else { "hud.close" }),
                    ),
                }
            })
            .collect();
        (!rows.is_empty()).then_some(NewsList { rows })
    }
    pub fn note(&self) -> Option<Note<Do>> {
        if self.game.eyes().is_some() {
            return Some(Note { icon: "spell.Possess".into(), text: self.text("hud.eyes"), act: None, tip: Tip::default() });
        }
        let text = self.text(&self.desk.log.notes.front()?.key);
        Some(Note { icon: "ui.hint".into(), text, act: Some(Do::NoNote), tip: Tip::new("", self.text("hud.close")) })
    }

    pub fn plot(&self) -> Plot<Do> {
        let speed = self.game.speed;
        let tool = |icon: &str, tool: Tool, about: &str, key: &str| {
            let tip = Tip { foot: self.count("hud.key", key), ..self.tip(about) };
            small(icon, Some(Do::Take(tool)), self.tool == tool, tip)
        };
        let mut town = small("ui.town", Some(Do::TownMap), self.town, self.tip("hud.town"));
        town.tip.foot = self.count("hud.key", "Tab");
        let hand = small("ui.hand", Some(Do::Take(Tool::Hand)), self.tool == Tool::Hand, self.tip("hud.hand"));
        let speeds = [("ui.pause", 0, 0..=0), ("ui.play", 100, 1..=100), ("ui.fast", 200, 101..=200), ("ui.fastest", 300, 201..=u32::MAX)];
        Plot {
            picture: self.desk.map.clone(),
            act: Some(Do::Map),
            tip: self.tip("hud.map"),
            tools: vec![hand, tool("ui.sell", Tool::Sell, "hud.sell", "X"), tool("ui.flag", Tool::Flag, "hud.flag", "F"), town],
            speeds: speeds
                .into_iter()
                .map(|(icon, to, is)| small(icon, Some(Do::Speed(to)), is.contains(&speed), self.tip("hud.speed")))
                .collect(),
        }
    }
}
