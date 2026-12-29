//! Workers in small drawn worlds. The neighbours' part (walking, soil) is played by a few lines here, so that only this crate is tested.

use super::*;

const ME: Keeper = Keeper(0);

struct Game {
    w: World,
    rules: Rules,
    events: Vec<Event>,
}
impl Game {
    fn new(rows: &[&str]) -> Game {
        let mut w = testing::draw(rows);
        w.keepers[0].stock.room_for_gold = 1000;
        Game { w, rules: ug_rules::rules(), events: Vec::new() }
    }
    fn add(&mut self, kind: &str, keeper: Keeper, x: u8, y: u8) -> CreatureId {
        let kind = self.rules.find(kind).unwrap();
        self.w.add_creature(&self.rules, Arrive { kind, level: 1, keeper, at: Tile::new(x, y) })
    }
    fn core(&mut self, x: u8, y: u8) {
        self.w.keepers[0].core = Some(self.w.add_thing(ThingKind::Core { health: 100 }, Tile::new(x, y).middle(), ME));
    }
    fn mark(&mut self, x: u8, y: u8) {
        self.w.map[Tile::new(x, y)].marked.set(ME, true);
    }
    fn c(&mut self, id: CreatureId) -> &mut Creature {
        self.w.creatures.get_mut(id).unwrap()
    }
    fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.w.begin();
            step(&mut self.w, &self.rules, &mut self.events);
            self.walk();
            self.soil();
            self.w.end();
        }
    }
    fn walk(&mut self) {
        let w = &mut self.w;
        for id in w.creatures.ids() {
            let c = w.creatures.get_mut(id).unwrap();
            c.walk.was = c.walk.at;
            let (at, who) = (c.tile(), c.traveller(&self.rules));
            let Some(goal) = c.walk.goal.filter(|_| c.about() && c.walk.state == Going::Walking) else { continue };
            let way = match goal {
                Goal::To(t) => way_to(&w.map, &w.links, who, at, t),
                Goal::Beside(t) => way_beside(&w.map, &w.links, who, at, t),
                Goal::Near(..) => None,
            };
            let c = w.creatures.get_mut(id).unwrap();
            match way {
                None => c.walk.state = Going::NoWay,
                Some(way) => match way.tiles.get(1) {
                    None if c.walk.at == at.middle() => c.walk.state = Going::There,
                    next => c.walk.at = c.walk.at.toward(next.unwrap_or(&at).middle(), 64),
                },
            }
            let (at, drags) = (c.walk.at, c.work.drags);
            if let Some(b) = drags.and_then(|b| w.creatures.get_mut(b)) {
                b.walk.at = at;
            }
        }
    }
    fn soil(&mut self) {
        let base = self.rules.base;
        for ask in std::mem::take(&mut self.w.asks.land) {
            let cells = &mut self.w.map;
            match ask {
                LandAsk::Dig { at, points, .. } => {
                    cells[at].hard = cells[at].hard.saturating_sub(points);
                    if cells[at].hard == 0 {
                        self.open(at);
                    }
                }
                LandAsk::Mined { at, gold, .. } if cells[at].ground == Ground::Gold => {
                    cells[at].left -= gold;
                    if cells[at].left == 0 {
                        self.open(at);
                    }
                }
                LandAsk::Claim { at, by, points } => {
                    cells[at].done += points;
                    if cells[at].done >= base.claim {
                        cells[at] = Cell { ground: Ground::Land, owner: by, seen: cells[at].seen, ..Cell::default() };
                    }
                }
                LandAsk::Fortify { at, by, points } => {
                    cells[at].done += points;
                    if cells[at].done >= base.fortify {
                        (cells[at].ground, cells[at].owner) = (Ground::Wall, by);
                    }
                }
                _ => {}
            }
        }
    }
    fn open(&mut self, at: Tile) {
        self.w.map[at] = Cell { ground: Ground::Path, seen: self.w.map[at].seen, ..Cell::default() };
        self.w.links.opened(&self.w.map, at);
    }
}

#[test]
fn a_marked_tunnel_is_dug_claimed_and_made_strong_and_the_unreachable_does_no_harm() {
    let mut g = Game::new(&["RRRRRRRRRR", "R,,,####RR", "R,,,RRRRR#", "RRRRRRRRRR"]);
    for x in 1..3 {
        g.add("moldling", ME, x, 1);
    }
    (4..7).for_each(|x| g.mark(x, 1));
    g.mark(9, 2);
    g.run(secs(60));
    let ground: Vec<_> = (4..8).map(|x| (g.w.map[Tile::new(x, 1)].ground, g.w.map[Tile::new(x, 1)].owner)).collect();
    assert_eq!(ground, [(Ground::Land, ME), (Ground::Land, ME), (Ground::Land, ME), (Ground::Wall, ME)]);
    assert!(g.events.iter().any(|e| matches!(e, Event::Stroke { act: Act::Dig, .. })));
}

#[test]
fn at_most_three_dig_one_tile() {
    let mut g = Game::new(&["RRRRRRR", "R,,,,,R", "R,,,,,R", "RRR#RRR"]);
    let all: Vec<_> = (0..6).map(|i| g.add("moldling", ME, 1 + i % 5, 1)).collect();
    g.mark(3, 3);
    g.w.map[Tile::new(3, 3)].hard = 60_000;
    let mut most = 0;
    for _ in 0..200 {
        g.run(1);
        most = most.max(all.iter().filter(|id| matches!(g.w.creatures.get(**id).unwrap().work.task, Some(Task::Dig(_)))).count());
    }
    assert_eq!(most, 3);
}

