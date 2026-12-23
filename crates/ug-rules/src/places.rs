//! Rooms, spells, doors, traps and the numbers of the household.

use ug_contract::*;

pub fn fill(r: &mut Rules) {
    // One study with two clerks makes about one point a second: all of it takes half an hour, the cells are known before the second wave.
    let room = |cost, study, per_tile| RoomRow { cost, study, per_tile };
    r.rooms = [
        (RoomKind::Core, room(0, 0, 0)),
        (RoomKind::Gate, room(0, 0, 0)),
        (RoomKind::Vault, room(40, 0, 500)),
        (RoomKind::Den, room(60, 0, 1000)),
        (RoomKind::Larder, room(80, 0, 1000)),
        (RoomKind::DrillYard, room(120, 0, 1000)),
        (RoomKind::Study, room(150, 0, 1000)),
        (RoomKind::Forge, room(150, 30, 1000)),
        (RoomKind::GuardPost, room(70, 50, 1000)),
        (RoomKind::Pool, room(90, 45, 1000)),
        (RoomKind::WebNest, room(90, 60, 1000)),
        (RoomKind::Cells, room(140, 20, 1000)),
        (RoomKind::Crypt, room(200, 120, 1000)),
        (RoomKind::Shrine, room(260, 130, 1000)),
        (RoomKind::Parlour, room(220, 60, 1000)),
    ]
    .into();

    let spell = |mana, study, wait, power, radius, lasts| SpellRow { mana, study, wait: secs(wait), power, radius, lasts: secs(lasts) };
    r.spells = [
        // Costs gold, see BaseRow::worker_cost.
        (SpellKind::CallWorker, spell(0, 0, 1, 0, 0, 0)),
        (SpellKind::Possess, spell(30, 0, 1, 0, 0, 0)),
        // Hundredths of the full health.
        (SpellKind::Mend, spell(60, 0, 2, 40, 0, 0)),
        (SpellKind::Reveal, spell(50, 40, 5, 0, 6, 0)),
        (SpellKind::Spark, spell(80, 50, 2, 45, 0, 0)),
        // Hundredths of the usual speed.
        (SpellKind::Hurry, spell(40, 60, 2, 150, 0, 30)),
        // Harm it takes.
        (SpellKind::Ward, spell(60, 75, 2, 80, 0, 30)),
        // Hundredths of the usual speed.
        (SpellKind::Frost, spell(100, 90, 10, 50, 2, 6)),
        (SpellKind::Dread, spell(120, 100, 20, 0, 3, 5)),
        (SpellKind::Firestorm, spell(200, 130, 15, 60, 2, 3)),
        (SpellKind::CaveIn, spell(200, 110, 15, 0, 1, 0)),
    ]
    .into();

    let device = |cost, craft, study, health, power, shots, wait, radius| DeviceRow {
        cost,
        craft,
        study,
        health,
        power,
        shots,
        wait: wait * HZ / 10,
        radius,
    };
    // A door is known as soon as the forge is; the forge itself has to be studied.
    r.doors = [
        (DoorKind::Wood, device(120, 40, 0, 300, 0, 0, 0, 0)),
        (DoorKind::Iron, device(300, 90, 60, 1100, 0, 0, 0, 0)),
        // Strikes back at whoever hits it.
        (DoorKind::Rune, device(500, 150, 120, 900, 12, 0, 0, 0)),
    ]
    .into();
    r.traps = [
        (TrapKind::Gong, device(80, 30, 0, 100, 0, 255, 200, 10)),
        (TrapKind::Dart, device(200, 60, 45, 100, 25, 12, 15, 4)),
        (TrapKind::Snap, device(120, 40, 40, 80, 20, 4, 60, 0)),
        (TrapKind::Gas, device(260, 80, 80, 100, 8, 6, 100, 1)),
        (TrapKind::Frost, device(260, 80, 90, 100, 6, 6, 100, 1)),
        (TrapKind::Boulder, device(500, 120, 100, 200, 150, 1, 20, 0)),
    ]
    .into();

    r.base = BaseRow {
        // A worker does 5 points a tick, 100 a second.
        earth: 400,
        wall: 4000,
        claim: 200,
        fortify: 600,
        install: 300,
        gold_in_seam: 500,
        mine_gold: 7,
        mine_gems: 3,
        core: 4000,
        core_heals: 10,
        core_gold: 3000,
        payday: secs(240),
        guest: secs(25),
        most_creatures: 24,
        hand: 6,
        mana: 20,
        mana_land: 4,
        most_mana: 6000,
        free_workers: 4,
        worker_cost: 100,
        worker_more: 50,
        // Long enough for a worker to come from the other end of the dungeon.
        down: secs(60),
        xp: 400,
        train_xp: 10,
        train_cost: 2,
        train_cap: 5,
        // The texts name these two: `room.DrillYard.about` and the news of the lessons. Level 5 to 6 comes to some 2000 gold.
        master_cost: 10,
        master_cap: 10,
        meal: secs(100),
        wither: secs(90),
        persuade: secs(75),
        break_out: secs(150),
        first_wave: secs(360),
        waves: secs(210),
    };
}
