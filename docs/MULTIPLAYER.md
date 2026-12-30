# Multiplayer: the plan

Status 2026-12-30: all four steps are built. Two programs have played a duel, a team game and a game with two people in one dungeon over UDP
on one machine with equal prints; two machines have not tried it yet, nor have people. There is a land for four (`corners`), sides are chosen at
the table, all on one side hold out together against the town, and a saved shared game can be gone on with. Written after reading the co-op
work in OpenCityBevy.

Known: in `corners` the scripted players do a little worse from the north-west and a little better from the south-west (120 games). The number of
the land decides who sits in which corner, so no chair is better than another; whether the rules or the way they build is the reason is not known.

## In short
- **Every machine plays the whole game; only orders travel.** The host puts the orders of all players in one row and sends the row out.
  Machines that carry out the same orders at the same ticks have the same dungeon.
- Two to four players, everybody with their own dungeon and purse. The first mode is a **duel** on the map of `neighbours`.
- The host opens one UDP port, or all of them use the same private network (for example Tailscale). No server of ours.
- Alone nothing changes: no waiting, no port, the same clock as today.

## Why not the way OpenCity does it
OpenCity's streets are not the same twice, so there each machine keeps what it made and tells the others about it; things change hands,
and others are seen as puppets a moment late. That is a lot of work, and we need none of it:

| | OpenCity | Let One Go |
|---|---|---|
| Same start and same orders give the same game | no | yes |
| All changes go through one door | no | yes: `Order`, also for the computer keeper |
| What travels | places of people and cars, deeds, shared state | orders and now and then a checksum |
| Grows with | the number of creatures | the number of clicks |

### Measured, not assumed
Orders are only enough if different machines come to exactly the same result. Three games with the scripted player ran on Windows
(program from MSVC, NVIDIA card) and on Linux (another build, no graphics card). `print_of` is a checksum over the whole save.

| Level | Seed | Tick at the end | Windows | Linux |
|---|---|---|---|---|
| neighbours | 1 | 17257 (won) | `81dc7167ba61fb6f` | `81dc7167ba61fb6f` |
| whisper | 7 | 18120 | `e650672a1eebcb47` | `e650672a1eebcb47` |
| siege | 3 | 18120 | `e16f01280bf193f1` | `e16f01280bf193f1` |

That is 45 minutes of game without one difference. Both are x86-64; other processors are not tried.

### What we do take from OpenCity
- **The game does not know the network library.** Only one file names it; the rest sees words and a seam.
- What its `wire/net.rs` can do (open, join, leave, two channels, port in use told in plain words, counters for traffic) and the handshake in
  `wire/session.rs`: hello with version and name, admitted or refused with a reason, came, went, cut off, ping for the player list.
- Links inside one program and an artificial bad network (delay, jitter, loss), so that tests need neither ports nor two machines.
- The agreement first, in one commit, then the lanes. Lanes only add to it, in commits of their own.
- Everybody is believed. We play with friends: a changed program could see the whole map, and we do nothing about that.
- Its mirrors, puppets and changes of ownership stay there.

OpenCity's wire has its own tests but has not carried a real game yet. We therefore begin with what does not need it (step 1).

## How a tick comes about
1. A click makes an `Order`, as today. In a shared game `Game::order` hands it to the line instead of the queue.
2. A guest sends its orders to the host. The host sets `by` from the link they came in on, never from what the message says.
3. Every **turn** (2 ticks, 100 ms) the host closes a bundle: number of the turn, all orders that have arrived, in a fixed sequence.
   An empty bundle is sent as well: it says "go on".
4. Everybody, the host too, runs the ticks of a turn when its bundle is there, and puts its commands into `World::queue` just then. Not
   earlier: the queue is part of the save and of the checksum.
5. Guests keep a small reserve of bundles, one turn at first, more when the network is uneven.

The host never waits for a guest's orders; late ones simply go into a later bundle. So **one bad connection does not hold up the others**.
A guest who has fallen behind runs more ticks a frame: a tick costs 0.02 to 0.04 ms on average, so ten seconds are made up within a
few frames. Only when somebody is more than 3 s behind does the host slow down, and the screen says for whom.

**What a click feels like:** the order is carried out after the way to the host and back plus 100 to 200 ms. For digging, building and
spells the mark, the sound and the hand answer at once, as they do now, and the work begins a moment later. For looking through a
creature's eyes the head turns at once, but steps and blows come late; good at home, bearable up to about 150 ms, poor beyond. We try it
before we do anything about it.

**Traffic:** expected below 5 kB/s per player (ten small packets a second each way). Each packet repeats the last few bundles, so a lost
one is not noticed; what is still missing is asked for on the reliable channel.

### When two machines differ all the same
Every 2 s each machine sends a small checksum (positions, health, gold, tick), every 20 s the full one. If one differs:
the host sends its world, the guest loads it and catches up, and the game goes on after a short notice. Both write down the last orders
and both worlds, and a small program names the first part of the save that differs. A difference is always a bug of ours. The same road (send the world,
catch up) serves whoever joins late or comes back. Size of the save and time of the full checksum are to be measured in step 1.

### Pause, speed, saves, leaving
| | |
|---|---|
| Pause | anybody may; the host makes no more bundles. The screen says who. Anybody may go on. The menu over the game does not pause |
| Speed | the host sets it: bundles come faster, nothing else changes |
| Save | the host's file, on wish or by itself every five minutes. Opening it again asks who takes which dungeon |
| Somebody leaves | the computer keeper takes over their dungeon (`KeeperState::computer`), after 20 s of silence; back again: they get it back |
| The host leaves | everybody has the whole world, so everybody can save it and open it as a new host. First version: a button on the last page |
| Different versions | refused at the door with a reason: version, and a checksum of the rules read from `assets/creatures` |