#[test]
fn gold_is_mined_and_banked_and_what_does_not_fit_stays_on_the_floor() {
    let mut g = Game::new(&["RRRRRRRR", "R,,,,,$R", "R,,,,,RR", "R,,,,,RR", "RRRRRRRR"]);
    g.core(2, 2);
    g.w.keepers[0].stock.room_for_gold = 400;
    g.mark(6, 1);
    g.add("moldling", ME, 5, 1);
    g.add("moldling", ME, 4, 1);
    g.run(secs(120));
    let floor: u32 = g.w.things.iter().map(|(_, t)| if let ThingKind::Gold(n) = t.kind { u32::from(n) } else { 0 }).sum();
    let sacks: u32 = g.w.creatures.iter().map(|(_, c)| u32::from(c.work.gold)).sum();
    assert_eq!(g.w.map[Tile::new(6, 1)].ground, Ground::Land);
    assert_eq!((g.w.keepers[0].stock.gold, floor + sacks), (400, 100));
    let banked: u32 = g.events.iter().map(|e| if let Event::GoldBanked(_, n, _) = e { u32::from(*n) } else { 0 }).sum();
    assert_eq!(banked, 400);
    // Room again: the rest is fetched.
    g.w.keepers[0].stock.room_for_gold = 1000;
    g.run(secs(60));
    assert_eq!(g.w.keepers[0].stock.gold, 500);
}

#[test]
fn a_blueprint_is_set_up() {
    let mut g = Game::new(&["RRRRRR", "R,,,,R", "RRRRRR"]);
    let kind = ThingKind::Blueprint { what: Device::Door(DoorKind::Wood), left: 0, built: 0 };
    let print = g.w.add_thing(kind, Tile::new(4, 1).middle(), ME);
    g.add("moldling", ME, 1, 1);
    g.run(secs(15));
    assert!(matches!(g.w.things.get(print).unwrap().kind, ThingKind::Blueprint { built: 1000, .. }));
}

#[test]
fn the_beaten_are_carried_friends_home_enemies_to_free_cells_only() {
    let mut g = Game::new(&["RRRRRRRRRR", "R,,,,,,,,R", "R,,,,,,,,R", "R,,,,,,,,R", "RRRRRRRRRR"]);
    g.core(2, 2);
    let place = Tile::new(8, 1);
    let cells = Room { kind: RoomKind::Cells, owner: ME, tiles: vec![place], worth: 1024, spots: vec![place], fittings: vec![] };
    let room = g.w.rooms.add(cells);
    g.w.map[place].room = Some(room);
    let friend = g.add("goblin", ME, 6, 3);
    let foes = [g.add("levyman", HEROES, 5, 1), g.add("levyman", HEROES, 5, 3)];
    for id in [friend, foes[0], foes[1]] {
        g.c(id).give(Driver::Down);
    }
    for x in 3..6 {
        g.add("moldling", ME, x, 2);
    }
    g.run(secs(40));
    let t = g.c(friend).tile();
    assert!(t.x.abs_diff(2) <= 1 && t.y.abs_diff(2) <= 1, "{t:?}");
    let in_cells = foes.iter().filter(|id| g.w.creatures.get(**id).unwrap().tile() == place).count();
    assert_eq!(in_cells, 1);
    assert!(g.w.creatures.iter().all(|(_, c)| c.work.drags.is_none()));
}

#[test]
fn whoever_is_chased_or_beaten_frees_its_task_and_its_gold() {
    let mut g = Game::new(&["RRRRR", "R,,#R", "RRRRR"]);
    let (one, two) = (g.add("moldling", ME, 1, 1), g.add("moldling", ME, 2, 1));
    g.mark(3, 1);
    g.w.map[Tile::new(3, 1)].hard = 60_000;
    g.run(40);
    g.c(one).work.gold = 70;
    g.c(one).give(Driver::Down);
    g.c(two).give(Driver::Fight);
    g.run(1);
    assert!([one, two].iter().all(|id| g.w.creatures.get(*id).unwrap().work.task.is_none()));
    assert!(g.w.things.iter().any(|(_, t)| t.kind == ThingKind::Gold(70)));
    g.c(two).give(Driver::Work);
    g.run(secs(8));
    assert_eq!(g.c(two).work.task, Some(Task::Dig(Tile::new(3, 1))));
}

/// With the real neighbours: marks a square round the Ember and looks whether anybody stands about while there is work.
#[test]
fn in_a_real_game_everybody_has_something_to_do() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("meadow", 5, &rules);
    let core = w.core(ME).unwrap();
    let (from, to) = (Tile::new(core.x - 6, core.y - 6), Tile::new(core.x + 6, core.y + 6));
    w.queue.push(Command { tick: 1, by: ME, person: 0, order: Order::Mark { from, to, on: true } });
    let (mut idle, mut all, mut dug) = (0, 0, 0);
    for _ in 0..secs(60) {
        dug += ug_sim::step(&mut w, &rules).iter().filter(|e| matches!(e, Event::Dug(..))).count();
        for (_, c) in w.creatures.iter().filter(|(_, c)| c.driver == Driver::Work && c.keeper == ME) {
            all += 1;
            idle += u32::from(c.work.task.is_none());
        }
    }
    println!("dug {dug}, idle {idle} of {all}\n{}", testing::show(&w, &rules));
    assert!(all > 0 && dug > 20 && idle * 10 < all, "dug {dug}, idle {idle} of {all}");
}
