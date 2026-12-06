// The six games (Beta 10), as David approved them in the preview: Karuta Duel, Tile Drop, Sushi Rush,
// Last Train, Memory Pairs and Lightning 60. Plain DOM and one requestAnimationFrame loop per game,
// moving things with transform and opacity only (cheap on Android). Words, labels, the voice and the
// end-of-round XP all come from Rust; this file only runs the game.
let G = null; // the running game: { alive, raf, timers }
let root = null, W = [], L = {}, OPT = {}, SPEAK = null, DONE = null, QUIT = null, ANS = null, run = 0;

const shuffle = a => { a = a.slice(); for (let i = a.length - 1; i > 0; i--) { const j = Math.random() * (i + 1) | 0; [a[i], a[j]] = [a[j], a[i]]; } return a; };
const pick = a => a[Math.random() * a.length | 0];
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const $ = s => root && root.querySelector(s);
const $$ = s => root ? [...root.querySelectorAll(s)] : [];
const tr = (k, v = {}) => Object.entries(v).reduce((s, [a, b]) => s.split('{' + a + '}').join(b), L[k] || k);
const store = {
  get(k, d) { try { const v = localStorage.getItem(k); return v == null ? d : JSON.parse(v); } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem(k, JSON.stringify(v)); } catch (e) {} },
};
const bestKey = (lang, id) => 'kotobu.best.' + lang + '.' + id;
const speak = t => { try { SPEAK && SPEAK(t); } catch (e) {} };
// the app's own recorded sounds (sfx.rs); a right answer always chimes at the same pitch
// Beta 16: every answer on a word reaches the word's one memory (the app keeps the first answer per word)
const mark = (w, ok) => { try { w && w.id && ANS && ANS(w.id, !!ok); } catch (e) {} };
const cue = (n, s) => { try { window.__kotobuCue && window.__kotobuCue(n, s); } catch (e) {} };
const sfx = {
  good: () => { cue('correct'); run++; },
  bad: () => { cue('wrong'); run = 0; },
  tap: () => cue('flip'),
  win: () => { cue('complete'); run = 0; },
};
const IC = {
  sound: '<svg class="i" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5 6 9H3v6h3l5 4z" fill="currentColor"/><path d="M15.5 8.5a5 5 0 0 1 0 7M18.5 5.5a9 9 0 0 1 0 13"/></svg>',
  x: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M6 6l12 12M18 6 6 18"/></svg>',
};

const WORDS = {
  ja: { karuta: ['ね','は','す','き'], tiles: ['や','ま','か'], sushi: 'さけ', order: 'salmon', board: ['しぶや','23:58','2'], pair: ['いぬ','dog'], quiz: 'みず' },
  ko: { karuta: ['네','물','집','밥'], tiles: ['바','다','가'], sushi: '연어', order: 'salmon', board: ['서울역','23:58','2'], pair: ['개','dog'], quiz: '물' },
};
const T = (x,y,s,c,txt,extra='') => `<text x="${x}" y="${y}" font-size="${s}" fill="${c}" text-anchor="middle" font-family="var(--font-jp)" font-weight="700" ${extra}>${txt}</text>`;
const card = (x,y,r,ch,hl) => `<g transform="translate(${x} ${y}) rotate(${r})"><rect x="-17" y="-24" width="34" height="48" rx="2" fill="var(--card)" stroke="${hl?'var(--acc)':'var(--card-line)'}" stroke-width="${hl?2.5:1}"/><rect x="-13" y="-20" width="26" height="40" fill="none" stroke="var(--card-line)" stroke-width=".6"/>${T(0,7,18,'#17171A',ch)}</g>`;
const sleeve = '#2B2F35';

