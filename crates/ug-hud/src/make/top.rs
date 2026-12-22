//! Above: purse, mana, creatures, payday; the town; tasks, messages and hints; and the map.

use super::{Make, clock, small, thousandths};
use crate::{clicks::Do, log::OPEN};
use ug_canvas::{Gauge, NewsList, Note, Plot, Report, Tasks, Tip, Top, Town, skin};
use ug_contract::{HEROES, HZ};
use ug_view::Tool;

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
        Top {
            gauges: vec![
                Gauge {
                    icon: "ui.gold".into(),
                    text: format!("{}/{}", self.desk.gold, stock.room_for_gold),
                    share: Some(thousandths(stock.gold, stock.room_for_gold)),
                    ink: skin::GOLD,
                    warn: full && stock.room_for_gold > 0,
                    act: None,
                    tip: Tip { warn: if full { self.text("news.NowhereForGold") } else { String::new() }, ..self.tip("hud.gold") },
                },
                Gauge {
                    icon: "ui.mana".into(),
                    text: (mine.magic.mana / 10).to_string(),
                    share: Some(thousandths(mine.magic.mana, base.most_mana.into())),
                    ink: skin::MANA,
                    warn: false,
                    act: None,
                    tip: Tip { foot: format!("{}/{}", mine.magic.mana / 10, base.most_mana / 10), ..self.tip("hud.mana") },
                },
                Gauge {
                    icon: "ui.creatures".into(),
                    text: format!("{folk}/{most}"),
                    share: None,
                    ink: skin::CREAM,
                    warn: false,
                    act: Some(Do::Tab(super::Tab::Creatures)),
                    tip: Tip {
                        foot: format!(
                            "{}. {}",
                            self.count("hud.workers", workers),
                            self.with("hud.beds", &[("n", &stock.beds_free.to_string()), ("m", &stock.meals.to_string())])
                        ),
                        ..self.tip("hud.creatures")
                    },
                },
                Gauge {
                    icon: "ui.payday".into(),
                    text: clock(payday),
                    share: None,
                    ink: skin::CREAM,
                    warn: stock.due + stock.owed > stock.gold && payday < 60 && folk > 0,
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
        let raiders =
            game.sim.creatures.iter().filter(|(_, c)| c.keeper == HEROES && c.captive.is_none() && !c.gone && game.sees(c.tile())).count();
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
            wave_tip: Tip::new(wave.clone(), about),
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
        let rows = all.iter().skip(first).take(most).map(|(key, done)| (self.text(key), *done)).collect();
        Some(Tasks { title: self.text("hud.tasks"), rows })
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
        if self.game.mine().magic.eyes.is_some() {
            return Some(Note { icon: "spell.Possess".into(), text: self.text("hud.eyes"), act: None, tip: Tip::default() });
        }
        let text = self.desk.log.notes.front()?.text.clone();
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
