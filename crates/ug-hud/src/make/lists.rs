//! The two tabs with lists: kinds of creatures, and prisoners.

use super::{Make, small};
use crate::clicks::Do;
use ug_canvas::{Cells, Choice, Crowd, Kind, Prisoner, Tip, skin};
use ug_contract::{Captive, Creature, CreatureId, Driver, Fate, KindId, Order, Plan, RoomKind};

/// Of the counts: at work, fighting, resting, idle.
pub(crate) fn activity(c: &Creature) -> usize {
    match c.driver {
        Driver::Fight | Driver::Player => 1,
        Driver::Down => 2,
        Driver::Work if c.work.task.is_some() => 0,
        Driver::Life => match c.life.plan {
            Plan::Train | Plan::Study | Plan::Craft | Plan::Guard | Plan::Pray | Plan::Rally => 0,
            Plan::Sleep | Plan::Eat | Plan::Bathe | Plan::FindBed | Plan::FetchPay => 2,
            Plan::Idle | Plan::Wander | Plan::Leave | Plan::Whim => 3,
        },
        _ => 3,
    }
}

impl Make<'_> {
    pub(super) fn crowd(&self) -> Crowd<Do> {
        let (game, rules) = (self.game, &self.game.rules);
        let mut doing = vec![[0u32; 4]; rules.kinds.len()];
        for (_, c) in game.sim.creatures.iter().filter(|(_, c)| c.keeper == game.me && c.captive.is_none()) {
            if let Some(row) = doing.get_mut(usize::from(c.kind.0)) {
                row[activity(c)] += 1;
            }
        }
        let refused = &game.mine().stock.refused;
        let count = |i: usize| doing[i].iter().sum::<u32>();
        // Those who live here, those turned away, then whoever might come.
        let mut kinds: Vec<usize> = (0..rules.kinds.len())
            .filter(|i| count(*i) > 0 || !rules.kinds[*i].hero && !rules.kinds[*i].worker && rules.kinds[*i].common > 0)
            .collect();
        kinds.sort_by_key(|i| if count(*i) > 0 { 0 } else { 1 + u8::from(!refused.contains(&KindId(*i as u8))) });
        let rows = if self.h < 420 { 4 } else { 6 };
        kinds.truncate((((self.bar_room().min(502) - 12) / 121).max(1) * rows) as usize);
        let kinds = kinds
            .into_iter()
            .map(|i| {
                let (id, row, there) = (KindId(i as u8), &rules.kinds[i], count(i) > 0);
                let key = format!("kind.{}", row.id);
                let mut tip = self.tip(&key);
                if there {
                    let [a, b, c, d] = doing[i].map(|n| n.to_string());
                    tip.foot = self.with("list.counts", &[("a", &a), ("b", &b), ("c", &c), ("d", &d)]) + "\n" + &self.text("list.find");
                } else if row.wants.is_empty() {
                    tip.foot = self.text("list.wants.none");
                } else {
                    let wants: Vec<String> = row.wants.iter().map(|(r, n)| format!("{} ({n})", self.key("room", r))).collect();
                    tip.foot = self.with("list.wants", &[("what", &wants.join(", "))]);
                }
                let off = self
                    .ordered(|o| match o {
                        Order::Refuse { kind, on } if *kind == id => Some(*on),
                        _ => None,
                    })
                    .unwrap_or(refused.contains(&id));
                let guest = !row.worker && !row.hero && row.common > 0;
                Kind {
                    icon: key.clone(),
                    name: self.text(&key),
                    count: count(i),
                    doing: doing[i],
                    refused: guest.then_some(off),
                    find: there.then_some(Do::Next(id)),
                    grab: there.then_some(Do::Grab(id)),
                    refuse: guest.then_some(Do::Refuse(id, !off)),
                    tip,
                    refuse_tip: Tip::new(self.text(&key), self.text(if off { "list.accept.about" } else { "list.refuse.about" })),
                }
            })
            .collect();
        Crowd { kinds }
    }

    fn parlour(&self) -> bool {
        self.game.sim.rooms_of(self.game.me, RoomKind::Parlour).next().is_some()
    }
    /// Hold, wither, persuade. For all: the rule for newcomers.
    pub(super) fn fates(&self, now: Fate, act: impl Fn(Fate) -> Do) -> Vec<Choice<Do>> {
        Fate::ALL
            .into_iter()
            .map(|fate| {
                let key = ug_text::key("fate", fate);
                let mut tip = self.tip(&key);
                let barred = fate == Fate::Persuade && !self.parlour();
                if barred {
                    tip.warn = self.text("cells.noparlour");
                }
                let bar = match fate {
                    Fate::Hold => skin::SAND,
                    Fate::Wither => [168, 206, 214, 255],
                    Fate::Persuade => [236, 128, 184, 255],
                };
                Choice {
                    label: self.text(&key),
                    price_ink: bar,
                    off: barred,
                    ..small(&ug_text::key("ui", fate), Some(act(fate)), fate == now, tip)
                }
            })
            .collect()
    }
    pub(super) fn fate_of(&self, id: CreatureId, captive: &Captive) -> Fate {
        let new = self.ordered(|o| match o {
            Order::Judge { captive, fate } if *captive == id => Some(*fate),
            _ => None,
        });
        new.unwrap_or(captive.fate)
    }

    pub(super) fn cells(&self) -> Cells<Do> {
        let (game, jail) = (self.game, &self.game.mine().jail);
        let all: Vec<(CreatureId, &Creature, Captive)> =
            game.sim.creatures.iter().filter_map(|(id, c)| Some((id, c, c.captive.filter(|p| p.of == game.me)?))).collect();
        let across = if self.bar_room().min(502) - 12 >= 400 { 2 } else { 1 };
        let page = across * if self.h < 420 { 3 } else { 5 };
        let pages = all.len().div_ceil(page).max(1);
        let from = self.desk.page % pages * page;
        let rule = self.ordered(|o| if let Order::CellRule { fate } = o { Some(*fate) } else { None }).unwrap_or(jail.rule);
        let has_cells = game.sim.rooms_of(game.me, RoomKind::Cells).next().is_some();
        let [turned, withered, fled] = [jail.turned, jail.withered, jail.fled].map(|n| n.to_string());
        let total = self.with("cells.total", &[("a", &turned), ("b", &withered), ("c", &fled)]);
        let key = if all.len() == 1 { "cells.count.one" } else { "cells.count" };
        let count = self.with(key, &[("n", &all.len().to_string()), ("m", &jail.places_free.to_string())]);
        let more = (all.len() > page).then(|| Choice {
            label: self.count("cells.more", all.len() - page),
            act: Some(Do::Page),
            ..Choice::default()
        });
        Cells {
            rule: self.text("cells.rule"),
            rule_tip: self.tip("cells.rule"),
            rules: self.fates(rule, Do::Rule),
            count_tip: Tip::new(count.clone(), total),
            count,
            prisoners: all.iter().skip(from).take(page).map(|(id, c, p)| self.prisoner(*id, c, p)).collect(),
            empty: self.text(if has_cells { "cells.none" } else { "cells.noroom" }),
            more,
        }
    }
    fn prisoner(&self, id: CreatureId, c: &Creature, p: &Captive) -> Prisoner<Do> {
        let kind = format!("kind.{}", self.game.rules.kind(c.kind).id);
        let fate = self.fate_of(id, p);
        let mut done_tip = self.tip(&ug_text::key("fate", fate));
        if fate != Fate::Hold {
            done_tip.foot = self.count("cells.progress", p.done / 10);
        }
        let seen = if c.raid.seen.is_empty() { String::new() } else { self.count("card.seen", c.raid.seen.len()) };
        Prisoner {
            icon: kind.clone(),
            name: self.name(c),
            level: self.count("card.level", c.level),
            done: p.done.into(),
            nerve: p.nerve.into(),
            fates: self.fates(fate, |f| Do::Judge(id, f)),
            find: Some(Do::Find(id)),
            tip: Tip { foot: seen, ..self.tip(&kind) },
            done_tip,
            nerve_tip: Tip { foot: format!("{}%", p.nerve / 10), ..self.tip("cells.nerve") },
            chosen: self.desk.chosen == Some(id),
        }
    }
}
