//! With a servant instead of the other crates: marks are dug, floors claimed and rooms built after a moment, so that these tests
//! only look at the thinking.

use crate::*;

const ME: Keeper = Keeper(1);

fn see(w: &mut World, by: Keeper, at: Tile) {
    let near: Vec<Tile> = w.map.tiles().filter(|t| t.x.abs_diff(at.x) <= 3 && t.y.abs_diff(at.y) <= 3).collect();
    for t in near {
        w.map[t].seen.set(by, true);
    }
}

fn serve(w: &mut World, rules: &Rules, sent: &mut Vec<(Keeper, Order)>) {
    for (by, order) in w.orders() {
        sent.push((by, order));
        match order {
            Order::Mark { from, to, on } => {
                for t in w.map.tiles().filter(|t| (from.x..=to.x).contains(&t.x) && (from.y..=to.y).contains(&t.y)).collect::<Vec<_>>() {
                    if w.map[t].ground.diggable() {
                        w.map[t].marked.set(by, on);
                    }
                }
            }
            Order::Build { room, from, to } => {
                let (tiles, cost) = ug_rooms::plan(w, rules, by, room, from, to);
                if !tiles.is_empty() && w.keeper(by).spend(cost) {
                    let new = Room { kind: room, owner: by, tiles: tiles.clone(), worth: 512, spots: Vec::new(), fittings: Vec::new() };
                    let id = w.rooms.add(new);
                    tiles.iter().for_each(|t| w.map[*t].room = Some(id));
                }
            }
            _ => {}
        }
    }
    if !w.turn_of(0, 10) {
        return;
    }
    let me = Traveller { keeper: ME, fireproof: false, breaks: false };
    let core = w.core(ME).unwrap();
    let next = w.map.tiles().find(|t| w.map[*t].marked.has(ME) && w.links.beside(&w.map, me, core, *t));
    if let Some(t) = next {
        let gold = w.map[t].ground == Ground::Gold;
        let cell = &mut w.map[t];
        (cell.ground, cell.marked) = (Ground::Path, Keepers::default());
        if gold {
            w.keeper(ME).stock.gold += 600;
        }
        w.links.opened(&w.map, t);
        see(w, ME, t);
    }
    let claim = w.map.tiles().find(|t| w.map[*t].ground == Ground::Path && w.map.sides(*t).any(|s| w.map[s].owner == ME));
    if let Some(t) = claim {
        (w.map[t].ground, w.map[t].owner) = (Ground::Land, ME);
    }
}

fn run(w: &mut World, rules: &Rules, seconds: u32) -> Vec<(Keeper, Order)> {
    let mut sent = Vec::new();
    for _ in 0..secs(seconds) {
        w.begin();
        step(w, rules, &mut Vec::new());
        serve(w, rules, &mut sent);
        w.end();
    }
    sent
}

#[test]
fn a_new_keeper_builds_den_larder_and_study_and_finds_gold() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("neighbours", 7, &rules);
    let sent = run(&mut w, &rules, 240);
    let diary = &w.state(ME).computer.as_ref().unwrap().diary;
    for kind in [RoomKind::Den, RoomKind::Larder, RoomKind::Study] {
        assert!(sent.iter().any(|(by, o)| *by == ME && matches!(o, Order::Build { room, .. } if *room == kind)), "{kind:?} {diary:?}");
    }
    let mined = w.state(ME).stock.gold;
    let marked = w.map.tiles().any(|t| w.map[t].ground == Ground::Gold && w.map[t].marked.has(ME));
    assert!(marked || mined > 2500, "{mined} {diary:?}");
}

#[test]
fn it_never_uses_what_it_has_not_seen() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("neighbours", 7, &rules);
    let mut mind = Rival::default();
    let v = View::of(&w, &rules, ME, &mut mind).unwrap();
    assert!(v.foe_core.is_none() && v.gold.iter().all(|(_, t)| w.map[*t].seen.has(ME)));
    let all: Vec<Tile> = w.map.tiles().collect();
    all.into_iter().for_each(|t| w.map[t].seen.set(ME, true));
    assert_eq!(View::of(&w, &rules, ME, &mut mind).unwrap().foe_core, w.core(Keeper(0)));
}

#[test]
fn a_site_nobody_digs_is_given_up() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("neighbours", 7, &rules);
    for _ in 0..secs(260) {
        w.begin();
        step(&mut w, &rules, &mut Vec::new());
        w.end();
    }
    let mind = w.state(ME).computer.as_ref().unwrap();
    assert!(mind.projects.iter().all(|p| p.3 > secs(100)) && !mind.projects.is_empty(), "{:?}", mind.diary);
}

#[test]
fn a_strong_keeper_marches_and_a_beaten_one_goes_home() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("neighbours", 7, &rules);
    let (a, b) = (w.core(ME).unwrap(), w.core(Keeper(0)).unwrap());
    let all: Vec<Tile> = w.map.tiles().collect();
    for t in all {
        w.map[t].seen.set(ME, true);
        if t.y == b.y && t.x >= b.x.min(a.x) && t.x <= a.x.max(b.x) || t.x == a.x && t.y >= a.y.min(b.y) && t.y <= a.y.max(b.y) {
            let cell = &mut w.map[t];
            if !cell.ground.open() {
                cell.ground = Ground::Path;
            }
        }
    }
    w.links.closed();
    let kind = rules.find("gravelback").unwrap();
    let mine: Vec<CreatureId> = (0..14).map(|_| w.add_creature(&rules, Arrive { kind, level: 4, keeper: ME, at: a })).collect();
    // Later than the quiet time at the beginning.
    w.tick = secs(1000);
    let flags = |sent: &[(Keeper, Order)]| {
        sent.iter().filter_map(|(_, o)| if let Order::Flag { at } = o { Some(*at) } else { None }).collect::<Vec<_>>()
    };
    let mut sent = Vec::new();
    for _ in 0..secs(60) {
        w.begin();
        step(&mut w, &rules, &mut Vec::new());
        for (by, order) in w.orders() {
            if let Order::Flag { at } = order {
                w.keeper(by).magic.flag = at;
            }
            sent.push((by, order));
        }
        w.end();
    }
    assert!(flags(&sent).len() >= 3, "{:?}", w.state(ME).computer.as_ref().unwrap().diary);
    for id in &mine[1..] {
        w.creatures.get_mut(*id).unwrap().gone = true;
    }
    assert_eq!(flags(&run(&mut w, &rules, 20)).first(), Some(&None));
}