const ART = {
  karuta: w => `<svg viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice">
    <rect width="320" height="150" fill="var(--tatami)"/>
    <g stroke="var(--tatami-line)" stroke-width="1">${Array.from({length:40},(_,i)=>`<line x1="0" y1="${i*4}" x2="320" y2="${i*4}"/>`).join('')}</g>
    <rect y="0" width="320" height="9" fill="var(--tatami-edge)"/><rect y="141" width="320" height="9" fill="var(--tatami-edge)"/>
    <g fill="none" stroke="var(--card)" stroke-opacity=".5" stroke-width="1"><path d="M0 4.5h320M0 145.5h320" stroke-dasharray="6 5"/></g>
    <g filter="drop-shadow(0 2px 2px var(--shadow))">
      ${card(70,92,-9,w.karuta[1])}${card(118,80,4,w.karuta[2])}${card(208,84,-4,w.karuta[3])}${card(254,96,10,w.karuta[1])}
      ${card(162,88,0,w.karuta[0],true)}
    </g>
    <g class="mv m-rival"><path d="M232 -4 C228 18 214 30 200 36 L190 28 C204 20 212 8 214 -4Z" fill="#6E6E76"/><ellipse cx="194" cy="33" rx="10" ry="7" fill="#E6CDB4"/></g>
    <g class="mv m-slap"><path d="M118 160 C120 134 134 120 150 112 L160 122 C146 130 138 142 136 160Z" fill="${sleeve}"/><path d="M146 110 c6 -8 18 -10 24 -4 c4 4 2 10 -4 13 l-14 6 c-6 2 -9 -9 -6 -15z" fill="#E6CDB4"/></g>
    <g stroke="var(--acc)" stroke-width="2" stroke-linecap="round"><path d="M182 62l8 -6M186 74l10 -2M138 62l-8 -6"/></g>
    <g transform="translate(40 30)"><rect x="-22" y="-12" width="44" height="24" rx="12" fill="var(--surface)" stroke="var(--line)"/><path d="M-10 -4v8M-5 -7v14M0 -3v6M5 -6v12M10 -2v4" stroke="var(--text)" stroke-width="2" stroke-linecap="round" class="mv m-blink"/></g>
  </svg>`,

  tiles: w => `<svg viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice">
    <defs><linearGradient id="tsky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--sky2)"/><stop offset="1" stop-color="var(--sky)"/></linearGradient></defs>
    <rect width="320" height="150" fill="url(#tsky)"/>
    <g stroke="var(--line)" stroke-dasharray="2 5"><path d="M110 0v118M160 0v118M210 0v118"/></g>
    <g class="mv m-fall"><path d="M210 4v22" stroke="var(--acc)" stroke-width="5" stroke-linecap="round" opacity=".35"/><rect x="194" y="28" width="32" height="32" rx="3" fill="var(--surface)" stroke="var(--text)" stroke-width="1.5"/>${T(210,51,18,'var(--text)',w.tiles[2])}</g>
    <g class="mv m-fall" style="animation-delay:-1.2s"><rect x="94" y="12" width="32" height="32" rx="3" fill="var(--surface)" stroke="var(--line)" stroke-width="1.5"/>${T(110,35,18,'var(--faint)',w.karuta[1])}</g>
    <rect x="60" y="118" width="200" height="22" fill="var(--surface)" stroke="var(--line)"/>
    <rect x="94" y="84" width="32" height="32" rx="3" fill="var(--text)"/>${T(110,107,18,'var(--bg)',w.tiles[0])}
    <rect x="144" y="84" width="32" height="32" rx="3" fill="var(--acc)"/>${T(160,107,18,'#FFF8EE',w.tiles[1])}
    <rect x="194" y="84" width="32" height="32" rx="3" fill="none" stroke="var(--faint)" stroke-dasharray="4 3"/>
    <g font-family="Manrope, sans-serif" font-weight="800" font-size="10" fill="var(--faint)" text-anchor="middle"><text x="110" y="133">1</text><text x="160" y="133">2</text><text x="210" y="133">3</text></g>
    <g transform="translate(278 30)"><circle r="16" fill="var(--surface)" stroke="var(--line)"/><text y="5" text-anchor="middle" font-family="Manrope, sans-serif" font-weight="800" font-size="13" fill="var(--acc)">×3</text></g>
  </svg>`,

  sushi: w => { const plate = (x,rim,top) => `<g transform="translate(${x} 92)"><ellipse rx="27" ry="10" cy="6" fill="var(--shadow)"/><ellipse rx="27" ry="11" fill="#FBF8F1" stroke="${rim}" stroke-width="4"/>${top}</g>`;
    const nigiri = c => `<rect x="-14" y="-10" width="28" height="12" rx="6" fill="var(--rice)" stroke="#E5DFD2"/><path d="M-16 -9 q16 -10 32 0 q-16 6 -32 0z" fill="${c}"/>`;
    const maki = `<g><rect x="-17" y="-12" width="14" height="14" rx="3" fill="var(--nori)"/><circle cx="-10" cy="-7" r="4.5" fill="var(--rice)"/><circle cx="-10" cy="-7" r="2" fill="var(--cucumber)"/><rect x="2" y="-12" width="14" height="14" rx="3" fill="var(--nori)"/><circle cx="9" cy="-7" r="4.5" fill="var(--rice)"/><circle cx="9" cy="-7" r="2" fill="var(--salmon)"/></g>`;
    const tam = `<rect x="-14" y="-10" width="28" height="12" rx="6" fill="var(--rice)"/><rect x="-15" y="-17" width="30" height="10" rx="2" fill="var(--tamago)"/><rect x="-3" y="-17" width="6" height="18" fill="var(--nori)"/>`;
    const set = (o) => plate(o+30,'var(--plate-b)',tam)+plate(o+110,'var(--plate-r)',nigiri('var(--salmon)'))+plate(o+190,'var(--plate-g)',maki)+plate(o+270,'var(--plate-b)',nigiri('var(--salmon)'));
    return `<svg viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice">
    <rect width="320" height="150" fill="var(--wood)"/><g stroke="var(--wood2)" stroke-width="1.2" fill="none"><path d="M0 18c80 -6 160 6 320 -2M0 34c90 6 200 -6 320 2"/></g>
    <rect y="66" width="320" height="56" fill="var(--belt)"/><rect y="66" width="320" height="4" fill="var(--belt2)"/><rect y="118" width="320" height="4" fill="var(--belt2)"/>
    <g class="m-belt"><g stroke="var(--belt2)" stroke-width="2">${Array.from({length:30},(_,i)=>`<line x1="${i*16}" y1="72" x2="${i*16}" y2="116"/>`).join('')}</g>${set(0)}${set(320)}</g>
    <rect y="122" width="320" height="28" fill="var(--wood2)"/>
    <g transform="translate(232 12)"><rect width="78" height="44" rx="3" fill="#FBF8F1" stroke="var(--line)"/><path d="M14 44l-4 9 12 -9" fill="#FBF8F1" stroke="var(--line)"/><text x="39" y="22" text-anchor="middle" font-family="var(--font-jp)" font-weight="700" font-size="15" fill="#17171A">${w.sushi}</text><text x="39" y="36" text-anchor="middle" font-family="Manrope, sans-serif" font-weight="600" font-size="9" fill="#6E6E76">order</text></g>
    <g transform="translate(110 92)" class="mv m-pop"><ellipse rx="34" ry="16" fill="none" stroke="var(--acc)" stroke-width="2" stroke-dasharray="5 4"/></g>
    <g transform="translate(40 40)" font-family="Manrope, sans-serif" font-weight="800"><circle r="15" fill="#FBF8F1" stroke="var(--line)"/><text y="4" text-anchor="middle" font-size="12" fill="var(--acc)">♥3</text></g>
  </svg>`; },

  listening: w => `<svg viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice">
    <defs><linearGradient id="nsky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--night)"/><stop offset="1" stop-color="var(--night2)"/></linearGradient></defs>
    <rect width="320" height="150" fill="url(#nsky)"/>
    <g fill="#FFFFFF" opacity=".5"><circle cx="40" cy="20" r="1"/><circle cx="120" cy="12" r="1"/><circle cx="270" cy="24" r="1.2"/><circle cx="300" cy="10" r=".8"/></g>
        <g transform="translate(26 18)"><rect width="168" height="40" rx="2" fill="var(--board)" stroke="#3A4048"/>
      <text x="12" y="17" font-family="Manrope, sans-serif" font-weight="800" font-size="10" fill="var(--amber)">${w.board[1]}</text>
      <text x="12" y="33" font-family="var(--font-jp)" font-weight="700" font-size="13" fill="var(--amber)" class="mv m-blink">${w.board[0]}</text>
      <rect x="126" y="8" width="32" height="24" rx="2" fill="var(--acc)"/><text x="142" y="25" text-anchor="middle" font-family="Manrope, sans-serif" font-weight="800" font-size="15" fill="#FFF8EE">${w.board[2]}</text></g>
    <line x1="60" y1="0" x2="60" y2="18" stroke="#6E747B"/><line x1="160" y1="0" x2="160" y2="18" stroke="#6E747B"/>
    <g class="mv m-arrive"><rect x="60" y="72" width="300" height="44" rx="10" fill="var(--train)"/><rect x="60" y="104" width="300" height="5" fill="var(--stripe)"/>
      <g fill="var(--win)">${[0,1,2,3,4,5,6].map(i=>`<rect x="${82+i*38}" y="80" width="26" height="16" rx="2"/>`).join('')}</g>
      <path d="M60 82 q-14 4 -16 22 l16 4z" fill="var(--train)"/><circle cx="50" cy="100" r="2.5" fill="var(--amber)"/></g>
    <rect y="116" width="320" height="34" fill="#8B8F93" opacity=".55"/><rect y="116" width="320" height="4" fill="var(--amber)" opacity=".7"/>
    <g transform="translate(274 38)" font-family="Manrope, sans-serif"><circle r="16" fill="none" stroke="#F1EFE9" stroke-opacity=".6" stroke-width="1.5"/><path d="M-6 -5h4l6 -5v20l-6 -5h-4z" fill="#F1EFE9"/><path d="M8 -5q4 5 0 10" stroke="#F1EFE9" fill="none" stroke-width="1.5" class="mv m-blink"/></g>
  </svg>`,

  match: w => { const back = (x,y) => `<g transform="translate(${x} ${y})"><rect x="-19" y="-26" width="38" height="52" rx="3" fill="var(--back)"/><g fill="none" stroke="var(--back-line)" stroke-width="1.2">${[-14,-2,10,22].map(cy=>`<path d="M-15 ${cy} a6 6 0 0 1 12 0 a6 6 0 0 1 12 0 a6 6 0 0 1 12 0"/>`).join('')}</g><rect x="-19" y="-26" width="38" height="52" rx="3" fill="none" stroke="var(--back-line)"/></g>`;
    const face = (x,y,txt,jp,cls='') => `<g transform="translate(${x} ${y})"><g class="${cls}"><rect x="-19" y="-26" width="38" height="52" rx="3" fill="var(--surface)" stroke="var(--good)" stroke-width="2.5"/><text y="${jp?6:4}" text-anchor="middle" font-family="${jp?'var(--font-jp)':'Manrope, sans-serif'}" font-weight="700" font-size="${jp?14:11}" fill="var(--text)">${txt}</text></g></g>`;
    return `<svg viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice">
    <rect width="320" height="150" fill="var(--surface-2)"/>
    ${back(45,46)}${back(91,46)}${back(229,46)}${back(275,46)}${back(45,106)}${back(137,106)}${back(183,106)}${back(275,106)}
    ${face(137,46,w.pair[0],true)}${face(183,46,w.pair[1],false,'mv m-flip')}
    <path d="M139 74 q21 14 42 0" fill="none" stroke="var(--good)" stroke-width="2" stroke-dasharray="3 3"/>
    <g transform="translate(160 82)"><circle r="9" fill="var(--good)"/><path d="M-4 0l3 3 5 -6" stroke="#FFFFFF" stroke-width="2" fill="none" stroke-linecap="round"/></g>
    <g transform="translate(91 106)"><rect x="-19" y="-26" width="38" height="52" rx="3" fill="none" stroke="var(--line)" stroke-dasharray="4 3"/></g>
    <g transform="translate(229 106)"><rect x="-19" y="-26" width="38" height="52" rx="3" fill="none" stroke="var(--line)" stroke-dasharray="4 3"/></g>
  </svg>`; },

  quiz: w => `<svg viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice">
    <rect width="320" height="150" fill="var(--surface-2)"/>
    <circle cx="160" cy="75" r="44" fill="var(--surface)"/>
    <path d="M160 31 a44 44 0 1 1 -2 0" fill="none" stroke="var(--text)" stroke-opacity=".12" stroke-width="10" stroke-linecap="round"/>
    <circle cx="160" cy="75" r="44" fill="none" stroke="var(--acc)" stroke-width="10" stroke-linecap="round" stroke-dasharray="200 76" transform="rotate(-90 160 75)" class="m-sweep"/>
    <text x="160" y="84" text-anchor="middle" font-family="var(--font-title)" font-weight="700" font-size="30" fill="var(--text)">60</text>
    <path d="M232 30 l-12 24 h10 l-8 22 20 -28 h-10 l8 -18z" fill="var(--amber)" stroke="#17171A" stroke-width="1" stroke-linejoin="round" class="mv m-pop"/>
    <g font-family="Manrope, sans-serif" font-weight="800" font-size="11">
      <g transform="translate(58 46) rotate(-6)"><rect x="-30" y="-13" width="60" height="26" rx="13" fill="var(--surface)" stroke="var(--good)" stroke-width="2"/><text y="4" text-anchor="middle" fill="var(--text)">water</text></g>
      <g transform="translate(64 104) rotate(4)" opacity=".55"><rect x="-26" y="-13" width="52" height="26" rx="13" fill="var(--surface)" stroke="var(--line)"/><text y="4" text-anchor="middle" fill="var(--dim)">fire</text></g>
      <g transform="translate(262 104) rotate(-3)"><rect x="-30" y="-13" width="60" height="26" rx="13" fill="var(--surface)" stroke="var(--line)"/>${T(0,5,14,'var(--text)',w.quiz)}</g>
    </g>
    <g transform="translate(270 44)"><text text-anchor="middle" font-family="Manrope, sans-serif" font-weight="800" font-size="12" fill="var(--acc)">+12</text></g>
  </svg>`,
};
/** The little picture on a game's card in the Play tab. */
export function art(id, lang) {
  const f = ART[id];
  return f ? f(WORDS[lang === 'ko' ? 'ko' : 'ja']) : '';
}

