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
| neighbours | slow | 1 of 10 | seldom | The neighbour comes after 14 minutes and wins by 17 |
| neighbours | fair | 0 of 10 | half | Lost 6, undecided after 45 minutes 4: too hard |
| neighbours | good | 8 of 10 | mostly | Wins between 12 and 18 minutes |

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
| His skill | `ug-level/src/neighbours.rs` | 200 of 1000 |

## Not right yet
- Fair is too well off in meadow and too badly off in neighbours. Skill 150 is the next thing to try there; it was not measured.
- The good player ends meadow with over 9000 gold: from minute 14 on gold is no choice any more. The scripted player has no more
  wishes by then, a person may find some.
- The town learns much from a slow player (knowledge 470) and little from a good one (200). That heroes get better by it is a rule, but
  no measurement separates its share.
- The later levels were not measured at all.
