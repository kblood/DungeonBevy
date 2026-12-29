# Plan

## The game
1. You are the keeper of a dungeon under a quiet land. You see it from above, dig, build rooms and set traps.
2. Workers (moldlings) dig, mine, claim and carry by themselves. You mark, they do.
3. Rooms draw creatures through the Hollow Way: each kind wants to see certain rooms. They have needs, moods and reasons.
4. You can pick anybody up, scold with a lantern shake, cast spells, plant a flag, or look through a creature's eyes.
5. Heroes come in waves, or a computer keeper wants your place; it obeys the same rules and sends the same orders as you.
6. **The hook: every hero who gets out takes home a map.** The town knows what escaped heroes have seen; raids grow smarter with
   knowledge and larger with the bounty when parties vanish. Block the way out, or let one go who saw only the false wall.
   A key shows the dungeon as the town believes it to be.
7. The beaten lie down for a while: friends are carried to bed, enemies to the cells or out of sight.
8. You lose when your Ember goes out. You win when the rival's does, or when the waves of the level are over.
9. Look: warm toy-box under a dark lid. Rounded low-poly shapes with painted corner colours, big readable silhouettes, warm lamps
   in cold blue dark, humour in the paperwork, no blood. Not grey, not horror.
10. The first thing to see: many different creatures and heroes, all moving, each fighting in its own way.

Working title "Let One Go" (the constant `TITLE` and the text `title`); the owner chooses the final one. Crates say `ug-`.

## First playable (today)
Start screen, choose level, dig out from the 5 by 5 floor round the Ember, mine gold, build vault, den, larder, yard, study, forge;
reach the gate; creatures come, sleep, eat, train, are paid; heroes come at minute 6 and then every 3 to 4 minutes with all attacks;
doors and traps; six or more spells; pick up and drop; map view of the town; win after wave 8 or lose the Ember; result page; save.
Levels, in the order of the campaign: `cellar` (one thing at a time), `meadow` (eight raids), `whisper` (feed the town a lie), `bones` (ten boneguards), `neighbours` (one computer keeper and heroes), `siege` (the marshal). Outside it `arena` (both casts meet at once in a lit hall, for looking at) and `showcase`. `:easy` or `:hard` behind the key changes the difficulty.

`showcase` is a finished dungeon with every room, door and trap, all creatures at their business and some captives: for looking at.

### The cells
A beaten enemy on your ground is carried by a worker to a free place in the Cells, when there is one. There, for each captive or as a rule
for all: **Hold** (fed and kept), **Wither** (no food: after 90 s it falls to bones without blood and a boneguard of half its level rises, yours) or
**Persuade** (led to the Parlour, joins as itself). A captive nobody guards breaks out in time and runs home with its map. The computer keeper
has the same cells, orders and rules.

After that: named creatures with stories, campaign, more keepers, alliances, multiplayer (plan: [MULTIPLAYER.md](MULTIPLAYER.md)), editor, more rooms, own voice lines.

## Architecture
```
ug-contract   all types, Rules shape, World, way finding            no engine, no floats, no HashMap, no clock
ug-rules      our numbers; reads assets/creatures/*.json
ug-land rooms work life cells fight invade rival magic craft level        one lane each: pub fn step(&mut World, &Rules, &mut Vec<Event>)
ug-sim        the order of a tick; bin `match` (a game without pictures)
ug-shape canvas text                                               engine-free helpers of the picture side
ug-view       Game resource, clock, sets, cameras, paints, messages Bevy starts here
ug-terrain props figures effects control hud sound menu             one lane each: a plugin
src/          the program: one line per plugin
```
Data goes one way: `Order` in (player, computer keeper and replays alike) -> tick -> `Event`s out and `&World` to read.
Pictures never write the world; the simulation never reads events. View code calls `Game::order`.

### A tick (20 a second), `ug-sim::step`
begin (tick + 1, links, crowd) - level - invade - rival - land::orders - rooms::orders - craft - magic - life - cells - work - fight -
land::walk - land::settle - rooms::settle - tally - end (removes `gone`, old commands).

### A frame, `ug_view::Show`
Sim (new games, ticks) - Panels (HUD and menu take the mouse) - Control - World - Effects - Hud - Sound.
Draw moving things between `was` and `at` with `Game::part`. When `Game::round` changes, drop everything drawn.

### Who writes what in the world
| Part | Only writer |
|---|---|
| `map` cells, `changed` | land (others: `Asks::land`); `Cell::room`: rooms |
| `rooms`, `stock` | rooms (`spend`, `earn`: everybody) |
| `creature.walk` (at, was, path), knock-backs excepted | land; push, pull and leap: fight; hand and player: magic |
| `creature.walk.goal`, `act`, `spot` | the creature's driver, see `Driver`; change drivers with `Creature::give` |
| `creature.body`, `fight` | fight (others: `Asks::hurt`, `afflict`) |
| `creature.life` | life (others: `Asks::mood`; `owed`, `missed`: rooms) |
| `creature.captive`, `jail` | cells |
| `creature.work` | work; `raid`, `town`: invade |
| `magic` | magic; `craft`: craft; `computer`: rival; `story`, `over`: level |
| new creatures | `Asks::arrive`, answered by life |
| things | see `ThingKind`: each says who makes and who uses it |