/** The learner's best score in a game, 0 when never played. */
export function best(lang, id) { return store.get(bestKey(lang, id), 0) | 0; }

/** Stop whatever game is running (leaving the screen). */
export function stop() {
  if (!G) return;
  G.alive = false;
  cancelAnimationFrame(G.raf);
  G.timers.forEach(t => { clearTimeout(t); clearInterval(t); });
  G = null;
}

/**
 * Start a game in `el`.
 * words: [{f: front, m: meaning, t: letters to build (kana or hangul)}]
 * opt: {id, lang, labels}
 * say(text): the Kotobu voice; done(score, stars) -> XP the round paid; quit(): back to the Play tab;
 * ans(id, right): Beta 16, one answer on a word, for the word's one memory.
 */
export function start(el, words, opt, say, done, quit, ans) {
  stop();
  root = el; W = words; OPT = opt; L = opt.labels || {}; SPEAK = say; DONE = done; QUIT = quit; ANS = ans; run = 0;
  intro();
}

const INFO = {
  karuta: ['karuta.name', 'karuta.d', ['karuta.r1', 'karuta.r2', 'karuta.r3']],
  tiles: ['tiles.name', 'tiles.d', ['tiles.r1', 'tiles.r2', 'tiles.r3']],
  sushi: ['sushi.name', 'sushi.d', ['sushi.r1', 'sushi.r2', 'sushi.r3']],
  listening: ['train.name', 'train.d', ['train.r1', 'train.r2', 'train.r3']],
  match: ['memory.name', 'memory.d', ['memory.r1', 'memory.r2', 'memory.r3']],
  quiz: ['light.name', 'light.d', ['light.r1', 'light.r2', 'light.r3']],
};

