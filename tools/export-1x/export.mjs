// One-time export of Kotobu 1.0.3's content into the 2.0 content folder.
// 1.0 ships its content as JavaScript files; 2.0 keeps it as plain JSON that
// the content tool (crates/kotobu-content) checks and compiles into one database.
//
// Usage: node tools/export-1x/export.mjs <1.0 repo root> <voice-manifest.tsv> content
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';

const [root, manifest, out] = process.argv.slice(2);
if (!root || !manifest || !out) throw new Error('usage: export.mjs <1.0 repo root> <voice-manifest.tsv> <out dir>');
const app = path.join(root, 'app');

// run a 1.0 content script and return what it put on `window` (plus any named consts)
function load(file, consts = []) {
  const w = {};
  const src = fs.readFileSync(path.join(app, file), 'utf8') + (consts.length ? `;window.__c={${consts.join(',')}}` : '');
  vm.runInNewContext(src, { window: w, self: w }, { timeout: 120000 });
  return consts.length ? w.__c : w;
}
function write(rel, data) {
  const p = path.join(out, rel);
  fs.mkdirSync(path.dirname(p), { recursive: true });
  fs.writeFileSync(p, JSON.stringify(data, null, 1) + '\n');
  console.log(rel, (fs.statSync(p).size / 1e6).toFixed(2) + ' MB');
}
const one = w => { const k = Object.keys(w); if (k.length !== 1) throw new Error('expected one global, got ' + k); return w[k[0]]; };

const LEVELS = { ja: ['KANA', 'N5', 'N4', 'N3'], ko: ['HANGUL', 'K1', 'K2', 'K3'] };
for (const [lang, levels] of Object.entries(LEVELS)) {
  for (const lv of levels) {
    for (const ui of ['en', 'es', 'pt']) {
      const f = `assets/v8-${lv.toLowerCase()}${ui === 'en' ? '' : '-' + ui}.js`;
      write(`lessons/${lang}/${lv}.${ui}.json`, one(load(f)));
    }
  }
  const sfx = lang === 'ko' ? '-ko' : '';
  write(`lessons/${lang}/course.json`, one(load(`assets/course${sfx}.js`)).L);
  write(`lessons/${lang}/branches.json`, one(load(`assets/branches${sfx}.js`)));
  const idx = load(`src/data/course-index${sfx}.js`);
  write(`lessons/${lang}/index.json`, { names: idx[lang === 'ko' ? 'TOBU_LEVEL_NAMES_KO' : 'TOBU_LEVEL_NAMES'], levels: idx[lang === 'ko' ? 'TOBU_COURSE_INDEX_KO' : 'TOBU_COURSE_INDEX'] });
  write(`stories/${lang}.json`, one(load(`assets/stories${sfx}.js`)));
  write(`dictionary/${lang}.json`, one(load(`assets/dict${sfx}.js`)));
}
write('words/ja.json', load('src/data/core-decks.js', ['CORE_TOPICS', 'N5_CORE', 'N4_CORE', 'N3_CORE']));
write('words/ko.json', load('src/data/core-decks-ko.js', ['K1_CORE', 'K2_CORE', 'K3_CORE']));
write('kanji/info.json', load('src/data/kanji.js', ['KANJI_INFO']).KANJI_INFO);
write('kanji/strokes.json', one(load('assets/strokes-ja.js')));
write('path/checkpoints.json', one(load('src/data/checkpoints.js')));
write('path/spine.json', one(load('src/data/spine.js')));
for (const ui of ['es', 'pt']) write(`i18n/${ui}.json`, one(load(`assets/i18n-${ui}.js`)));

// spoken lines: the text shown and the kana / hangul a voice reads
fs.mkdirSync(path.join(out, 'voices'), { recursive: true });
fs.copyFileSync(manifest, path.join(out, 'voices/lines.tsv'));
console.log('voices/lines.tsv', fs.readFileSync(manifest, 'utf8').split('\n').length - 2, 'lines');
