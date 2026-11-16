// Records what the 1.0 engine does, so the Rust engine can be checked against it.
// Usage: node tools/golden/make-golden.mjs <path to 1.0 flashcard-kit> > crates/kotobu-core/tests/fixtures/js-golden.json
// Run with TZ=UTC: the times below are UTC so the fixture is the same on every machine.
import { pathToFileURL } from 'node:url';
const kit = process.argv[2];
const { review } = await import(pathToFileURL(`${kit}/src/srs/scheduler.js`));

let seed = 12345;
const rnd = () => ((seed = (seed * 1664525 + 1013904223) >>> 0) / 2 ** 32);
const chains = [];
for (let c = 0; c < 300; c++) {
  const fuzzSeed = 1000 + c;
  let fs = fuzzSeed;
  const random = () => ((fs = (fs * 1664525 + 1013904223) >>> 0) / 2 ** 32);
  const opts = { fuzz: c % 2 === 0, random, retention: [0.85, 0.9, 0.95][c % 3] };
  let srs, t = Date.UTC(2026, 0, 5, 7 + (c % 14));
  const steps = [];
  for (let k = 0; k < 12; k++) {
    const g = 1 + Math.floor(rnd() * 4);
    const r = review(srs, g, t, opts);
    srs = r.srs;
    steps.push({ t, g, interval: srs.interval, due: srs.due, s: srs.fs.s, d: srs.fs.d, level: srs.level, lapses: srs.lapses || 0, log: r.log });
    // come back on time, early or late
    const late = [0.5, 1, 1, 1.4, 3][Math.floor(rnd() * 5)];
    t = srs.due + Math.round((late - 1) * srs.interval * 864e5) + (9 + Math.floor(rnd() * 12)) * 36e5;
    if (t <= steps[steps.length - 1].t) t = steps[steps.length - 1].t + 36e5;
  }
  chains.push({ fuzz: opts.fuzz, seed: fuzzSeed, retention: opts.retention, steps });
}
process.stdout.write(JSON.stringify(chains));