function intro() {
  stop();
  const [n, d, rules] = INFO[OPT.id] || INFO.quiz;
  root.innerHTML = `<div class="g-game" id="game"><div class="g-start"><div class="g-art">${art(OPT.id, OPT.lang)}</div><p class="eyebrow">${esc(tr('Game'))}</p><h2 class="t">${esc(tr(n))}</h2><p>${esc(tr(d))}</p><ul>${rules.map(r => `<li>${esc(tr(r))}</li>`).join('')}</ul><button class="btn" id="go">${esc(tr('Play'))}</button><button class="btn ghost" id="back">${esc(tr('Back to games'))}</button></div></div>`;
  $('#go').onclick = () => { sfx.tap(); ({ karuta, tiles, sushi, listening, match, quiz })[OPT.id]?.(); };
  $('#back').onclick = () => { stop(); QUIT && QUIT(); };
}

function newG() { stop(); G = { alive: true, raf: 0, timers: [] }; return G; }
function after(ms, f) { const g = G; const t = setTimeout(() => { if (G && G === g && G.alive) f(); }, ms); G.timers.push(t); return t; }
function hud({ hearts = null, score = 0, combo = '', extra = '' } = {}) {
  return `<div class="g-hud"><button class="chip round" id="gq" aria-label="${esc(tr('Quit game'))}">${IC.x}</button><div class="g-mid">${hearts != null ? '<span class="g-hearts" id="hearts"></span>' : ''}${extra}</div><div class="g-right"><span class="g-combo" id="combo">${combo}</span><span class="g-score" id="score">${score}</span></div></div>`;
}
function wireQuit() { $('#gq').onclick = () => { stop(); QUIT && QUIT(); }; }
function setHearts(n) { const h = $('#hearts'); if (h) h.innerHTML = [0, 1, 2].map(i => `<i class="${i < n ? '' : 'off'}"></i>`).join(''); }
function popAt(el, txt) {
  const a = $('#game'); if (!a || !el) return;
  const r = el.getBoundingClientRect(), q = a.getBoundingClientRect();
  const p = document.createElement('div'); p.className = 'g-pop'; p.textContent = txt;
  p.style.left = (r.left - q.left + r.width / 2 - 14) + 'px'; p.style.top = (r.top - q.top) + 'px';
  a.appendChild(p); setTimeout(() => p.remove(), 700);
}
function shake(el) { if (!el) return; el.classList.remove('g-shake'); void el.offsetWidth; el.classList.add('g-shake'); setTimeout(() => el.classList.remove('g-shake'), 320); }
function endGame(score, stars, line) {
  const id = OPT.id;
  stop(); sfx.win();
  const key = bestKey(OPT.lang, id), before = store.get(key, 0), nb = score > before;
  if (nb) store.set(key, score);
  let xp = 0; try { xp = DONE ? (DONE(score, stars) | 0) : 0; } catch (e) {}
  const title = stars === 3 ? 'Perfect' : stars === 2 ? 'Great run' : stars === 1 ? 'Nice try' : 'Round over';
  $('#game').insertAdjacentHTML('beforeend', `<div class="g-end"><div class="g-stars">${[0, 1, 2].map(i => `<i class="${i < stars ? 'on' : ''}"></i>`).join('')}</div><h2 class="t">${esc(tr(title))}</h2><p>${esc(line)}</p><div class="g-stats"><div><b>${score}</b><span>${esc(tr('score'))}</span></div><div><b>${nb && before > 0 ? esc(tr('New')) : Math.max(before, score)}</b><span>${esc(tr('best'))}</span></div><div><b>+${xp}</b><span>XP</span></div></div><div class="g-row"><button class="btn ghost" id="eb">${esc(tr('Games'))}</button><button class="btn" id="ea">${esc(tr('Play again'))}</button></div></div>`);
  $('#eb').onclick = () => { QUIT && QUIT(); };
  $('#ea').onclick = () => { run = 0; intro(); };
}
const short = (n, list = W) => { const s = list.filter(w => [...w.f].length <= n); return s.length >= 4 ? s : list; };
const others = (t, n) => shuffle(W.filter(w => w !== t && w.m !== t.m && w.f !== t.f)).slice(0, n);
// Beta 16c: words grow on big screens (same rule as the CSS media query for games)
const bigScreen = () => innerWidth >= 720 && innerHeight >= 640 ? 1.4 : 1;
const fitSize = (s, base, min) => Math.round(bigScreen() * Math.max(min, Math.min(base, Math.floor(base * 4 / Math.max(4, [...s].length)))));

