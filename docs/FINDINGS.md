# Findings of the match program

Newest round first. `cargo match --level <l> --seed <n> --play --brief` shows the same. Lane match writes here; the lane named fixes it.

## A look at the whole game (2026-12-23, 03:00)
Four readers went through pictures and code of the build of midnight; 28 of their findings stood up to a second look and are mended.
- Rules: armies break doors that stand in their way; no wages asked and no beds missed while a flag calls; masters teach for gold; a full gate
  says so; the web nest holds; frost hurts. The balance after it is in `BALANCE.md`.
- Screen: payday warns only when the gold is short; creatures go from the list into the hand; a raid ends with a word on how it went; rooms tell
  their numbers; a click on the number of moldlings calls one more.
- Look: foes have warm rings and red bars, friends never do; the beaten turn grey and lose their ring; an arrow marks who stands behind a near
  wall; tops of walls are dark, so that rooms stand out; big creatures no longer stand in each other; the map of the town shows no creatures.
- The fine stripes on walls of earth were not shadows: `grain_places` chose the side of the texture for each corner instead of each face.

Seen in tests only, not yet by a person in the running game: dropping a creature from the list into a fight, and the sign for lessons on its card.
Once in 1080 games a levyman stood still for 25 seconds (whisper, hard, slow player, seed 13). Not looked into.

## Everybody, one by one (20:00): `cargo test -p ug-sim --test everybody -- --nocapture`
All 34 kinds with the attack data of their models: each fights, can be beaten and die, learns, uses each of its three blows from its level on
with the effect it promises, gets well in the den, and starves to bones or is talked round and then fights for the keeper.
Mended on the way: poison and frost did plain harm (gloop, starscribe); the stormreaver's stun lasted 0.1 s; the whirlwind struck beside her;
the graveknight's coffin and the kobold's snap trap were never used, since nobody stepped closer than its first blow needs; heroes who were talked
round never slept and so never got well; they lost their experience; diving and blinking did not take anybody out of reach; the goblin's whistle
called too few; axes were good against doors only for heroes; whoever is possessed did not learn from the fights of friends.
Then three things that did nothing (00:30): a cloud now knows its maker, who learns from what dies in it (clouds of traps and spells have none); the powder keg opens up to two walls of a rival, never our own; in the player's own army powderbeards dig what is marked when they are free, those with `Disarms` go for traps and break them, and who trains beside an oathguard learns half as much again. The same test found that shots at things that stand still, such as traps and the Ember, flew past them.

## On real machines (18:30)
Measured with `--smoke` on a busy PC with an RTX 3080 Ti (1280x720), and on GitHub's Windows machine, which has no graphics card.

| Where | Memory | Start |
|---|---|---|
| Vulkan, the game's own choice on that card | Flat: 936 MB over 1329 pictures, 996 MB after 97 s of arena | Within seconds |
| DirectX 12 on the same card | Up to 2 GB while shaders are compiled, then 1.1 GB; no leak seen | About three minutes, four processor cores busy all the time |
| No graphics card (Microsoft Basic Render Driver) | Grows by about 11 MB a second for as long as it was watched (6 minutes) | World or film after one to two minutes, black or empty until then |

Open: why memory grows without a graphics card, in our code or below it. The long start with DirectX 12 may come from the old shader compiler of Windows (not proven); there is no "loading" sign while it lasts.

## Round 4 (17:15): some 1200 games of all levels, half of them with nonsense orders
`--fuzz` sends random orders in heaps, `--twin` plays each game twice and saves and loads the second one every minute, `--worst <n>` tells what
took so long in the longest ticks. Nothing panics, a loaded game goes on exactly like the one that was saved, and of rounds 1 to 3
the spots, the double `Escaped`, the cells and the gold are mended or did not come back. The ticks of 2 to 3 ms were the machine doing something else:
timed twice, the longest is about 0.7 ms.

| Lane | Seed, tick | What | Probable cause |
|---|---|---|---|
| fight | showcase 1237 `--two --fuzz`, 7613 | One of ours stands 4 s in a fight, going for a friend with `NoWay` | `close_in` or `heal` in `ug-fight/src/mind.rs` chooses the same one again |
| invade | arena 1126 `--fuzz`, 2900 | A hero has no way to the middle for 25 s | Only in the arena, where he has no home to go to |

