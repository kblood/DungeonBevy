// Whole games of all levels without pictures, a few at a time, and one line for each: `node scripts/matches.mjs [--jobs 3] [--seeds 3]`.
// Build first: cargo build -p ug-sim --bin match. CARGO_TARGET_DIR is respected. Ends with 1 when a rule of ug_sim::check was broken.
import { execFile } from 'node:child_process'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const number = (name, otherwise) => Number(process.argv[process.argv.indexOf(name) + 1] || otherwise) || otherwise
const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const program = join(process.env.CARGO_TARGET_DIR ?? join(root, 'target'), 'debug', process.platform === 'win32' ? 'match.exe' : 'match')
const seeds = Array.from({ length: number('--seeds', 3) }, (_, i) => i + 1)
const games = seeds.flatMap(seed => [
  ['arena', 5, seed], ['showcase', 10, seed, '--play'], ['meadow', 40, seed, '--play'], ['meadow', 40, seed, '--two'],
  ['neighbours', 30, seed, '--play'], ['neighbours', 30, seed, '--two'],
])

let broken = 0
function play([level, minutes, seed, who]) {
  const args = ['--level', level, '--minutes', minutes, '--seed', seed, '--assets', join(root, 'assets'), ...(who ? [who] : [])]
  return new Promise(done => execFile(program, args.map(String), { timeout: 120000, maxBuffer: 1 << 26 }, (error, out) => {
    const name = `${level} ${seed} ${who ?? ''}`.padEnd(22)
    try {
      const g = JSON.parse(out)
      const e = g.events
      broken += g.broken.length
      console.log(`${name} winner ${g.winner ?? '-'} after ${g.minutes} min, wave ${g.wave}, came ${e.Came ?? 0}, jailed ${e.Jailed ?? 0}, turned ${e.Turned ?? 0}, `
        + `withered ${e.Withered ?? 0}, escaped ${g.escaped}, traps ${e.TrapSprung ?? 0}, doors broken ${e.DoorBroken ?? 0}, ${g.us_a_tick} us a tick`)
      for (const b of g.broken) console.log(`    BROKEN ${b.times} times from tick ${b.tick}: ${b.what}`)
    } catch {
      broken += 1
      console.log(`${name} FAILED: ${error?.message ?? 'no answer'}`)
    }
    done()
  }))
}
await Promise.all(Array.from({ length: number('--jobs', 3) }, async () => {
  while (games.length) await play(games.shift())
}))
process.exitCode = broken ? 1 : 0