/* --- Karuta Duel: hear a word, grab its card before the rival --- */
function karuta() {
  newG();
  let me = 0, rv = 0, hearts = 3, round = 0, target = null, lock = false, speed = 4200;
  const cards = shuffle(short(6)).slice(0, 9);
  const ko = OPT.lang === 'ko';
  $('#game').innerHTML = hud({ hearts: 3, score: 0 }) + `<div class="g-rival"><span>${esc(tr('You'))} <b id="me">0</b></span><span id="hint">${esc(tr('Listen…'))}</span><span>${esc(tr('Rival'))} <b id="rv">0</b></span></div><div class="g-timer"><i id="tm"></i></div><div class="g-arena g-k"><div class="g-tatami"></div><div class="g-kgrid${ko ? ' h' : ''}" id="kg">${cards.map((c, i) => `<button class="g-kcard" lang="${OPT.lang}" data-i="${i}" style="font-size:${fitSize(c.f, 22, 14)}px">${esc(c.f)}</button>`).join('')}</div></div><div class="g-foot"><button class="say" id="rep" aria-label="${esc(tr('Hear again'))}">${IC.sound}</button></div>`;
  wireQuit(); setHearts(3);
  $('#rep').onclick = () => target != null && speak(cards[target].f);
  const live = () => $$('.g-kcard:not(.got):not(.rival):not(.gone)').map(b => +b.dataset.i);
  function deal() {
    if (me >= 6 || rv >= 6 || hearts <= 0) return finish();
    const l = live(); if (l.length < 2) return finish();
    target = pick(l); lock = false; round++;
    $('#hint').textContent = tr('Listen…'); speak(cards[target].f);
    const tm = $('#tm'), t0 = performance.now(); speed = Math.max(1900, 4200 - round * 260);
    (function tick() { if (!G || !G.alive || lock) return; const k = Math.min(1, (performance.now() - t0) / speed); tm.style.transform = `scaleX(${1 - k})`; if (k >= 1) { rivalTakes(); return; } G.raf = requestAnimationFrame(tick); })();
  }
  function rivalTakes() {
    lock = true;
    const b = $(`.g-kcard[data-i="${target}"]`); b.classList.add('rival'); rv++; $('#rv').textContent = rv; sfx.bad(); mark(cards[target], false);
    $('#hint').textContent = tr('Rival took {w}', { w: cards[target].f });
    after(900, () => { b.classList.add('gone'); deal(); });
  }
  $$('.g-kcard').forEach(b => b.onclick = () => {
    if (lock || target == null || b.classList.contains('got')) return;
    const i = +b.dataset.i;
    if (i === target) {
      lock = true; cancelAnimationFrame(G.raf); b.classList.add('got'); me++;
      $('#me').textContent = me; $('#score').textContent = me * 100; popAt(b, '+100'); sfx.good(); mark(cards[i], true);
      $('#hint').textContent = `${cards[i].f} · ${cards[i].m}`;
      after(800, () => { b.classList.add('gone'); deal(); });
    } else {
      hearts--; setHearts(hearts); shake(b); sfx.bad(); mark(cards[target], false);
      if (hearts <= 0) { lock = true; finish(); }
    }
  });
  function finish() {
    endGame(me * 100, me >= 6 && hearts === 3 ? 3 : me > rv ? 2 : me > 0 ? 1 : 0,
      me > rv ? tr('You beat the rival {a} to {b}.', { a: me, b: rv }) : tr('The rival won {b} to {a}. Rematch?', { a: me, b: rv }));
  }
  after(600, deal);
}