## Modes
1. **Duel** – two dungeons, two gates, heroes come for both in turn. Last Ember wins. The map is there: `neighbours` without a computer
   keeper. Raids can be switched off. Three or four play on `corners`, the same quarter turned four times.
2. **Side by side** – teams: friends against raids, against computer keepers or two against two. Own dungeon, own purse, gifts of gold.
   Friends see what each other see, pass each other's doors and don't fight.
3. **One dungeon, two keepers** – the same Ember, purse, flag, spells and creatures; everybody has their own hand and eyes.
4. Later perhaps: one player is the town and sends the heroes, with the map that escaped heroes brought home.

The hook works better with people than against the computer: whoever lets a hero go who has seen the *neighbour's* cellars sends the town there.

## What stands in the way today
The picture side asks `game.me` nearly everywhere (about 25 files) and needs little. These places think that only keeper 0 is a person:

| Where | What |
|---|---|
| `ug-level/story.rs` | winning, losing, giving up, tasks, hints, finds and flags only for keeper 0; `over` ends the game for all |
| `ug-level/lib.rs` | extra gold by difficulty and the first look of the camera |
| `ug-level/neighbours.rs` | computer keeper and the story of the rival who gives up are part of the map |
| `ug-invade/eyes.rs` | `Town::knowledge` counts only tiles of keeper 0. Whom a wave goes for already changes from keeper to keeper |
| `ug-sim` | the tally of the result page |
| `ug-view/game.rs` | the clock runs by itself, `Mode` stops it, saving and loading at any time, `me` is never set |
| `ug-hud/make/mod.rs`, `ug-hud/clicks.rs` | look into `sim.queue` for my own orders: they must look at those still on their way too |
| `ug-control/eyes.rs`, `keys.rs`, `ug-hud/clicks.rs` | set the speed directly |

For mode 2: `Keeper::hates` is asked at 37 places in 20 files and knows no teams; it has to become a question to the world. Another 81 lines compare
keepers directly and must be read one by one: same household, or merely friends? For mode 3: hand, flag and eyes lie in `Magic`, one for each dungeon, and
`Command` names a dungeon, not a person.

## Steps
Each step ends with something that works and is on `main`.

**0. The agreement** (one agent, first). Crate `ug-net`: `Word` (hello, admit, refuse, orders, bundle, check, world, came, went, pause, speed),
trait `Link` (send, receive, state), `Line` in `ug-view` (`Alone` or `Shared`), new orders for the host (computer takes over, person comes back).
Tests for alone: the prints of the table above stay the same.

**1. Two games in one program** – no network. Lanes:
| Lane | Owns | Does |
|---|---|---|
| line | `ug-net/src/{line,host,guest}.rs` | bundles, reserve, catching up, checksums, sending the world; engine-free |
| people | `ug-level`, `ug-invade/eyes.rs`, tally in `ug-sim` | the table above; level `duel`; last Ember wins; the loser may watch |
| clock | `ug-view/game.rs`, small places in `ug-hud`, `ug-control` | `Game` runs by the line; orders on their way; pause and speed as wishes |

Proof: `match --net` plays two to four scripted players through links with 0, 80 and 250 ms, jitter and 5 % loss, one falls out and comes back,
one gets a wrong world on purpose; all prints equal at the end. Runs without graphics, a few seconds a game.

**2. Two machines.** Lanes: *wire* (`ug-net/src/{pipe,udp}.rs`, our own; payload is bytes, so it knows neither game; built) and *door* (menu: open a game, join
by address, who is here, colours, ready, start; list of players with ping; notices; `--host`, `--join`).
Proof: one real game Windows against Linux with scripted players and equal prints, then one with people.

**3. Three and four players, side by side.** Teams in the world, a map for four, gifts, shared sight and doors. What a dungeon leaves behind when it
falls while the others play on is in `ug-level/fall.rs`; `company --land corners` with scripted players counts who wins from which chair.

**4. One dungeon, two keepers.** `Command` has a person; hand and eyes belong to the person, everything else to the dungeon. The host opens a
helper's seat beside a chair somebody sits in. Each sees the lantern of the other and whom it holds. The computer takes over only when both are
away, and only the one in the chair may give up. `company --helpers <n>` plays it with scripted players.

Expected time with agents: a build and test round on GitHub takes 10 to 15 minutes and decides the pace. Step 0 and 1 about two to three hours,
step 2 one to two hours, step 3 two hours, step 4 one to two. The first game against another person is possible after step 2.

## Risks
- **A difference that shows only after an hour.** Therefore checksums from the first day, long scripted games in the build and repair by sending the world.
- **New code that breaks the rule** (a float, a clock, a `HashMap`, reading `game.me` or an option in the rules). `ug-contract` forbids it
  already; the build gets a search for it.
- **The port.** Many home routers let nobody in. First version: a private network or an opened port, with a page that says how.
- **The library.** Decided: no Lightyear. All it would have to do is carry bytes, so our own small UDP does that behind `Link`
  (`ug-net/src/{pipe,udp}.rs`): no engine, no new dependency, and its tests run on Linux and Windows without a window.
- **Balance** was measured against the computer keeper. A duel between equals may last too long; the scripted players tell us before people do.

## Later perhaps
The line knows nothing about dungeons: it carries orders and compares prints. RtsBevy is built the same way (same orders, same dice, no floats) and could
use the same crate.
