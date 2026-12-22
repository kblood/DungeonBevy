# Findings of the match program

Newest round first. `cargo match --level <l> --seed <n> --play --brief` shows the same. Lane match writes here; the lane named fixes it.

## Round 1 (15:50): arena, showcase, neighbours, meadow to the end, 7 games
Nothing panics, nobody stands in earth, no gold comes from nowhere, nobody is without a way for over 20 s. Meadow lasts 31 to 32 minutes.

| Lane | Seed, tick | What | Probable cause |
|---|---|---|---|
| invade | meadow 2, 35180 | One hero counts twice: `Escaped` and `Left` are sent two times (149 tiles, then 0), `town.escaped` rises by 2 | `ug-invade/src/eyes.rs` `escape` runs again for one who is `gone` already (called in `hero.rs:339`); return at once when `c.gone` |
| life | neighbours 1, 14500 (37 times); neighbours 2; showcase 1, 10700 | Two creatures have the same `spot`, always both with `Plan::Rally` | `ug-life/src/plans.rs`, `begin`: the place round the flag happens to be a spot of a room, and `spot` is set for it. Add `Plan::Rally` to the plans that take no spot |
| cells / work | meadow 1, 38200 | Two in one place in the cells: 28,24, captive 55 and captive 97 | `lay_down` asks `free_places`, but one who came back from a guard or was moved by `cells/src/lib.rs:192` takes the next place in between |
| work | meadow 1, waves 1 to 4 | Nobody jailed though cells are free: the beaten lie 30 tiles off and are gone after 40 s. `down` is 60 s now | A worker who goes for a fallen one should run (`walk.hurry` 1500) and set out at once |
| rival | meadow 3 `--two`, whole game | It knows the cells from 6:08 but builds them at 13:48, and jails nobody in 8 waves (54 heroes gone) | Cells before the second den and the forge; are its workers sent for the fallen at all? |
| level | arena | First battle is over after 38 s: 12 heroes against 21 | Two of every hero but the marshal at the start would make it 50 to 90 s, and fuller |