/* --- Tile Drop: catch the falling letters in order --- */
const KANA = 'あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわん';
const HANGUL = '가나다라마바사아자차카타파하고노도로모보소오조호구누두루무부수우주후기니디리미비시이지히거너더러머버서어저허';
function tiles() {
  newG();
  let hearts = 3, score = 0, wi = 0, word, need, got, falling = [], speed = 40, last = 0, spawnT = 0, built = 0;
  const pool = (OPT.lang === 'ko' ? HANGUL : KANA).split('');
  let words = W.filter(w => { const n = [...w.t].length; return n >= 2 && n <= 4; });
  if (words.length < 3) words = W.filter(w => [...w.t].length <= 5);
  if (!words.length) words = W;
  words = shuffle(words);
  $('#game').innerHTML = hud({ hearts: 3, score: 0 }) + `<div class="g-prompt"><span class="q">${esc(tr('Build the word for'))}</span><span class="g-w" id="wm"></span><div class="g-built" id="bt" lang="${OPT.lang}"></div></div><div class="g-arena" id="ar"><div class="g-ground"></div></div>`;
  wireQuit(); setHearts(3);
  const ar = $('#ar');
  function nextWord() {
    word = words[wi++ % words.length]; need = [...word.t]; got = 0;
    $('#wm').textContent = word.m; $('#bt').innerHTML = need.map(() => '<span></span>').join('');
    falling.forEach(t => t.el.remove()); falling = []; spawnT = 0;
  }
  function spawn() {
    const w2 = ar.clientWidth;
    const ch = Math.random() < .55 ? need[got] : pick(pool);
    const el = document.createElement('button'); el.className = 'g-fall'; el.lang = OPT.lang; el.textContent = ch;
    const x = 8 + Math.random() * Math.max(10, w2 - 80);
    const t = { el, ch, x, y: -56 }; el.style.transform = `translate(${x}px,-56px)`;
    el.onpointerdown = e => { e.preventDefault(); hit(t); };
    ar.appendChild(el); falling.push(t);
  }
  function hit(t) {
    if (t.dead || !G) return;
    if (t.ch === need[got]) {
      t.dead = true; t.el.classList.add('hit'); setTimeout(() => t.el.remove(), 200);
      const s = $('#bt').children[got]; s.textContent = t.ch; s.classList.add('f');
      got++; score += 10; sfx.tap();
      if (got === need.length) { score += 50; built++; speed += 6; sfx.good(); mark(word, true); popAt($('#bt'), '+50'); speak(word.f); after(500, nextWord); }
      $('#score').textContent = score;
    } else {
      hearts--; setHearts(hearts); sfx.bad(); shake(t.el);
      if (hearts <= 0) return finish();
    }
  }
  function loop(ts) {
    if (!G || !G.alive) return;
    const dt = last ? Math.min(50, ts - last) / 1000 : 0; last = ts; spawnT -= dt;
    if (spawnT <= 0 && got < need.length) { spawn(); spawnT = Math.max(.45, 1.1 - speed / 200); }
    const H = ar.clientHeight;
    for (const t of falling) {
      if (t.dead) continue;
      t.y += speed * dt * 2.2; t.el.style.transform = `translate(${t.x}px,${t.y}px)`;
      if (t.y > H - 52) {
        t.dead = true; t.el.remove();
        if (t.ch === need[got]) { hearts--; setHearts(hearts); sfx.bad(); if (hearts <= 0) return finish(); }
      }
    }
    falling = falling.filter(t => !t.dead || t.el.isConnected);
    G.raf = requestAnimationFrame(loop);
  }
  function finish() { endGame(score, score >= 400 ? 3 : score >= 200 ? 2 : score >= 60 ? 1 : 0, tr('Words built: {n}', { n: built })); }
  nextWord(); G.raf = requestAnimationFrame(loop);
}