## Round 3 (16:10): the build of main
| Lane | Seed, tick | What | Probable cause |
|---|---|---|---|
| faults | neighbours 1, 23700; neighbours 3, 27100 | 90 and 40 gold more than 5 s ago, nothing explains it | Not looked into |
| faults | neighbours 2, 12300 | The book of ways is wrong for keeper 1 at 2,25 (breaks: false): somebody forgot `opened` or `closed` | Not looked into |

## Round 2 (16:05): `node scripts/matches.mjs`, 18 games, seeds 1 to 3 of each level
No panic, nobody in earth, no gold from nowhere, no wrong books of ways, nobody without a way for over 20 s. One rule is still broken in 8 of the 18 games: the spots, below. The double `Escaped` (invade) and the spots (life) of round 1 are unchanged in the code.
In meadow with the scripted player 18 to 23 are jailed in a game, somebody in each of the waves 1 to 7. The first guest comes 4 s after the gate is claimed.

| Lane | Seed, tick | What | Probable cause |
|---|---|---|---|
| life | neighbours 1, 14200 (29 times); showcase 1, 10500 (13 times); neighbours 2 and 3, meadow 2 | As in round 1: two with `Plan::Rally` in one `spot` | `ug-life/src/plans.rs:111`: the place comes from `places::round_flag`, and `spot` is set for it when it lies in a room |
| rival | meadow 1 to 3 `--two` | It wins, but jails 2, 0 and 2 in 9 waves, where the scripted player jails 18 to 23 | Study and cells too late in `ug-rival/src/house.rs`; the player builds the study third and has cells at 5:20 |
| rival | neighbours 1 to 3 `--two` | No trap goes off in any of the games | Not looked into: does it set traps at all, or not on the way? |
| level | arena 1 to 3 | The first twelve heroes are beaten after 31, 34 and 41 s; 40 to 90 was the plan | As in round 1: two of every hero but the marshal |

Withdrawn from round 1: the waves without anybody jailed (work). It went away when the scripted player built study and cells earlier. Two in one place in the cells (cells / work) has not come back either; the gap in `lay_down` is still there.

## Round 1 (15:50): arena, showcase, neighbours, meadow to the end, 7 games
Nothing panics, nobody stands in earth, no gold comes from nowhere, nobody is without a way for over 20 s. Meadow lasts 31 to 32 minutes.

| Lane | Seed, tick | What | Probable cause |
|---|---|---|---|
| invade | meadow 2, 35180 | One hero counts twice: `Escaped` and `Left` are sent two times (149 tiles, then 0), `town.escaped` rises by 2 | `ug-invade/src/eyes.rs` `escape` runs again for one who is `gone` already (called in `hero.rs:339`); return at once when `c.gone` |
| life | neighbours 1, 14500 (37 times); neighbours 2; showcase 1, 10700 | Two creatures have the same `spot`, always both with `Plan::Rally` | `ug-life/src/plans.rs`, `begin`: the place round the flag happens to be a spot of a room, and `spot` is set for it. Add `Plan::Rally` to the plans that take no spot |
| cells / work | meadow 1, 38200 | Two in one place in the cells: 28,24, captive 55 and captive 97 | `lay_down` asks `free_places`, but one who came back from a guard or was moved by `cells/src/lib.rs:192` takes the next place in between |
| work (withdrawn) | meadow 1, waves 1 to 4 | Nobody jailed though cells are free: the beaten lie 30 tiles off and are gone after 40 s. `down` is 60 s now | A worker who goes for a fallen one should run (`walk.hurry` 1500) and set out at once |
| rival | meadow 3 `--two`, whole game | It knows the cells from 6:08 but builds them at 13:48, and jails nobody in 8 waves (54 heroes gone) | Cells before the second den and the forge; are its workers sent for the fallen at all? |
| level | arena | First battle is over after 38 s: 12 heroes against 21 | Two of every hero but the marshal at the start would make it 50 to 90 s, and fuller |
