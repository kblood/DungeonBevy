//! The bar below: tabs, rooms, spells, doors and traps.

use super::{Make, Tab, small, thousandths};
use crate::{clicks::Do, log::goods};
use ug_canvas::{Bar, Choice, Tip, skin};
use ug_contract::{Device, Goods, HZ, Order, RoomKind, SpellKind};
use ug_view::Tool;

impl Make<'_> {
    pub fn bar(&self) -> Bar<Do> {
        let desk = self.desk;
        let buttons: Vec<Goods> = match desk.tab {
            Tab::Rooms => RoomKind::BUILT.map(Goods::Room).to_vec(),
            Tab::Magic => SpellKind::ALL.map(Goods::Spell).to_vec(),
            Tab::Devices => Device::ALL.map(Goods::Device).to_vec(),
            Tab::Creatures | Tab::Cells => Vec::new(),
        };
        Bar {
            tabs: self.tabs(),
            buttons: buttons.into_iter().enumerate().map(|(i, g)| self.offer(i, g)).collect(),
            study: self.study(),
            crowd: (desk.tab == Tab::Creatures).then(|| self.crowd()),
            cells: (desk.tab == Tab::Cells).then(|| self.cells()),
            room: self.bar_room(),
        }
    }
    /// What the map leaves free.
    pub(super) fn bar_room(&self) -> i32 {
        self.w - 142
    }
    fn tabs(&self) -> Vec<Choice<Do>> {
        let captives = self.game.mine().jail.captives;
        Tab::ALL
            .into_iter()
            .map(|tab| {
                let (icon, key) = match tab {
                    Tab::Rooms => ("room.Den", "F1"),
                    Tab::Magic => ("ui.mana", "F2"),
                    Tab::Devices => ("trap.Snap", "F3"),
                    Tab::Creatures => ("ui.creatures", "F4"),
                    Tab::Cells => ("room.Cells", "F6"),
                };
                let word = ug_text::key("tab", tab);
                let tip = Tip { foot: self.count("hud.key", key), ..self.tip(&word) };
                Choice {
                    label: self.text(&word),
                    price: if tab == Tab::Cells && captives > 0 { captives.to_string() } else { String::new() },
                    ..small(icon, Some(Do::Tab(tab)), self.desk.tab == tab, tip)
                }
            })
            .collect()
    }
    fn topic(&self) -> Option<Goods> {
        self.ordered(|o| if let Order::Study { what } = o { Some(*what) } else { None }).or(self.game.mine().craft.topic)
    }
    fn has_room(&self, kind: RoomKind) -> bool {
        self.game.sim.rooms_of(self.game.me, kind).next().is_some()
    }
    fn studied(&self, what: Goods) -> i32 {
        thousandths(self.game.mine().craft.done(what), self.game.rules.study(what))
    }
    fn study(&self) -> Option<(String, i32)> {
        if !self.has_room(RoomKind::Study) {
            return None;
        }
        Some(match self.topic() {
            Some(what) => (self.with("hud.study", &[("what", &goods(what, self.lang).1)]), self.studied(what)),
            None => (self.text("hud.study.idle"), 0),
        })
    }

    /// The room the next task asks for.
    fn wanted(&self) -> Option<Goods> {
        let (task, _) = self.game.sim.story.tasks.iter().find(|t| !t.1)?;
        let room = match task.as_str() {
            "task.vault" => RoomKind::Vault,
            "task.den" => RoomKind::Den,
            "task.larder" => RoomKind::Larder,
            "task.study" => RoomKind::Study,
            "task.yard" => RoomKind::DrillYard,
            "task.captive" if !self.has_room(RoomKind::Cells) => RoomKind::Cells,
            _ => return None,
        };
        Some(Goods::Room(room))
    }

    /// One thing that can be built, cast or placed.
    fn offer(&self, nr: usize, what: Goods) -> Choice<Do> {
        let (rules, me, mine) = (&self.game.rules, self.game.me, self.game.mine());
        let tool = match what {
            Goods::Room(r) => Tool::Build(r),
            Goods::Spell(s) => Tool::Cast(s),
            Goods::Device(d) => Tool::Place(d),
        };
        let icon = goods(what, self.lang).0;
        let mut tip = self.tip(&icon);
        let digit = (nr + 1) % 10;
        let key = match nr {
            _ if !self.desk.tab.has_digits(self.tool) => String::new(),
            0..10 => digit.to_string(),
            _ => format!("↑{digit}"),
        };

        if !mine.knows(what) {
            let can = rules.study(what) > 0;
            let share = if can { self.studied(what) } else { 0 };
            let topic = self.topic() == Some(what);
            tip.foot = self.count("hud.unknown", share / 10);
            let room = self.has_room(RoomKind::Study);
            let more = if topic { self.text("hud.study.now") } else { self.text("hud.study.pick") };
            if room && can {
                tip.foot = format!("{} {more}", tip.foot);
            } else {
                tip.warn = self.text("hud.study.none");
            }
            let act = can.then_some(Do::Study(what));
            return Choice { icon, unknown: Some(share), topic, act, alt: act, tip, ..Choice::default() };
        }

        let (gold, mana, wait) = match what {
            Goods::Room(r) => (rules.room(r).cost, 0, 0),
            Goods::Device(d) => (rules.device(d).cost, 0, 0),
            Goods::Spell(s) => {
                let wait = mine.magic.ready.get(&s).copied().unwrap_or(0).saturating_sub(self.game.sim.tick).div_ceil(HZ);
                let gold = if s == SpellKind::CallWorker { ug_magic::worker_price(&self.game.sim, rules, me) } else { 0 };
                (gold, if gold > 0 { 0 } else { rules.spell(s).mana }, wait)
            }
        };
        let (poor, dry) = (mine.stock.gold < gold, mine.magic.mana < mana * 10);
        let price = match what {
            Goods::Room(_) => self.count("hud.price.tile", gold),
            _ if gold > 0 => self.count("hud.price.gold", gold),
            _ if mana > 0 => self.count("hud.price.mana", mana),
            _ => self.text("hud.free"),
        };
        tip.foot = if key.is_empty() { price } else { format!("{price}. {}", self.count("hud.key", &key)) };
        tip.warn = match () {
            _ if poor => self.text("why.NoGold"),
            _ if dry => self.text("why.NoMana"),
            _ if wait > 0 => self.count("hud.wait", wait),
            _ => String::new(),
        };
        Choice {
            icon,
            price: if wait > 0 { format!("{wait}s") } else { (gold + mana).to_string() },
            price_ink: if mana > 0 { skin::MANA } else { skin::GOLD },
            key,
            on: self.tool == tool,
            // Twice a second or so, until it is in hand.
            calls: self.tool != tool && self.wanted() == Some(what) && (self.now * 2.5) as u32 % 2 == 0,
            off: poor || dry || wait > 0,
            act: Some(Do::Take(tool)),
            tip,
            ..Choice::default()
        }
    }
}