/* --- Sushi Rush: tap the ordered plate as it rolls by --- */
function sushi() {
  newG();
  let hearts = 3, score = 0, combo = 0, speed = 60, plates = [], order = null, last = 0, spawnT = 0, served = 0;
  const list = short(5);
  $('#game').innerHTML = hud({ hearts: 3, score: 0 }) + `<div class="g-arena" id="ar"><div class="g-order"><span><span class="eyebrow">${esc(tr('Order'))}</span><br><b id="ord"></b></span><button class="say" id="rep" aria-label="${esc(tr('Hear again'))}">${IC.sound}</button></div><div class="g-belt" id="belt"></div><div class="g-chef" id="chef">${esc(tr('Tap the right plate as it passes'))}</div></div>`;
  wireQuit(); setHearts(3);
  const ar = $('#ar'), belt = $('#belt');
  function newOrder() { order = pick(list); $('#ord').textContent = order.m; $('#rep').onclick = () => speak(order.f); }
  function spawn() {
    const want = !plates.some(p => p.w === order && !p.dead) && Math.random() < .5;
    const w = want ? order : pick(list);
    const el = document.createElement('button'); el.className = 'g-plate b' + (1 + (Math.random() * 3 | 0));
    el.innerHTML = `<span class="dish" lang="${OPT.lang}" style="font-size:${fitSize(w.f, 17, 11)}px">${esc(w.f)}</span>`;
    const p = { el, w, x: -100 }; el.style.transform = `translate(-100px,${belt.offsetTop + 5}px)`;
    el.onpointerdown = e => { e.preventDefault(); tap(p); };
    ar.appendChild(el); plates.push(p);
  }
  function tap(p) {
    if (p.dead || !G) return;
    if (p.w === order) {
      p.dead = true; p.el.classList.add('eat'); setTimeout(() => p.el.remove(), 260);
      combo++; served++; const pts = 10 * Math.min(combo, 5); score += pts; popAt(p.el, '+' + pts); sfx.good(); mark(order, true); speak(p.w.f); speed += 7; newOrder();
      $('#chef').textContent = combo > 1 ? tr('{n} in a row!', { n: combo }) : tr('Good catch');
    } else {
      combo = 0; hearts--; setHearts(hearts); sfx.bad(); shake(p.el); mark(order, false);
      $('#chef').textContent = tr('That was {m}', { m: p.w.m });
      if (hearts <= 0) return finish();
    }
    $('#score').textContent = score; $('#combo').textContent = combo > 1 ? '×' + Math.min(combo, 5) : '';
  }
  function loop(ts) {
    if (!G || !G.alive) return;
    const dt = last ? Math.min(50, ts - last) / 1000 : 0; last = ts; spawnT -= dt;
    if (spawnT <= 0) { spawn(); spawnT = Math.max(.9, 110 / speed); }
    const wd = ar.clientWidth;
    for (const p of plates) {
      if (p.dead) continue;
      p.x += speed * dt * 1.6; p.el.style.transform = `translate(${p.x}px,${belt.offsetTop + 5}px)`;
      if (p.x > wd + 10) {
        p.dead = true; p.el.remove();
        if (p.w === order) {
          combo = 0; hearts--; setHearts(hearts); sfx.bad(); mark(order, false); $('#combo').textContent = '';
          $('#chef').textContent = tr('Missed: {m}', { m: order.m }); newOrder();
          if (hearts <= 0) return finish();
        }
      }
    }
    plates = plates.filter(p => !p.dead || p.el.isConnected);
    G.raf = requestAnimationFrame(loop);
  }
  function finish() { endGame(score, served >= 15 ? 3 : served >= 8 ? 2 : served >= 3 ? 1 : 0, tr('Orders served: {n}', { n: served })); }
  newOrder(); G.raf = requestAnimationFrame(loop);
}

/* --- Last Train: hear the announcement, run to the right platform --- */
function listening() {
  newG();
  let hearts = 3, score = 0, streak = 0, n = 0, lock = false, caught = 0;
  $('#game').innerHTML = hud({ hearts: 3, score: 0 }) + `<div class="g-station"><div class="g-board"><span><span class="g-lbl">${esc(tr('Now announcing'))}</span><br><span id="ann" class="g-ann">♪</span></span><span class="g-depw"><span class="g-lbl">${esc(tr('Departs'))}</span><br><span class="g-dep" id="dep">5.0</span></span></div><div class="g-timer"><i id="tm"></i></div><div class="g-plats" id="pl"></div><div class="g-foot"><button class="say" id="rep" aria-label="${esc(tr('Hear again'))}">${IC.sound}</button></div></div>`;
  wireQuit(); setHearts(3);
  function round() {
    if (hearts <= 0 || n >= 12) return finish();
    n++; lock = false;
    const t = pick(W), o = shuffle([t, ...others(t, 3)]);
    $('#ann').textContent = tr('Listen…'); speak(t.f); $('#rep').onclick = () => speak(t.f);
    $('#pl').innerHTML = o.map((w, i) => `<button class="g-plat" data-i="${i}"><span class="no">${esc(tr('Platform {n}', { n: i + 1 }))}</span><b>${esc(w.m)}</b><span class="g-train"></span></button>`).join('');
    const lim = Math.max(2600, 5000 - n * 180), t0 = performance.now(), tm = $('#tm'), dep = $('#dep');
    (function tick() {
      if (!G || !G.alive || lock) return;
      const k = Math.min(1, (performance.now() - t0) / lim);
      tm.style.transform = `scaleX(${1 - k})`; dep.textContent = ((lim * (1 - k)) / 1000).toFixed(1);
      if (k >= 1) { miss(null, o.indexOf(t), t); return; }
      G.raf = requestAnimationFrame(tick);
    })();
    $$('.g-plat').forEach(b => b.onclick = () => {
      if (lock) return;
      if (o[+b.dataset.i] === t) {
        lock = true; streak++; caught++;
        const pts = Math.round(100 * (1 + Math.min(streak, 5) * .2) * (parseFloat(dep.textContent) / 5 + .5));
        score += pts; b.classList.add('right', 'go'); popAt(b, '+' + pts); sfx.good(); mark(t, true);
        $('#ann').textContent = `${t.f} · ${t.m}`; $('#score').textContent = score;
        $('#combo').textContent = streak > 1 ? tr('{n} streak', { n: streak }) : '';
        after(1000, round);
      } else miss(b, o.indexOf(t), t);
    });
  }
  function miss(b, ri, t) {
    lock = true; streak = 0; $('#combo').textContent = ''; hearts--; setHearts(hearts); sfx.bad(); mark(t, false);
    if (b) b.classList.add('wrong');
    const r = $$('.g-plat')[ri]; r && r.classList.add('right', 'go');
    $('#ann').textContent = (b ? tr('Wrong platform') : tr('Train left')) + ` · ${t.f}`;
    after(1300, round);
  }
  function finish() { endGame(score, hearts === 3 && n >= 12 ? 3 : hearts >= 2 ? 2 : hearts >= 1 ? 1 : 0, tr('Trains caught: {a} of {b}', { a: caught, b: n })); }
  after(500, round);
}

