//! The computer keeper: reads what a player could see and sends orders with [`World::send`]. Writes [`KeeperState::computer`].
//!
//! Every plan is worked out anew from the map at each thought, so a cave-in, a lost worker or a refused order needs no special care;
//! what is remembered ([`Rival`]) always has a time limit.
//!
//! Owner: lane `rival`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod devices;
mod errands;
mod field;
mod house;
mod sites;
mod spells;
mod view;
mod war;

use ug_contract::*;
use view::View;

pub fn step(w: &mut World, rules: &Rules, _out: &mut Vec<Event>) {
    for nr in 0..HEROES.0 {
        let me = Keeper(nr);
        let tick = w.tick;
        let Some(state) = w.keepers.get_mut(usize::from(nr)) else { return };
        if !state.plays || state.computer.as_ref().is_none_or(|r| r.think_at > tick) {
            continue;
        }
        let Some(mut mind) = state.computer.take() else { continue };
        think(w, rules, me, &mut mind);
        w.keeper(me).computer = Some(mind);
        // A thought looks at the whole map. One in a tick is enough; whoever is due as well has his in the next one.
        break;
    }
}

fn think(w: &mut World, rules: &Rules, me: Keeper, mind: &mut Rival) {
    let first = mind.think_at == 0;
    // A slow keeper thinks every three seconds, a quick one every second.
    mind.think_at = w.tick + HZ + lack(mind) / 25 + u32::from(me.0);
    if first {
        mind.think_at = w.tick + 2 + 7 * u32::from(me.0);
        return;
    }
    // Dozing off now and then is the mistake a weak keeper makes most.
    if w.dice(Stream::Rival, me.0.into()).chance(lack(mind) / 6) {
        return;
    }
    let tick = w.tick;
    mind.bad.retain(|b| b.1 > tick);
    let Some(mut view) = View::of(w, rules, me, mind) else { return };
    house::tend(w, rules, mind, &mut view);
    house::plan(w, rules, mind, &view);
    house::hire(w, rules, mind, &mut view);
    house::study(w, rules, mind, &view);
    house::prison(w, rules, mind, &view);
    errands::gold(w, mind, &view);
    errands::ways(w, rules, mind, &view);
    devices::place(w, rules, mind, &mut view);
    war::lead(w, rules, mind, &view);
    spells::cast(w, rules, mind, &view);
}

/// What is missing to the best skill, 0 to 1000.
fn lack(mind: &Rival) -> u32 {
    1000 - u32::from(mind.skill.min(1000))
}
/// Ticks until it notices that something happens.
fn reaction(mind: &Rival) -> u32 {
    HZ / 2 + lack(mind) * 6 * HZ / 1000
}

fn note(mind: &mut Rival, tick: u32, text: impl Into<String>) {
    let text = text.into();
    // Still the same thought: no new line.
    if mind.diary.iter().rev().take(4).any(|d| d.1 == text) {
        return;
    }
    if mind.diary.len() >= 20 {
        mind.diary.remove(0);
    }
    mind.diary.push((tick, text));
}

#[cfg(test)]
mod tests;
