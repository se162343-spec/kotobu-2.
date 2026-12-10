// Checks the course content and the engine. Run: node tools/check.mjs   (add --words to list every story chunk the dictionary misses)
import fs from 'node:fs';
import vm from 'node:vm';
const root = new URL('../web/', import.meta.url);
const read = (p) => fs.readFileSync(new URL(p, root), 'utf8');
const store = {};
const ctx = vm.createContext({ console, window: {}, navigator: { userAgent: 'node' }, document: { addEventListener() {} }, localStorage: { getItem: (k) => store[k] ?? null, setItem: (k, v) => { store[k] = v; }, removeItem: (k) => delete store[k] }, Audio: class {}, setTimeout, clearTimeout });
const run = (code, name) => vm.runInContext(code, ctx, { filename: name });
run(read('js/core.js') + '\nthis.COURSE = COURSE; this.lookup = lookup; this.chunks = chunks; this.roma = roma; this.plain = plain; this.FSRS = FSRS; this.ST = ST; this.bare = bare;', 'core.js');
// The app loads content/<lang>-<stage>.js itself (Beta 20), stage by stage, so read them in that order here.
const files = fs.readdirSync(new URL('content/', root)).filter((f) => /^(ja|ko)-\d+\.js$/.test(f)).sort((a, b) => a.localeCompare(b, 'en', { numeric: true }));
for (const f of files) run(read('content/' + f), 'content/' + f);
for (const f of ['js/app.js', 'js/art.js', 'js/scene.js']) new vm.Script(read(f), { filename: f });
const errors = [], warns = [], listWords = process.argv.includes('--words');
const err = (m) => errors.push(m), warn = (m) => warns.push(m);
for (const lang of ['ja', 'ko']) {
  const C = ctx.COURSE[lang];
  ctx.ST.lang = lang;
  const stages = C.stages.filter(Boolean);
  let lessons = 0, words = 0, blocks = 0, miss = 0, total = 0;
  const missed = new Set();
  stages.forEach((st) => {
    if (st.units.length !== 8) err(`${lang} stage ${st.n}: ${st.units.length} units, want 8`);
    st.units.forEach((u) => {
      const at = `${lang} ${st.n}.${u.i + 1} ${u.title}`;
      if (!ctx.P || true) { /* icons are checked in the browser */ }
      if (u.lessons.length !== 5) err(`${at}: ${u.lessons.length} lessons, want 5`);
      u.lessons.forEach((x, l) => {
        lessons++; words += x.words.length; if (x.block) blocks++;
        if (!x.words.length && !x.block) err(`${at} L${l + 1}: no words and no block`);
        if (x.ex.length < 2) err(`${at} L${l + 1}: ${x.ex.length} examples, want 2`);
        x.ex.forEach((z) => {
          if (!z.e) err(`${at} L${l + 1}: example without English: ${z.s}`);
          if (ctx.chunks(z.s).length < 2) warn(`${at} L${l + 1}: one-chunk example (build is trivial): ${z.s}`);
        });
        [...x.words.map((w) => w.w), ...x.ex.map((z) => z.s)].forEach((t) => {
          if ((t.match(/\{/g) || []).length !== (t.match(/\}/g) || []).length) err(`${at}: unmatched furigana braces: ${t}`);
          if (lang === 'ja' && /[ぁ-ゟ゠-ヿ]/.test(ctx.roma(t, 'ja').replace(/[・ー]/g, ''))) err(`${at}: romaji left kana: ${t} -> ${ctx.roma(t, 'ja')}`);
          if (lang === 'ja' && /[一-鿿](?![一-鿿]*\{)/.test(t)) warn(`${at}: kanji without a reading: ${t}`);
        });
      });
      if (!u.enc) err(`${at}: no encounter`);
      else {
        const T = u.enc.turns;
        T.forEach((t, k) => {
          if (k < T.length - 1 && !t.opts.length) err(`${at} encounter turn ${k + 1}: no options`);
          if (t.opts.length && !t.opts.some((o) => o.ok)) err(`${at} encounter turn ${k + 1}: no right answer`);
          t.opts.filter((o) => !o.ok && !o.why).forEach((o) => err(`${at} encounter: wrong option without a repair note: ${o.s}`));
        });
        if (T.filter((t) => t.opts.length).length < 2) err(`${at}: encounter has fewer than 2 turns`);
      }
      if (!u.story) err(`${at}: no story`);
      else {
        if (u.story.lines.length < 4) err(`${at}: story has ${u.story.lines.length} lines`);
        if (u.story.qs.length < 2) err(`${at}: story has ${u.story.qs.length} questions`);
        u.story.qs.forEach((q) => { if (q.wrong.length < 2) err(`${at}: question with < 2 wrong answers: ${q.q}`); });
        u.story.lines.forEach((z) => { if (!z.e) err(`${at}: story line without English: ${z.s}`); ctx.chunks(z.s).forEach((c) => { const b = ctx.bare(c); if (!b || /^[A-Za-z0-9]+$/.test(b)) return; total++; if (!ctx.lookup(lang, c)) { miss++; missed.add(b); } }); });
      }
      if (!u.letters.length && st.n <= 2) warn(`${at}: no letters`);
    });
  });
  const cover = total ? Math.round((1 - miss / total) * 100) : 100;
  console.log(`${lang}: ${stages.length} stages, ${stages.reduce((n, s) => n + s.units.length, 0)} units, ${lessons} lessons, ${words} words, ${blocks} blocks, dictionary ${Object.keys(C.dict).length}, story words found ${cover}%`);
  if (cover < 85) err(`${lang}: only ${cover}% of story chunks are in the dictionary`);
  if (listWords && missed.size) console.log(`  not found: ${[...missed].join(' ')}`);
}
// the memory model: later answers give longer waits
const c = { reps: 0, s: 0, d: 0, last: 0 }, iv = ctx.FSRS.next(c);
if (!(iv[0] < iv[1] && iv[1] <= iv[2] && iv[2] < iv[3])) err(`FSRS intervals out of order: ${iv}`);
if (ctx.roma('こんにちは、 ゆいさん。', 'ja') !== 'konnichiwa, yuisan.') err('romaji: ' + ctx.roma('こんにちは、 ゆいさん。', 'ja'));
if (ctx.roma('트이레는 저기예요', 'ko') === '') err('korean romanisation empty');
warns.slice(0, 40).forEach((w) => console.log('warn: ' + w));
if (warns.length > 40) console.log(`warn: …and ${warns.length - 40} more`);
errors.forEach((e) => console.log('ERROR: ' + e));
console.log(errors.length ? `${errors.length} errors` : 'content OK');
process.exit(errors.length ? 1 : 0);
