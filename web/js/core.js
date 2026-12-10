// Kotobu Beta 19: the core. Icons, language helpers, the course content, memory (FSRS), saved state, sound.
'use strict';
const P = {
  plane: 'M10.2 13.8 4 12l-1.5 1.5 5 2.5 2.5 5L11.5 19.5 9.8 13.6l4.6-4.6 4.4 9 1.7-1.7-2.3-11.3 2.3-2.3a1.6 1.6 0 0 0-2.3-2.3L16 2.7 4.7.4 3 2.1l9 4.4z',
  sign: 'M12 3v18M5 6h11l3 2.5L16 11H5zM19 13H9l-3 2.5L9 18h10z', bag: 'M5 8h14l-1 13H6zM9 8V6a3 3 0 0 1 6 0v2', coin: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM9 9l3 4 3-4M12 13v4M9.5 13h5', bowl: 'M3 11h18a9 9 0 0 1-18 0zM8 7c0-2 2-2 2-4M12 7c0-2 2-2 2-4M7 21h10',
  clock: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', person: 'M12 3a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 21a8 8 0 0 1 16 0', buoy: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM5.6 5.6l3.6 3.6M14.8 14.8l3.6 3.6M18.4 5.6l-3.6 3.6M9.2 14.8l-3.6 3.6',
  check: 'M5 12.5l4.5 4.5L19 7.5', lock: 'M6 11h12v10H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3', replay: 'M4 12a8 8 0 1 0 2.5-5.8M4 4v5h5', next: 'M5 12h14M13 6l6 6-6 6', back: 'M19 12H5M11 6l-6 6 6 6',
  bulb: 'M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z', book: 'M3 5h6a3 3 0 0 1 3 3v12a2.5 2.5 0 0 0-2.5-2.5H3zM21 5h-6a3 3 0 0 0-3 3v12a2.5 2.5 0 0 1 2.5-2.5H21z',
  mic: 'M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3', ear: 'M7 10a5 5 0 0 1 10 0c0 3-3 4-3 7a3 3 0 0 1-5.5 1.5M10 10a2 2 0 0 1 4 0', pen: 'M4 20l4-1L19 8l-3-3L5 16zM14 7l3 3',
  chat: 'M4 5h16v11H9l-5 4zM8 9h8M8 12h5', cards: 'M7 4h10v14H7zM4 7v14h10', quiz: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6zM9 12l2 2 4-4', head: 'M4 15v-3a8 8 0 0 1 16 0v3M4 15h3v5H4zM17 15h3v5h-3z', mark: 'M6 3h12v18l-6-4-6 4z',
  flame: 'M12 21c-4 0-7-2.8-7-6.6 0-4 4-6.4 4-10.4 3 1.7 4.8 4.4 5 7 1-.8 1.6-2 1.7-3.4 1.8 1.6 3.3 4.2 3.3 6.8 0 3.8-3 6.6-7 6.6z', gear: 'M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-2.9 1.2V21a2 2 0 0 1-4 0v-.1a1.7 1.7 0 0 0-2.9-1.2l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1A1.7 1.7 0 0 0 3 14h-.1a2 2 0 0 1 0-4H3a1.7 1.7 0 0 0 1.2-2.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1A1.7 1.7 0 0 0 10 3.1V3a2 2 0 0 1 4 0v.1a1.7 1.7 0 0 0 2.9 1.2l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0 1.2 2.9h.1a2 2 0 0 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z',
  learn: 'M4 19V5a2 2 0 0 1 2-2h12v14H6a2 2 0 0 0-2 2zM4 19a2 2 0 0 0 2 2h12v-4M8 7h6M8 10h4', review: 'M9 7h10a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1zM5 17H4V4a1 1 0 0 1 1-1h10v2M12 15.4a2.6 2.6 0 1 0 .6-3.2M12.1 10.5v2h2',
  shield: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z', target: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12 11a1 1 0 1 0 0 2 1 1 0 0 0 0-2z',
  boost: 'M13 2 4 14h7l-1 8 9-12h-7z', me: 'M12 3a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 21a8 8 0 0 1 16 0', play: 'M4 9v6h4l5 4V5L8 9zM16 9a4 4 0 0 1 0 6', abc: 'M4 18l4-12 4 12M5.5 14h5M14 6h4a3 3 0 0 1 0 6h-4zM14 12h5a3 3 0 0 1 0 6h-5z', game: 'M6 8h12a4 4 0 0 1 4 4v1a4 4 0 0 1-7 2.6h-6A4 4 0 0 1 2 13v-1a4 4 0 0 1 4-4zM7 11v3M5.5 12.5h3M16 12h.01M18 14h.01', globe: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18'
};

