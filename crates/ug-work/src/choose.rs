//! The nearest useful task: one search outward from the worker. Urgent tasks count as nearer, taken ones as farther.
//! All weights are steps of the way finding: 10 for a tile.

use crate::{drag, gold};
use std::{collections::BTreeMap, mem::discriminant};
use ug_contract::*;

const FRIEND: u32 = 0;
const DIG: u32 = 20;
const CAPTIVE: u32 = 60;
const INSTALL: u32 = 80;
const HAUL: u32 = 100;
const CLAIM: u32 = 120;
const MINE: u32 = 140;
const FORTIFY: u32 = 280;
/// Claim and Mine as long as hardly anybody does it: one always digs for money and one always takes land.
const LACKING: u32 = 30;
/// More for another keeper's floor: first what is nobody's.
const FOREIGN: u32 = 150;
/// For each colleague who is on it already.
const COLLEAGUE: u32 = 60;
/// What the hand did not ask for.
const NOT_ASKED: u32 = 80;
/// Round the place where the hand let it fall.
const DROPPED: u32 = 45;
/// No search goes farther than this.
const FAR: u32 = 2500;
/// No use in carrying gold to a store with less room than this.
const WORTHWHILE: u32 = 20;
/// Searches for each keeper in one tick; the others have their turn in the next.
const SEARCHES: u8 = 3;

/// Something that is not in the map itself.
#[derive(Clone, Copy)]
struct Errand {
    at: Tile,
    task: Task,
    weight: u32,
    /// Too late after that.
    until: u32,
}

/// Who does what in this tick.
pub struct Board {
    taken: BTreeMap<(Keeper, Task), u8>,
    errands: [Option<Vec<Errand>>; OWNERS],
    searches: [u8; OWNERS],
    workers: [u16; OWNERS],
}
impl Board {
    pub fn new(w: &World) -> Board {
        let mut board = Board { taken: BTreeMap::new(), errands: Default::default(), searches: [0; OWNERS], workers: [0; OWNERS] };
        for (_, c) in w.creatures.iter().filter(|(_, c)| c.driver == Driver::Work && !c.gone) {
            board.workers[usize::from(c.keeper.0)] += 1;
            if let Some(task) = c.work.task {
                *board.taken.entry((c.keeper, task)).or_default() += 1;
            }
        }
        board
    }
    pub fn may_search(&mut self, k: Keeper) -> bool {
        let n = &mut self.searches[usize::from(k.0)];
        *n = n.saturating_add(1);
        *n <= SEARCHES
    }
    pub fn take(&mut self, k: Keeper, task: Task) {
        *self.taken.entry((k, task)).or_default() += 1;
        if matches!(task, Task::Drag(_)) {
            // Free places in the cells are counted with those on their way.
            self.errands[usize::from(k.0)] = None;
        }
    }
    pub fn leave(&mut self, k: Keeper, task: Task) {
        if let Some(n) = self.taken.get_mut(&(k, task)) {
            *n = n.saturating_sub(1);
        }
    }
    fn count(&self, k: Keeper, sort: impl Fn(&Task) -> bool) -> u16 {
        self.taken.iter().filter(|((of, task), _)| *of == k && sort(task)).map(|(_, n)| u16::from(*n)).sum()
    }

    /// What the hand meant: the nearest thing to do, whatever it is.
    pub fn beside_drop(&mut self, w: &World, rules: &Rules, id: CreatureId) -> Option<Task> {
        self.find(w, rules, id, DROPPED, true)
    }
    pub fn choose(&mut self, w: &World, rules: &Rules, id: CreatureId) -> Option<Task> {
        self.find(w, rules, id, FAR, false)
    }
    fn find(&mut self, w: &World, rules: &Rules, id: CreatureId, limit: u32, only_near: bool) -> Option<Task> {
        let c = w.creatures.get(id)?;
        let k = c.keeper;
        let nr = usize::from(k.0);
        if self.errands[nr].is_none() {
            self.errands[nr] = Some(errands(w, rules, k));
        }
        let errands = self.errands[nr].as_deref().unwrap_or_default();
        let few = 1 + self.workers[nr] / 5;
        let mine = if self.count(k, |t| matches!(t, Task::Mine(_) | Task::Bank)) < few { LACKING } else { MINE };
        let claim = if self.count(k, |t| matches!(t, Task::Claim(_))) < few { LACKING } else { CLAIM };
        let store = gold::room(w, k);
        let row = rules.kind(c.kind);
        let (pace, tick) = (row.speed.max(1) as u32, w.tick);
        let digs_only = !row.worker;
        let has_hands = c.work.gold < row.carries;
        // The fuller the sack, the nearer the vault.
        let bank = 200 - 150 * u32::from(c.work.gold.min(row.carries)) / u32::from(row.carries.max(1));

        let mut best: Option<(u32, Task)> = None;
        // Weighs one more task and says what the best sum is now.
        let mut weigh = |cost: u32, weight: u32, task: Task, most: u8| -> Option<u32> {
            let on_it = if task == Task::Bank { 0 } else { self.taken.get(&(k, task)).copied().unwrap_or(0) };
            let wish = match c.work.asked {
                _ if only_near => 0,
                Some(asked) if discriminant(&asked) == discriminant(&task) => 0,
                Some(_) => weight + NOT_ASKED,
                None => weight,
            };
            let sum = cost + wish + COLLEAGUE * u32::from(on_it);
            let does = !digs_only || matches!(task, Task::Dig(_));
            if does
                && on_it < most && best.is_none_or(|b| (sum, task) < b) && !c.work.avoid.iter().any(|a| a.0 == task && a.1 > tick) {
                best = Some((sum, task));
            }
            best.map(|b| b.0)
        };
        let mut least = None;
        search(
            &w.map,
            c.traveller(rules),
            c.tile(),
            limit,
            |_| 0,
            |here, cost| {
                // Nothing farther away can win any more.
                if least.is_some_and(|sum| cost >= sum) {
                    return true;
                }
                if claimable(w, k, here) {
                    let weight = if w.map[here].owner == NOBODY { claim } else { claim + FOREIGN };
                    least = weigh(cost, weight, Task::Claim(here), 1);
                }
                for t in w.map.sides(here) {
                    let cell = &w.map[t];
                    let marked = cell.marked.has(k);
                    match cell.ground {
                        Ground::Earth | Ground::Wall if marked => least = weigh(cost, DIG, Task::Dig(t), 3),
                        Ground::Gold if marked => least = weigh(cost, mine, Task::Mine(t), 3),
                        // Gems never end, so they wait for room in the vault.
                        Ground::Gems if marked && store > 0 => least = weigh(cost, mine, Task::Mine(t), 3),
                        Ground::Earth if fortifiable(w, k, t) => least = weigh(cost, FORTIFY, Task::Fortify(t), 1),
                        _ => {}
                    }
                }
                for e in errands {
                    let fits = match e.task {
                        Task::Install(_) => e.at.touches(here),
                        Task::Haul(_) => e.at == here && has_hands && store >= WORTHWHILE,
                        _ => e.at == here,
                    };
                    if fits && tick + cost * ONE as u32 / 10 / pace < e.until {
                        least = weigh(cost, e.weight, e.task, 1);
                    }
                }
                if c.work.gold > 0 && store > 0 && !only_near && gold::takes(w, k, here) {
                    least = weigh(cost, bank, Task::Bank, u8::MAX);
                }
                false
            },
        );
        best.map(|b| b.1)
    }
}