## Settled where the reports disagreed
- A tile is 2 m, a wall 2.4 m. Models keep their true size. Sheet metres become parts with 512 a metre; reach is from edge to edge.
- 20 ticks a second, whole numbers, 1024 parts a tile. Same seed and orders give the same `print_of` everywhere.
- Fortified walls are not dug by heroes, except by the powderbeard; workers of other keepers need ten times as long.
- A door or trap is a paid blueprint first; the forge works on it, a worker sets it up. No stock of finished things.
- Gold is one number for each keeper; gold in vaults is only a picture of it. Payday every five minutes. Spells cost mana, workers gold.
- Beaten is not dead: down for 40 s. 1.2 times the strength wins nearly always, so numbers and choice matter more than luck.
- Pause allows all orders; speeds 0.5, 1, 2, 3.
- Pictures: Bevy's own StandardMaterial with vertex colours, skinned GLBs, bloom; no shaders of our own today. Darkness of the
  unseen is in the colours of the floor meshes. Few real lights, lent to the nearest `Glow`s. HUD: our own canvas and letters on a sprite.
- Saves are JSON of the whole `World`.

## Clean room
Everything is ours or CC0/permissive with its licence noted. Do not read source, data or wikis of numbers of any other dungeon game or
its remakes. Do not use their names, texts, voice jokes, levels, icons, numbers or exact room lists as a template. Words we avoid:
Dungeon Keeper, imp, dungeon heart, portal, horned reaper, bile demon, hatchery, lair, treasury, workshop, torture chamber,
Avatar, Lord of the Land. Ours: moldling, the Ember, the Hollow Way, larder, den, vault, forge, parlour.

## Rules for lanes
1. One shared checkout on `main`. Edit only the paths you own (below). No commits, no pushes, no branches, no stash, no reset; the
   coordinator commits. No subagents.
2. Write everything first, then check. Almost no tests: a handful of rule tests in the simulation, none in pictures.
3. Never compile Bevy on this PC. Simulation lanes: `cargo sim-check`, `cargo test -p ug-<own>`, `cargo match` (aliases; they build
   only engine-free crates). Never plain `cargo check`, `build` or `run`. Use the target folder you were given.
4. Picture lanes: write against the real source and examples of bevy 0.20.1 in the cargo registry; look every type up, do not trust
   memory. The coordinator compiles on the farm and sends the errors back.
5. The contract compiles from the first minute, so do not wait for neighbours; when theirs is still a stub, write for what the
   contract says. You may add fields (with a `Default`) to your own `part/<lane>.rs`; build such structs with `..Default::default()`.
   Anything else missing in the contract: work round it and name it in your report.
6. An order, a dead id or a missing model never panics. No `unwrap` on ids. Many small files rather than one large one.
7. Simulation: no floats, no HashMap, no clock; chance only from `w.dice(Stream::Yours, id)`; slow thinking spread with `turn_of`
   or `think_at`; numbers from `Rules`. New numbers: constants at the top of your file with a comment.
8. Pictures: no allocation of meshes or materials each frame, no material for each creature, nothing drawn that is not seen.
   A lane's plugin has at most 15 systems in one tuple; chain more calls.
9. Runs that play by themselves are silent and write nothing outside `test-results/`.
10. No secrets, names of people, addresses or local paths in files. Comments in English, few, saying why.

### Owners
| Lane | Paths |
|---|---|
| land | crates/ug-land, ug-contract/src/part/walk.rs |
| rooms | crates/ug-rooms, part/rooms.rs |
| work | crates/ug-work, part/work.rs |
| life | crates/ug-life, part/life.rs |
| cells | crates/ug-cells, part/cells.rs |
| fight | crates/ug-fight, part/fight.rs |
| invade | crates/ug-invade, part/invade.rs |
| rival | crates/ug-rival, part/rival.rs |
| magic | crates/ug-magic, part/magic.rs |
| craft | crates/ug-craft, part/craft.rs |
| level | crates/ug-level, part/story.rs |
| net | crates/ug-net |
| match | crates/ug-sim, crates/ug-rules, src/play.rs, scripts/ |
| terrain | crates/ug-terrain |
| props | crates/ug-props, crates/ug-shape |
| figures | crates/ug-figures |
| effects | crates/ug-effects |
| control | crates/ug-control |
| hud | crates/ug-hud, crates/ug-canvas, crates/ug-text |
| shell | crates/ug-sound, crates/ug-menu |
| coordinator | everything else: Cargo.toml, Cargo.lock, .cargo, src/lib.rs, src/main.rs, crates/ug-view, the rest of ug-contract, docs |
| artists | art/, assets/, viewer/, docs/ROSTER.md |

## Building
On a PC without Bevy: `cargo sim-check`, `cargo sim-test`, `cargo match --level neighbours --two --games 10`.
With a graphics card: `cargo run --release` opens the start screen; `-- --level arena` goes straight in;
`-- --smoke --level arena --seconds 40 --every 4 --out test-results/smoke` plays silently without a window, writes pictures and `smoke.json`.

## Clock (today)
| Time | |
|---|---|
| 15:20 | all lanes start |
| 15:55 | first whole version of every lane; coordinator compiles on the farm, sends errors back |
| 16:25 | first pictures of `arena`, `showcase` and `meadow`; `match` runs whole games |
| 17:05 | everything of the first playable is in; from now on only what the pictures and matches show to be wrong |
| 17:40 | last merge, last farm build with pictures |
| 18:00 | end |

Late? Drop in this order: computer keeper beyond "digs, builds, attacks"; possession view; shrine and crypt; pool and web nest;
music; finds; options page; minimap clicks; the three costly spells; saves. Never drop: creatures and heroes that move and fight in
their own ways, digging, the first six rooms, doors and traps, the cells with all three fates, waves, the Ember, a start and an end.
