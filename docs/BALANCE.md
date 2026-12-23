# Balance

Measured with whole games of the match program at the end of the second wave, 76 games in all. The scripted player comes in three
grades (`--grade slow|fair|good`, `crates/ug-sim/src/player.rs`): one who looks for the buttons, one who has read the hints, one who
knows the game. They are guesses at people, not people.

| Level | Player | Won | Wanted | What happens |
|---|---|---|---|---|
| meadow | does nothing | 0 of 4 | 0 | Wave 1 only looks round; the Ember falls at 14 minutes, in wave 3 |
| meadow | slow | 6 of 16 | a third | Loses 0, 1 and 3 creatures in the first three waves, 6 to 10 in each of waves 4 to 7, 18 in the last |
| meadow | fair | 15 of 16 | two thirds | Loses 13 creatures in the last wave; still too easy |
| meadow | good | 10 of 10 | nearly always | Loses hardly anybody; the last wave costs 3 |
| neighbours | slow | 1 of 10 | seldom | Lost 6 between 17 and 24 minutes, undecided after 40 minutes 3 |
| neighbours | fair | 1 of 10 | half | Lost 4, undecided after 40 minutes 5: this person never attacks, so he can hardly win |
| neighbours | good | 8 of 10 | mostly | Attacks when he is clearly stronger; wins between 12 and 24 minutes |

## All six levels (2026-12-23, 02:00)
Wins of the scripted player out of 20 games each, 1080 games: easy / **normal** / hard. No game stayed undecided; one rule was broken once
(a levyman stood still for 25 seconds). Twenty games are few: a difference of three or four may be chance.

| Level | slow | fair | good |
|---|---|---|---|
| cellar | 20 / **20** / 15 | 20 / **20** / 20 | 20 / **20** / 20 |
| meadow | 19 / **11** / 1 | 20 / **16** / 8 | 20 / **20** / 17 |
| whisper | 20 / **15** / 2 | 20 / **20** / 15 | 20 / **20** / 20 |
| bones | 20 / **18** / 1 | 20 / **20** / 13 | 20 / **20** / 14 |
| neighbours | 20 / **5** / 2 | 20 / **13** / 12 | 20 / **17** / 10 |
| siege | 16 / **6** / 1 | 20 / **15** / 3 | 20 / **17** / 12 |

What it took: every grade attacks the neighbour now (only the good one did before, which made neighbours look harder than it is); the captain
of the painted vault is followed by a second raid that wants the Ember; heroes named by whisper, bones and siege are three to four levels better
than at first, in easy games a third milder. Since armies break doors, the neighbour is more dangerous to whoever hides behind them.

## Where the numbers are
| What | Where | Now |
|---|---|---|
| First wave, time between waves | `ug-rules/src/places.rs` | 6:00, 3:30 |
| Who comes, at which level | `WAVES`, `LEVELS` in `ug-invade/src/waves.rs` | 3 heroes at level 1 up to 13 or more at level 5 |
| Bounty: larger raids | `HEAD`, `VETERANS` there | One more hero for each 170, one level more for each 600 |
| Knowledge: better raids | `FITS` there | One levyman in favour of a specialist for each 90 |
| Purse of a hero, falls out when he is beaten | `purse` there | Half his wage and 10 for each level |
| Payday | `places.rs` | Every 4 minutes |
| How soon the neighbour attacks | `FIRST` in `ug-rival/src/war.rs` | 7 minutes and up to 8:20 more for a weak one |
| How large his household gets | `beds` in `ug-rival/src/house.rs` | 9 beds and one for each 40 of skill, then one more den at most |
| His skill | `ug-level/src/neighbours.rs` | 120 of 1000 |

## Not right yet
- Meadow is harder for a slow player than the level after it.
- The good player ends meadow with over 9000 gold. Master lessons (10 gold a second, above level 5) are the wish for that; the scripted player
  buys them only in the last minutes.
- The town learns much from a slow player (knowledge 470) and little from a good one (200). That heroes get better by it is a rule, but
  no measurement separates its share.