Object.assign(P, {
  train: 'M6 3h12a2 2 0 0 1 2 2v10a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V5a2 2 0 0 1 2-2zM4 11h16M8 15h.01M16 15h.01M8 18l-2 3M16 18l2 3',
  pin: 'M12 21s-7-6.2-7-11.5a7 7 0 0 1 14 0C19 14.8 12 21 12 21zM12 7a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z',
  bed: 'M3 18V7M3 13h18v5M21 18v-5a3 3 0 0 0-3-3h-7v3M6.5 10.5a1.5 1.5 0 1 0 0 .01',
  shirt: 'M8 3 3 6l2 4 2-1v12h10V9l2 1 2-4-5-3a4 4 0 0 1-8 0z',
  cup: 'M4 8h13v5a6 6 0 0 1-6 6h-1a6 6 0 0 1-6-6zM17 9h1.5a2.5 2.5 0 0 1 0 5H17M8 2v3M12 2v3',
  sun: 'M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12 1v2M12 21v2M4.2 4.2l1.4 1.4M18.4 18.4l1.4 1.4M1 12h2M21 12h2M4.2 19.8l1.4-1.4M18.4 5.6l1.4-1.4',
  bus: 'M5 3h14a1 1 0 0 1 1 1v13H4V4a1 1 0 0 1 1-1zM4 10h16M7 17v3M17 17v3M7.5 13.5h.01M16.5 13.5h.01',
  camera: 'M4 7h3l2-3h6l2 3h3a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1zM12 10a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7z',
  users: 'M9 4a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7zM2 20a7 7 0 0 1 14 0M16 4.5a3.5 3.5 0 0 1 0 6.5M18 14a6 6 0 0 1 4 6',
  case: 'M3 8h18v12H3zM8 8V5a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v3M3 13h18',
  heart: 'M12 20s-8-5-8-11a4.5 4.5 0 0 1 8-2.8A4.5 4.5 0 0 1 20 9c0 6-8 11-8 11z',
  home: 'M3 11 12 3l9 8M5 9.5V21h14V9.5M10 21v-6h4v6',
  phone: 'M7 2h10a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1zM11 18h2',
  cal: 'M4 5h16v16H4zM4 10h16M8 3v4M16 3v4',
  gift: 'M3 9h18v4H3zM5 13h14v8H5zM12 9v12M12 9C10 4 6 5 7.5 8M12 9c2-5 6-4 4.5-1',
  pill: 'M10.5 20.5a5 5 0 0 1-7-7l7-7a5 5 0 0 1 7 7zM7 10l7 7',
  mail: 'M3 6h18v13H3zM3 7l9 6 9-6',
  star: 'M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1-4.4-4.3 6.1-.9z',
  wave: 'M7 11V5.5a1.5 1.5 0 0 1 3 0V10M10 9.5v-6a1.5 1.5 0 0 1 3 0V10M13 6.5a1.5 1.5 0 0 1 3 0V11M16 9a1.5 1.5 0 0 1 3 0v4a8 8 0 0 1-8 8 7 7 0 0 1-5.5-3L3 14.5a1.5 1.5 0 0 1 2.4-1.8L7 14.5',
  scale: 'M12 3v18M7 21h10M4 7h16M4 7l-2.5 6a3 3 0 0 0 5 0zM20 7l-2.5 6a3 3 0 0 0 5 0z',
  ask: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM9.5 9a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.6V14M12 17h.01',
  tag: 'M3 12V4a1 1 0 0 1 1-1h8l9 9-9 9zM7.5 7.5h.01',
  map: 'M9 4 3 6v14l6-2 6 2 6-2V4l-6 2zM9 4v14M15 6v14',
  key: 'M8 14a4 4 0 1 1 0-8 4 4 0 0 1 0 8zM11 10h10M18 10v3M21 10v4',
  leaf: 'M5 19C5 9 11 4 20 4c0 9-5 15-15 15zM5 19l8-8',
  music: 'M9 18V5l12-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM21 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z',
  trophy: 'M8 4h8v5a4 4 0 0 1-8 0zM8 6H4a3 3 0 0 0 4 4M16 6h4a3 3 0 0 1-4 4M12 13v4M8 21h8M9 17h6',
  photo: 'M4 5h16v14H4zM4 16l5-5 4 4 2-2 5 5M15.5 8.5h.01',
  x: 'M6 6l12 12M18 6 6 18',
  edit: 'M4 20l4-1L19 8l-3-3L5 16zM14 6l3 3',
  download: 'M12 3v12M7 10l5 5 5-5M4 20h16',
  upload: 'M12 15V3M7 8l5-5 5 5M4 20h16',
  trash: 'M4 7h16M10 11v6M14 11v6M6 7l1 14h10l1-14M9 7V4h6v3',
  slow: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 12l-4-3',
  bell: 'M6 16V11a6 6 0 0 1 12 0v5l2 2H4zM10 21h4',
  exam: 'M6 3h9l4 4v14H6zM15 3v4h4M9 12h7M9 16h5',
});
const I = (n) => `<svg class="i" viewBox="0 0 24 24"><path d="${P[n] || P.star}"/></svg>`;
/* ---------- small helpers ---------- */
const $ = (s, el = document) => el.querySelector(s);
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const DAY = 86400000;
const pad2 = (n) => String(n).padStart(2, '0');
const dayKey = (t = Date.now()) => { const d = new Date(t); return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`; };
const dayNum = (k) => { const [y, m, d] = k.split('-').map(Number); return Math.round(new Date(y, m - 1, d).getTime() / DAY); };
const addDays = (k, n) => { const [y, m, d] = k.split('-').map(Number); return dayKey(new Date(y, m - 1, d + n).getTime()); };
let SEED = (Date.now() % 2147483646) + 1;
const rnd = () => (SEED = (SEED * 16807) % 2147483647) / 2147483647;
const shuffle = (a) => { a = a.slice(); for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [a[i], a[j]] = [a[j], a[i]]; } return a; };
const pickN = (a, n, not = []) => shuffle(a.filter((x) => !not.includes(x))).slice(0, n);
const uniq = (a) => [...new Set(a)];

/* ---------- language: furigana, romaji, chunks ---------- */
// Japanese text may carry readings: 駅{えき}. Korean text is plain.
const KANJI = /([々一-鿿]+)\{([^}]+)\}/g;
const plain = (s) => String(s).replace(KANJI, '$1');
const kanaOf = (s) => String(s).replace(KANJI, '$2');
const ruby = (s) => esc(s).replace(KANJI, (m, k, r) => (OPT().furi ? `<ruby>${k}<rt>${r}</rt></ruby>` : k));
const K1 = {}; 'あa いi うu えe おo かka きki くku けke こko さsa しshi すsu せse そso たta ちchi つtsu てte とto なna にni ぬnu ねne のno はha ひhi ふfu へhe ほho まma みmi むmu めme もmo やya ゆyu よyo らra りri るru れre ろro わwa をo んn がga ぎgi ぐgu げge ござgo ざza じji ずzu ぜze ぞzo だda ぢji づzu でde どdo ばba びbi ぶbu べbe ぼbo ぱpa ぴpi ぷpu ぺpe ぽpo ぁa ぃi ぅu ぇe ぉo ゔvu'.replace('ござgo', 'ごgo').split(' ').forEach((x) => { K1[x[0]] = x.slice(1); });
const KA = {};
[['き', 'ky'], ['し', 'sh'], ['ち', 'ch'], ['に', 'ny'], ['ひ', 'hy'], ['み', 'my'], ['り', 'ry'], ['ぎ', 'gy'], ['じ', 'j'], ['び', 'by'], ['ぴ', 'py'], ['ぢ', 'j']].forEach(([c, r]) => { KA[c + 'ゃ'] = r + 'a'; KA[c + 'ゅ'] = r + 'u'; KA[c + 'ょ'] = r + 'o'; });
Object.assign(KA, { 'てぃ': 'ti', 'でぃ': 'di', 'ふぁ': 'fa', 'ふぃ': 'fi', 'ふぇ': 'fe', 'ふぉ': 'fo', 'うぃ': 'wi', 'うぇ': 'we', 'うぉ': 'wo', 'しぇ': 'she', 'じぇ': 'je', 'ちぇ': 'che', 'つぁ': 'tsa', 'ゔぁ': 'va', 'でゅ': 'dyu' });
function romaJa(s) {
  s = kanaOf(s).replace(/[ァ-ヶ]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0x60));
  let o = '', dbl = false;
  for (let i = 0; i < s.length; i++) {
    const c = s[i], two = s.slice(i, i + 2);
    let r;
    if (KA[two]) { r = KA[two]; i++; } else if (c === 'っ') { dbl = true; continue; } else if (c === 'ー') { const v = o.match(/[aeiou]$/); r = v ? v[0] : ''; } else if (K1[c] !== undefined) r = K1[c]; else r = { '、': ',', '。': '.', '！': '!', '？': '?', '・': ' ', '　': ' ', '〜': '~' }[c] ?? c;
    if (dbl && r) { r = (r.startsWith('ch') ? 't' : r[0]) + r; dbl = false; }
    const end = s[i + 1] === undefined || /[\s、。！？]/.test(s[i + 1]);
    if (end && i > 0 && !/\s/.test(s[i - 1])) { if (c === 'は') r = ' wa'; else if (c === 'を') r = ' o'; else if (c === 'へ') r = ' e'; }
    if (c === 'ん' && /^[aeiouy]/.test(K1[s[i + 1]] || KA[s.slice(i + 1, i + 3)] || '')) r = "n'";
    o += r;
  }
  return o.replace(/konnichi wa/g, 'konnichiwa').replace(/konban wa/g, 'konbanwa').replace(/(\S)desu/g, '$1 desu').replace(/desuka/g, 'desu ka').replace(/(\S)masu/g, '$1masu').replace(/  +/g, ' ').replace(/ ([,.!?])/g, '$1').trim();
}
const KL = ['g', 'kk', 'n', 'd', 'tt', 'r', 'm', 'b', 'pp', 's', 'ss', '', 'j', 'jj', 'ch', 'k', 't', 'p', 'h'];
const KV = ['a', 'ae', 'ya', 'yae', 'eo', 'e', 'yeo', 'ye', 'o', 'wa', 'wae', 'oe', 'yo', 'u', 'wo', 'we', 'wi', 'yu', 'eu', 'ui', 'i'];
const KT = ['', 'k', 'k', 'k', 'n', 'n', 'n', 't', 'l', 'k', 'm', 'l', 'l', 'l', 'p', 'l', 'm', 'p', 'p', 't', 't', 'ng', 't', 't', 'k', 't', 'p', 't'];
const KT2 = ['', 'g', 'kk', 'ks', 'n', 'nj', 'nh', 'd', 'r', 'lg', 'lm', 'lb', 'ls', 'lt', 'lp', 'lh', 'm', 'b', 'bs', 's', 'ss', 'ng', 'j', 'ch', 'k', 't', 'p', 'h'];
const JAMO = { 'ㄱ': 'g/k', 'ㄲ': 'kk', 'ㄴ': 'n', 'ㄷ': 'd/t', 'ㄸ': 'tt', 'ㄹ': 'r/l', 'ㅁ': 'm', 'ㅂ': 'b/p', 'ㅃ': 'pp', 'ㅅ': 's', 'ㅆ': 'ss', 'ㅇ': 'ng', 'ㅈ': 'j', 'ㅉ': 'jj', 'ㅊ': 'ch', 'ㅋ': 'k', 'ㅌ': 't', 'ㅍ': 'p', 'ㅎ': 'h', 'ㅏ': 'a', 'ㅐ': 'ae', 'ㅑ': 'ya', 'ㅒ': 'yae', 'ㅓ': 'eo', 'ㅔ': 'e', 'ㅕ': 'yeo', 'ㅖ': 'ye', 'ㅗ': 'o', 'ㅘ': 'wa', 'ㅙ': 'wae', 'ㅚ': 'oe', 'ㅛ': 'yo', 'ㅜ': 'u', 'ㅝ': 'wo', 'ㅞ': 'we', 'ㅟ': 'wi', 'ㅠ': 'yu', 'ㅡ': 'eu', 'ㅢ': 'ui', 'ㅣ': 'i' };
function romaKo(s) {
  let o = '';
  for (let i = 0; i < s.length; i++) {
    const n = s.charCodeAt(i) - 0xAC00;
    if (n < 0 || n > 11171) { o += JAMO[s[i]] || s[i]; continue; }
    const L = Math.floor(n / 588), V = Math.floor((n % 588) / 28), T = n % 28;
    const nx = s.charCodeAt(i + 1) - 0xAC00, vowelNext = nx >= 0 && nx <= 11171 && Math.floor(nx / 588) === 11;
    o += KL[L] + KV[V] + (T && vowelNext ? KT2[T] : KT[T]);
  }
  return o;
}
const roma = (s, lang = LANG()) => (lang === 'ko' ? romaKo(plain(s)) : romaJa(s));
// A sentence is written in chunks with spaces between them (beginner spacing, as in Korean). Punctuation stays on its chunk.
const chunks = (s) => String(s).trim().split(/\s+/).filter(Boolean);
const bare = (t) => plain(t).replace(/[、。！？!?,.~〜]/g, '');
const bareR = (t) => String(t).replace(/[、。！？!?,.~〜]/g, '');

/* ---------- the course content ---------- */
// Each content file calls course('ja', 1, `...text...`). The text format:
//   ## n | Stage title | Stage summary
//   # Unit title | icon | Place on the trip
//   k letters (あいうえお, or ㄱ:g ㄴ:n, or 駅:えき:station)
//   L Lesson title        w word | meaning        b block [slot] | English [slot]
//   x example | English   t a tip line            g word | meaning (dictionary only)
//   E Encounter title | who you meet   > their line | English   + good answer | English   - weak answer | English | why
//   S Story title   : speaker | line | English   ? question | right | wrong | wrong
const COURSE = { ja: { stages: [], units: [], dict: {} }, ko: { stages: [], units: [], dict: {} } };
function course(lang, stageNo, text) {
  const C = COURSE[lang], add = (w, e, src) => { const k = plain(w).replace(/[、。！？!?]/g, ''); if (!C.dict[k]) C.dict[k] = { w, e, src }; };
  let st = null, u = null, les = null, enc = null, sto = null, turn = null;
  text.split('\n').forEach((raw, n) => {
    const line = raw.trim(); if (!line || line.startsWith('//')) return;
    const tag = line.match(/^(##|#|[kLwbxtgES>+\-:?])\s*(.*)$/); if (!tag) { console.warn('content', lang, stageNo, n, line); return; }
    const [, t, rest] = tag, f = rest.split('|').map((z) => z.trim());
    if (t === '##') { st = { n: +f[0], title: f[1], sub: f[2] || '', units: [] }; C.stages[st.n - 1] = st; return; }
    if (t === '#') { u = { i: C.units.length, stage: st.n, title: f[0], icon: f[1] || 'star', place: f[2] || '', letters: [], lessons: [], enc: null, story: null }; C.units.push(u); st.units.push(u); les = enc = sto = null; return; }
    if (t === 'k') { rest.split(/\s+/).forEach((tok) => { const p = tok.split(':'); if (p.length === 1 && !/[㐀-鿿]/.test(tok)) [...tok].forEach((c) => u.letters.push({ c })); else u.letters.push({ c: p[0], r: p[1], m: p[2] }); }); return; }
    if (t === 'L') { les = { t: f[0], words: [], block: null, ex: [], tips: [] }; u.lessons.push(les); enc = sto = null; return; }
    if (t === 'w') { if (sto) return add(f[0], f[1], 'story'); les.words.push({ w: f[0], e: f[1] }); add(f[0], f[1], 'lesson'); return; }
    if (t === 'b') { les.block = { p: f[0], e: f[1] }; return; }
    if (t === 'x') { les.ex.push({ s: f[0], e: f[1] }); return; }
    if (t === 't') { les.tips.push(rest); return; }
    if (t === 'g') { add(f[0], f[1], 'gloss'); return; }
    if (t === 'E') { enc = { title: f[0], who: f[1] || '', turns: [] }; u.enc = enc; les = sto = null; return; }
    if (t === '>') { turn = { them: { s: f[0], e: f[1] }, opts: [] }; enc.turns.push(turn); return; }
    if (t === '+' || t === '-') { turn.opts.push({ s: f[0], e: f[1], ok: t === '+', why: f[2] || '' }); return; }
    if (t === 'S') { sto = { title: f[0], lines: [], qs: [] }; u.story = sto; les = enc = null; return; }
    if (t === ':') { sto.lines.push({ who: f[0], s: f[1], e: f[2] }); return; }
    if (t === '?') { sto.qs.push({ q: f[0], a: f[1], wrong: f.slice(2) }); return; }
  });
}
// Every item a lesson teaches, as one list: words, then the block, then its examples.
const itemsOf = (x) => x.words.map((w) => ({ s: w.w, e: w.e, kind: 'w' })).concat(x.ex.map((z) => ({ s: z.s, e: z.e, kind: 'x' })));
// Look a chunk up: the longest known word it starts with, then what is left (a particle or an ending).
const ENDINGS = {
  ja: { 'さん': 'Mr / Ms (after a name)', 'さんです': 'Mr / Ms + is', 'は': 'topic marker: "as for…"', 'が': 'subject marker', 'を': 'object marker', 'に': 'to / at / on (time, place)', 'で': 'at / by / with', 'へ': 'towards', 'も': 'also, too', 'の': '\'s, of', 'と': 'and / with', 'から': 'from / because', 'まで': 'until / to', 'です': 'is / am / are (polite)', 'ですか': 'is it…? (polite question)', 'じゃないです': 'is not', 'でした': 'was', 'か': 'question marker', 'ね': 'right? isn\'t it?', 'よ': 'I tell you', 'より': 'than', 'ます': 'polite verb ending', 'ません': 'polite "not"', 'ました': 'polite past', 'ませんでした': 'polite past "not"', 'ましょう': 'let\'s', 'ませんか': 'won\'t you…?', 'たい': 'want to', 'てください': 'please do', 'ています': 'is doing', 'ごろ': 'around (a time)', 'ぐらい': 'about' },
  ko: { '씨': 'Mr / Ms (after a name)', '은': 'topic marker', '는': 'topic marker', '이': 'subject marker', '가': 'subject marker', '을': 'object marker', '를': 'object marker', '에': 'to / at / in', '에서': 'at / from', '도': 'also, too', '의': '\'s, of', '하고': 'and / with', '와': 'and / with', '과': 'and / with', '부터': 'from', '까지': 'until / to', '이에요': 'is / am / are', '예요': 'is / am / are', '이에요?': 'is it…?', '예요?': 'is it…?', '요': 'polite ending', '보다': 'than', '으로': 'by / towards', '로': 'by / towards', '한테': 'to (a person)', '아요': 'polite verb ending', '어요': 'polite verb ending', '해요': 'do (polite)', '았어요': 'did (past)', '었어요': 'did (past)', '고 싶어요': 'want to', '주세요': 'please (give / do for me)' },
};
function lookup(lang, chunk) {
  const C = COURSE[lang], t = bare(chunk);
  if (C.dict[t]) return { ...C.dict[t], rest: '' };
  for (let n = t.length - 1; n > 0; n--) { const head = t.slice(0, n), d = C.dict[head]; if (d) { const rest = t.slice(n); return { ...d, rest, restE: ENDINGS[lang][rest] || '' }; } }
  return null;
}

/* ---------- memory: FSRS ---------- */
const FW = [0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925, 1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621];
const FSRS = {
  R: (t, s) => Math.pow(1 + (19 / 81) * Math.max(0, t) / s, -0.5),
  ivl: (s, r = 0.9) => (s / (19 / 81)) * (Math.pow(r, 1 / -0.5) - 1),
  d0: (g) => Math.min(10, Math.max(1, FW[4] - Math.exp(FW[5] * (g - 1)) + 1)),
  step(m, g, el) {
    if (!m) return { s: FW[g - 1], d: FSRS.d0(g) };
    const r = FSRS.R(el, m.s);
    const s = g === 1 ? Math.min(m.s, FW[11] * Math.pow(m.d, -FW[12]) * (Math.pow(m.s + 1, FW[13]) - 1) * Math.exp(FW[14] * (1 - r)))
      : m.s * (1 + Math.exp(FW[8]) * (11 - m.d) * Math.pow(m.s, -FW[9]) * (Math.exp(FW[10] * (1 - r)) - 1) * (g === 2 ? FW[15] : 1) * (g === 4 ? FW[16] : 1));
    const d2 = m.d + (-FW[6] * (g - 3)) * (10 - m.d) / 9;
    return { s: Math.max(0.1, s), d: Math.min(10, Math.max(1, FW[7] * FSRS.d0(4) + (1 - FW[7]) * d2)) };
  },
  // minutes until the card comes back, for each answer 1..4 (Again stays in today's session)
  next(c, now = Date.now()) {
    const m = c.reps ? { s: c.s, d: c.d } : null, el = c.last ? (now - c.last) / DAY : 0;
    const d = [1, 2, 3, 4].map((g) => Math.min(365, Math.max(1, Math.round(FSRS.ivl(FSRS.step(m, g, el).s)))));
    d[1] = Math.max(d[0], Math.min(d[1], d[2])); d[2] = Math.max(d[2], d[1] + (m ? 1 : 0)); d[3] = Math.max(d[3], d[2] + 1);
    return [10, d[1] * 1440, d[2] * 1440, d[3] * 1440];
  },
};
const ivlLabel = (min) => (min < 60 ? `${min} min` : min < 1440 * 30 ? `${Math.round(min / 1440)} day${min >= 2880 ? 's' : ''}` : `${Math.round(min / 43200)} mo`);
// Memory levels for the 5-dot strength shown to the learner
const STRENGTH = ['New', 'Learning', 'Familiar', 'Strong', 'Mastered'];
const strengthOf = (c) => (!c.reps ? 0 : c.s < 3 ? 1 : c.s < 10 ? 2 : c.s < 30 ? 3 : 4);

/* ---------- saved state ---------- */
const KEY = 'kotobu.v19';
const freshCourse = () => ({ les: [], enc: [], story: [], rev: [], exam: false, mins: 0, saved: [], seen: 0 });
const fresh = () => ({ v: 19, made: Date.now(), lang: 'ja', theme: 'dark', onboarded: false, goal: 2, name: '', avatar: 'user', photo: '',
  opt: { romaji: true, furi: true, sfx: true, slow: false, remind: false, remindAt: '20:00', voice: 'google' },
  xp: 0, spent: 0, shields: 0, streak: 0, best: 0, last: '', broken: null, freeRestore: '', days: {}, revXp: { d: '', n: 0 }, daily: '',
  c: { ja: freshCourse(), ko: freshCourse() }, cards: {} });
let ST = fresh();
function load() {
  try { const s = JSON.parse(localStorage.getItem(KEY) || 'null'); if (s && s.v === 19) ST = Object.assign(fresh(), s, { opt: Object.assign(fresh().opt, s.opt) }); } catch (e) { /* a fresh start */ }
  ['ja', 'ko'].forEach((l) => { ST.c[l] = Object.assign(freshCourse(), ST.c[l]); });
}
let saveT;
function save() { clearTimeout(saveT); saveT = setTimeout(() => { try { localStorage.setItem(KEY, JSON.stringify(ST)); } catch (e) { /* storage full */ } }, 60); }
const LANG = () => ST.lang, OPT = () => ST.opt, CS = () => ST.c[ST.lang], CO = () => COURSE[ST.lang];
const today = () => dayKey();
const dayRec = (k = today()) => (ST.days[k] = ST.days[k] || { n: 0, xp: 0, m: 0 });

/* progress: how far the learner is in the current course */
const lesDone = (u) => CS().les[u] || 0;
const unitDone = (u) => lesDone(u) >= 5 && !!CS().enc[u];
const stageOfUnit = (u) => CO().units[u].stage;
function unitOpen(u) {
  if (u === 0) return true;
  if (!unitDone(u - 1)) return false;
  const s = stageOfUnit(u); return s === stageOfUnit(u - 1) || !!CS().rev[s - 2];
}
const unitState = (u) => (unitDone(u) ? 'done' : unitOpen(u) ? 'now' : 'lock');
function curUnit() { const n = CO().units.length; for (let u = 0; u < n; u++) if (!unitDone(u)) return unitOpen(u) ? u : Math.max(0, u - 1); return n - 1; }
function curStage() { const u = curUnit(), s = stageOfUnit(u); if (unitDone(u) && !CS().rev[s - 1]) return s; return s; }
const stageDone = (s) => CO().stages[s - 1].units.every((x) => unitDone(x.i));
const lesState = (u, l) => (l < lesDone(u) ? 'done' : l === lesDone(u) && unitOpen(u) ? 'now' : 'lock');

/* XP, level, streak */
function levelOf(xp = ST.xp) { let L = 1, need = 200; while (xp >= need) { xp -= need; L++; need += 50; } return { L, into: xp, need }; }
const spendable = () => ST.xp - ST.spent;
function gainXp(n) { ST.xp += n; dayRec().xp += n; }
// Called when the app opens and before any activity: cover missed days with shields, or break the streak.
function rollover() {
  const t = today();
  if (ST.broken && dayNum(t) - dayNum(ST.broken.day) > 2) ST.broken = null;
  if (!ST.last || ST.streak === 0) return;
  let d = addDays(ST.last, 1);
  while (dayNum(d) < dayNum(t)) {
    if (ST.shields > 0) { ST.shields--; dayRec(d).sh = 1; ST.last = d; } else { ST.broken = { n: ST.streak, day: t }; ST.streak = 0; break; }
    d = addDays(d, 1);
  }
  save();
}
// One study activity today (lesson, encounter, story, review). Returns true when today's flame was just lit.
function studied(kind) {
  rollover();
  const t = today(), rec = dayRec(t), first = ST.last !== t;
  if (kind === 'lesson' || kind === 'enc') rec.n++;
  if (first) {
    ST.streak++; ST.last = t; ST.best = Math.max(ST.best, ST.streak);
    if (ST.streak % 7 === 0 && ST.shields < 2) ST.shields++;
  }
  if (rec.n === ST.goal && (kind === 'lesson' || kind === 'enc') && !rec.goal) { rec.goal = 1; gainXp(10); }
  save();
  return first;
}
const canFreeRestore = () => ST.broken && dayRec().n >= 3 && ST.freeRestore !== today().slice(0, 7);
function restore(free) {
  if (!ST.broken) return false;
  if (!free && spendable() < 1500) return false;
  if (free && !canFreeRestore()) return false;
  if (free) ST.freeRestore = today().slice(0, 7); else ST.spent += 1500;
  let d = addDays(ST.broken.day, -1); // the missed days between become "restored"
  for (let i = 0; i < 3 && !ST.days[d]?.n; i++) { dayRec(d).rs = 1; d = addDays(d, -1); }
  ST.streak += ST.broken.n; ST.best = Math.max(ST.best, ST.streak); ST.broken = null;
  if (!ST.last || dayNum(ST.last) < dayNum(today()) - 1) ST.last = addDays(today(), -1);
  save(); return true;
}

/* memory cards: born from lessons, letters and stories */
const cardId = (lang, kind, key) => `${lang}|${kind}|${key}`;
function addCard(kind, key, data) {
  const id = cardId(LANG(), kind, key);
  if (!ST.cards[id]) ST.cards[id] = { id, k: kind, l: LANG(), x: data, s: 0, d: 0, due: Date.now(), last: 0, reps: 0, lapses: 0 };
  return ST.cards[id];
}
const myCards = (lang = LANG()) => Object.values(ST.cards).filter((c) => c.l === lang);
const dueCards = (lang = LANG(), now = Date.now()) => myCards(lang).filter((c) => c.due <= now).sort((a, b) => a.due - b.due);
function grade(c, g) {
  const now = Date.now(), m = c.reps ? { s: c.s, d: c.d } : null, el = c.last ? (now - c.last) / DAY : 0;
  const n = FSRS.step(m, g, el), mins = FSRS.next(c, now)[g - 1];
  Object.assign(c, { s: n.s, d: n.d, last: now, reps: c.reps + 1, lapses: c.lapses + (g === 1 ? 1 : 0), due: now + mins * 60000 });
  save();
}
const wordsKnown = (lang = LANG()) => myCards(lang).filter((c) => c.k === 'w').length;
// Words strong enough for games (Familiar or better); falls back to every learnt word while the deck is young.
function gameWords() {
  const all = myCards().filter((c) => c.k === 'w'), strong = all.filter((c) => strengthOf(c) >= 2);
  const src = strong.length >= 8 ? strong : all;
  return src.map((c) => ({ s: c.x.s, e: c.x.e }));
}
const learntExamples = () => myCards().filter((c) => c.k === 'x').map((c) => ({ s: c.x.s, e: c.x.e }));

/* ---------- sound: Google voices online, sound effects, the microphone ---------- */
const AUD = new Map();
let audioWarned = false;
// Voices: Google voice (online, default) or the device's own voice (offline: Android TextToSpeech, Windows voices,
// or the browser's speech). When the Google voice can't load, the device voice reads the line instead.
const TTSLANG = { ja: 'ja-JP', ko: 'ko-KR' };
function devSay(q, lang, slow, add) {
  const t = TAURI(), rate = slow ? 0.75 : 1;
  if (t) return t.invoke('plugin:tts|speak', { payload: { text: q, language: TTSLANG[lang], rate, queueMode: add ? 'add' : 'flush' } }).catch(() => { if (!audioWarned) { audioWarned = true; APP && APP.toast(`Your device has no ${lang === 'ko' ? 'Korean' : 'Japanese'} voice. Add one in your phone's text-to-speech settings.`); } });
  const S = window.speechSynthesis; if (!S) return;
  if (!add) S.cancel();
  const u = new SpeechSynthesisUtterance(q); u.lang = TTSLANG[lang]; u.rate = rate;
  const v = S.getVoices().find((x) => x.lang.replace('_', '-').startsWith(lang)); if (v) u.voice = v;
  S.speak(u);
}
function say(text, lang = LANG(), slow = OPT().slow) {
  const q = plain(text).replace(/[\[\]]/g, '').trim(); if (!q) return;
  stopVoice();
  if (OPT().voice === 'device') return devSay(q, lang, slow);
  let a = AUD.get(lang + q);
  if (!a) {
    a = new Audio(`https://translate.google.com/translate_tts?ie=UTF-8&q=${encodeURIComponent(q.slice(0, 190))}&tl=${lang}&client=tw-ob&idx=0&total=1&textlen=${q.length}`);
    a.onerror = () => { AUD.delete(lang + q); if (SAY.cur === a) devSay(q, lang, slow); if (!audioWarned) { audioWarned = true; APP && APP.toast('Offline: using your device\'s voice'); } };
    AUD.set(lang + q, a); if (AUD.size > 80) AUD.delete(AUD.keys().next().value);
  }
  a.playbackRate = slow ? 0.75 : 1; a.currentTime = 0; a.onended = null; SAY.cur = a;
  a.play().catch(() => {});
  return a;
}
// Several lines one after another (a short dialogue).
function sayAll(lines, lang = LANG()) {
  stopVoice(); const L = lines.map((t) => plain(t).trim()).filter(Boolean); if (!L.length) return;
  if (OPT().voice === 'device') return L.forEach((q, i) => devSay(q, lang, OPT().slow, i > 0));
  const run = (i) => { const a = say(L[i], lang); if (a && i + 1 < L.length) { SAY.seq = a; a.onended = () => { if (SAY.cur === a) setTimeout(() => run(i + 1), 350); }; } };
  run(0);
}
const SAY = { cur: null };
function stopVoice() {
  if (SAY.cur) { try { SAY.cur.onended = null; SAY.cur.pause(); } catch (e) { /* */ } SAY.cur = null; }
  if (OPT().voice === 'device') { const t = TAURI(); if (t) t.invoke('plugin:tts|stop').catch(() => {}); else if (window.speechSynthesis) speechSynthesis.cancel(); }
}
const SFX = {};
function sfx(name) {
  if (!OPT().sfx) return;
  try { const a = SFX[name] || (SFX[name] = new Audio(`sfx/${name}.ogg`)); a.volume = 0.6; a.currentTime = 0; a.play().catch(() => {}); } catch (e) { /* no audio */ }
}
const MIC = {
  rec: null, url: '', chunks: [],
  async start(onstop) {
    try {
      const st = await navigator.mediaDevices.getUserMedia({ audio: true });
      const r = new MediaRecorder(st); MIC.rec = r; MIC.chunks = [];
      r.ondataavailable = (e) => MIC.chunks.push(e.data);
      r.onstop = () => { st.getTracks().forEach((t) => t.stop()); if (MIC.url) URL.revokeObjectURL(MIC.url); MIC.url = URL.createObjectURL(new Blob(MIC.chunks, { type: r.mimeType })); MIC.rec = null; onstop(true); };
      r.start(); setTimeout(() => { if (MIC.rec === r && r.state === 'recording') r.stop(); }, 5000);
      return true;
    } catch (e) { onstop(false); return false; }
  },
  stop() { if (MIC.rec && MIC.rec.state === 'recording') MIC.rec.stop(); },
  play() { if (MIC.url) new Audio(MIC.url).play().catch(() => {}); },
};

