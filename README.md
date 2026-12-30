# Let One Go

A dungeon-building game in Rust and Bevy (working title). You keep a dungeon under a quiet land: dig, build rooms, look after the creatures
that move in, set doors and traps, and meet the heroes who come for your gold. Those you beat go to the cells, and may rise as skeletons.
**Every hero who gets out takes home a map**, and the town plans its next raid by it. So block the way out, or let one go who saw only the false wall.

34 creatures and heroes of our own, each with 14 animations and their own attacks. Danish and English.

## Playing
| | |
|---|---|
| Left mouse, dragged | Mark earth to dig, or build with the chosen room |
| Left mouse on a creature | Pick it up; click again to put it down |
| Right mouse | Lay down the tool, drop what you carry |
| WASD, arrows, edge of the screen | Move the camera; the wheel zooms, Q and E turn |
| F1 F2 F3, then 1 to 0 | Rooms, magic, doors and traps |
| F4, F6 | Creatures, cells |
| F, X | Rally flag, sell |
| P on a creature | See through its eyes (E or Escape: back) |
| Tab | The dungeon as the town believes it to be |
| Space, + and - | Pause and speed |
| H, G | Home to the Ember; go to the latest alarm |
| F5, F9 | Save and load |
| Escape | Lay down the tool; menu |

The newest Windows build is under Actions, run `build`, artifact `LetOneGo-windows`: unpack it and start `DungeonBevy.exe`.

## Together
**Together** on the title page opens a table for two to four, or goes to somebody else's: everybody has their own dungeon, each for themselves,
in teams, or all on one side against the town. Beside each of them the host may open a seat for a helper: two people in one dungeon, with
a hand and eyes each. The host needs UDP port 47810 open, or all of you a private network such as Tailscale.
[docs/MULTIPLAYER.md](docs/MULTIPLAYER.md) says how it works.

## For developers
`cargo run --release` plays. `cargo match --level meadow --play --brief` plays a whole game without pictures in a few seconds.
The simulation (`crates/ug-*` below `ug-sim`) knows nothing of the engine: whole numbers, 20 ticks a second, orders in, events out, the same
game for the same seed. [docs/PLAN.md](docs/PLAN.md) has the design and who owns what, [docs/ROSTER.md](docs/ROSTER.md) the creatures.
The figures are made by Python scripts in `art/`, animations and all.

MIT or Apache-2.0, as you prefer.