/* --- Memory Pairs: flip cards, pair each word with its meaning --- */
function match() {
  newG();
  const six = shuffle(short(7)).slice(0, 6);
  const deck = shuffle(six.flatMap((w, i) => [{ i, t: w.f, jp: 1 }, { i, t: w.m, jp: 0 }]));
  let open = [], flips = 0, found = 0, busy = false;
  const t0 = performance.now();
  $('#game').innerHTML = hud({ extra: `<span id="fl">${esc(tr('{n} flips', { n: 0 }))}</span>`, score: '0:00' }) + `<div class="g-arena"><div class="g-mgrid">${deck.map((c, k) => `<button class="g-mc" data-k="${k}" aria-label="${esc(tr('Card'))}"><span class="in"><span class="f"></span><span class="b${c.jp ? ' jp' : ''}"${c.jp ? ` lang="${OPT.lang}"` : ''}>${esc(c.t)}</span></span></button>`).join('')}</div></div>`;
  wireQuit();
  const clock = setInterval(() => { if (!G) return; const s = (performance.now() - t0) / 1000 | 0; $('#score').textContent = `${s / 60 | 0}:${String(s % 60).padStart(2, '0')}`; }, 500);
  G.timers.push(clock);
  $$('.g-mc').forEach(b => b.onclick = () => {
    if (busy || b.classList.contains('up') || b.classList.contains('ok')) return;
    b.classList.add('up'); sfx.tap();
    const c = deck[+b.dataset.k]; if (c.jp) speak(c.t);
    open.push(b);
    if (open.length === 2) {
      flips++; $('#fl').textContent = tr('{n} flips', { n: flips });
      const [a, d] = open.map(x => deck[+x.dataset.k]); busy = true;
      if (a.i === d.i) {
        after(350, () => {
          open.forEach(x => { x.classList.remove('up'); x.classList.add('ok'); }); open = []; busy = false; sfx.good(); mark(six[a.i], true);
          if (++found === 6) {
            const s = Math.round((performance.now() - t0) / 1000);
            endGame(Math.max(0, 1000 - flips * 30 - s * 5), flips <= 9 ? 3 : flips <= 13 ? 2 : 1, tr('All pairs in {f} flips and {s} seconds.', { f: flips, s }));
          }
        });
      } else after(800, () => { open.forEach(x => x.classList.remove('up')); open = []; busy = false; });
    }
  });
}

/* --- Lightning 60: as many right answers as you can in a minute --- */
function quiz() {
  newG();
  let score = 0, streak = 0, right = 0, total = 0, lock = false;
  const t0 = performance.now(), D = 60000;
  $('#game').innerHTML = hud({ score: 0 }) + `<div class="g-timer"><i id="tm"></i></div><div class="g-arena g-l"><span class="g-mult" id="mu">×1</span><div class="g-prompt"><span class="q">${esc(tr('What does it mean?'))}</span><span class="g-w jp" id="w" lang="${OPT.lang}"></span></div><div class="g-lq" id="lq"></div></div>`;
  wireQuit();
  const tm = $('#tm');
  (function tick() { if (!G || !G.alive) return; const k = Math.min(1, (performance.now() - t0) / D); tm.style.transform = `scaleX(${1 - k})`; if (k >= 1) return finish(); G.raf = requestAnimationFrame(tick); })();
  function q() {
    lock = false;
    const t = pick(W), o = shuffle([t, ...others(t, 3)]);
    const w = $('#w'); w.textContent = t.f; w.style.fontSize = fitSize(t.f, 32, 20) + 'px';
    w.classList.remove('in'); void w.offsetWidth; w.classList.add('in');
    $('#lq').innerHTML = o.map((x, i) => `<button class="opt" data-i="${i}">${esc(x.m)}</button>`).join('');
    $$('#lq .opt').forEach(b => b.onclick = () => {
      if (lock || !G) return;
      lock = true; total++; mark(t, o[+b.dataset.i] === t);
      const ok = o[+b.dataset.i] === t, m = Math.min(4, 1 + Math.floor(streak / 3));
      if (ok) { right++; streak++; score += 10 * m; b.classList.add('right'); popAt(b, '+' + 10 * m); sfx.good(); }
      else { streak = 0; b.classList.add('wrong'); $$('#lq .opt')[o.indexOf(t)].classList.add('right'); sfx.bad(); }
      $('#score').textContent = score; $('#mu').textContent = '×' + Math.min(4, 1 + Math.floor(streak / 3));
      $('#combo').textContent = streak > 2 ? tr('{n} streak', { n: streak }) : '';
      after(ok ? 220 : 650, q);
    });
  }
  function finish() { endGame(score, score >= 400 ? 3 : score >= 220 ? 2 : score >= 80 ? 1 : 0, tr('{a} right out of {b}.', { a: right, b: total })); }
  q();
}