/* ---------- the shell (Tauri) for files and the reminder ---------- */
const TAURI = () => window.__TAURI_INTERNALS__;
async function saveFile(name, text) {
  const t = TAURI(); if (t) return t.invoke('save_backup', { name, text });
  const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([text], { type: 'application/json' })); a.download = name; a.click(); return name;
}
function pickFile(accept) {
  return new Promise((ok) => { const i = document.createElement('input'); i.type = 'file'; i.accept = accept; i.onchange = () => ok(i.files[0] || null); i.oncancel = () => ok(null); i.click(); });
}
async function pickPhoto() {
  const f = await pickFile('image/png,image/jpeg,image/webp'); if (!f) return '';
  return new Promise((ok) => { const img = new Image(); img.onload = () => { const n = 256, c = document.createElement('canvas'); c.width = c.height = n; const s = Math.min(img.naturalWidth, img.naturalHeight), g = c.getContext('2d'); g.imageSmoothingQuality = 'high'; g.drawImage(img, (img.naturalWidth - s) / 2, (img.naturalHeight - s) / 2, s, s, 0, 0, n, n); URL.revokeObjectURL(img.src); ok(c.toDataURL('image/jpeg', 0.86)); }; img.onerror = () => ok(''); img.src = URL.createObjectURL(f); });
}
const isAndroid = () => /Android/i.test(navigator.userAgent);
function setReminder() {
  const t = TAURI(); if (!t || !isAndroid()) return;
  t.invoke('set_reminder', { time: OPT().remind ? OPT().remindAt : '', title: 'Kotobu', body: ST.streak ? `Keep your ${ST.streak}-day streak going. One lesson is about 5 minutes.` : 'One lesson is about 5 minutes. Ready?' }).catch(() => {});
}
