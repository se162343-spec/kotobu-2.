// Copies 1.0's map illustrations (the pieces and the twelve landmarks) into app/assets/map-art.json.
// Colours stay as var(--m-*) so the map follows the theme. Run: node tools/map-art/export.mjs <kotobu-1.0 app dir>
import fs from 'node:fs';
const src = process.argv[2] || '/home/user/src/kotobu/app';
const art = fs.readFileSync(src + '/src/js/screens/kotobu-mapart.js', 'utf8');
const body = art.slice(art.indexOf('const v = k =>'), art.indexOf('// ---------- the line\'s geometry'));
const P = new Function(body + '; return P;')();
const out = { ja: [], ko: [], lm: {} };
for (const lang of ['ja', 'ko']) out[lang] = P[lang].map(([name, w, h, draw]) => [name, w, h, draw().replace(/ class="kt-steam"/g, '')]);
const window = {};
new Function('window', fs.readFileSync(src + '/src/js/screens/kotobu-landmarks.js', 'utf8'))(window);
const lm = window.KOTOBU_LANDMARKS.map(s => s.replace(/<svg[^>]*>/, '').replace(/<\/svg>\s*$/, ''));
out.lm = { ja: lm.slice(0, 6), ko: lm.slice(6, 12) };
fs.writeFileSync(new URL('../../app/assets/map-art.json', import.meta.url), JSON.stringify(out));
console.log('pieces', out.ja.length, out.ko.length, 'landmarks', lm.length);