/// Floor beside his own that this keeper's workers can make his. The same rule as in `ug-land`, which has the last word.
pub fn claimable(w: &World, k: Keeper, t: Tile) -> bool {
    let cell = &w.map[t];
    let core = || w.room_at(t).is_some_and(|(_, r)| r.kind == RoomKind::Core && w.state(r.owner).core.is_some());
    matches!(cell.ground, Ground::Path | Ground::Land | Ground::Bridge)
        && !w.company.friends(k, cell.owner)
        && cell.latch == Latch::None
        && beside_own(w, k, t)
        && !core()
}
pub fn fortifiable(w: &World, k: Keeper, t: Tile) -> bool {
    let cell = &w.map[t];
    cell.ground == Ground::Earth && !cell.marked.has(k) && beside_own(w, k, t)
}
fn beside_own(w: &World, k: Keeper, t: Tile) -> bool {
    w.map.sides(t).any(|s| w.map[s].owner == k && matches!(w.map[s].ground, Ground::Land | Ground::Bridge))
}

/// Loose gold, finished blueprints and the fallen.
fn errands(w: &World, rules: &Rules, k: Keeper) -> Vec<Errand> {
    let mut out = Vec::new();
    for (id, thing) in w.things.iter().filter(|(_, t)| !t.gone) {
        let at = thing.at.tile();
        match thing.kind {
            ThingKind::Gold(n) if n > 0 => {
                let Some(cell) = w.map.at(i32::from(at.x), i32::from(at.y)).map(|t| &w.map[t]) else { continue };
                if cell.seen.has(k) && (cell.owner == k || cell.owner == NOBODY) {
                    out.push(Errand { at, task: Task::Haul(id), weight: HAUL, until: u32::MAX });
                }
            }
            ThingKind::Blueprint { left: 0, built, .. } if built < 1000 && thing.owner == k => {
                out.push(Errand { at, task: Task::Install(id), weight: INSTALL, until: u32::MAX });
            }
            _ => {}
        }
    }
    let mut places = None;
    for (id, c) in w.creatures.iter().filter(|(_, c)| c.driver == Driver::Down && !c.gone) {
        if rules.kind(c.kind).has(Trick::OnlyRises) {
            // A heap of bones puts itself together.
            continue;
        }
        let at = c.tile();
        let friend = c.keeper == k;
        let wanted = if friend {
            !drag::at_rest(w, c)
        } else {
            let lies_free = w.foes(c.keeper, k) && w.map[at].owner == k && !in_cells(w, k, at);
            lies_free && *places.get_or_insert_with(|| drag::places_left(w, k)) > 0
        };
        if wanted && !danger(w, rules, k, c.walk.at) {
            let until = if c.body.dies_at == 0 { u32::MAX } else { c.body.dies_at };
            out.push(Errand { at, task: Task::Drag(id), weight: if friend { FRIEND } else { CAPTIVE }, until });
        }
    }
    out
}
fn in_cells(w: &World, k: Keeper, t: Tile) -> bool {
    w.room_at(t).is_some_and(|(_, r)| r.owner == k && r.kind == RoomKind::Cells)
}
/// Nobody fetches the fallen out of a fight.
fn danger(w: &World, rules: &Rules, k: Keeper, at: Pos) -> bool {
    let foe = |c: &Creature| c.about() && w.foes(c.keeper, k) && !rules.kind(c.kind).worker;
    w.crowd.near(at, 4 * ONE).any(|(id, _)| w.creatures.get(id).is_some_and(foe))
}
