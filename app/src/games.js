// The six games (Beta 10), as David approved them in the preview: Karuta Duel, Tile Drop, Sushi Rush,
// Last Train, Memory Pairs and Lightning 60. Plain DOM and one requestAnimationFrame loop per game,
// moving things with transform and opacity only (cheap on Android). Words, labels, the voice and the
// end-of-round XP all come from Rust; this file only runs the game.
let G = null; // the running game: { alive, raf, timers }
let root = null, W = [], L = {}, OPT = {}, SPEAK = null, DONE = null, QUIT = null, run = 0;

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
// the app's own recorded sounds (sfx.rs); a run of right answers climbs the scale
const PENTA = [0, 2, 4, 7, 9, 12, 14, 16];
const cue = (n, s) => { try { window.__kotobuCue && window.__kotobuCue(n, s); } catch (e) {} };
const sfx = {
  good: () => { cue('correct', PENTA[Math.min(run, PENTA.length - 1)]); run++; },
  bad: () => { cue('wrong'); run = 0; },
  tap: () => cue('flip'),
  win: () => { cue('complete'); run = 0; },
};
const IC = {
  sound: '<svg class="i" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5 6 9H3v6h3l5 4z" fill="currentColor"/><path d="M15.5 8.5a5 5 0 0 1 0 7M18.5 5.5a9 9 0 0 1 0 13"/></svg>',
  x: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M6 6l12 12M18 6 6 18"/></svg>',
};

const ART = {
  karuta: ch => '<svg viewBox="0 0 160 84" preserveAspectRatio="xMidYMid slice"><rect width="160" height="84" fill="var(--g-tatami)"/><g stroke="var(--g-tatami-line)">' + Array.from({ length: 8 }, (_, i) => `<line x1="${i * 22}" y1="0" x2="${i * 22}" y2="84"/>`).join('') + `</g><rect x="40" y="16" width="26" height="40" fill="#FBF8EE" stroke="#C9C0A0" transform="rotate(-8 53 36)"/><rect x="72" y="20" width="26" height="40" fill="#FBF8EE" stroke="#C9C0A0"/><rect x="104" y="14" width="26" height="40" fill="#FBF8EE" stroke="var(--g-seal)" stroke-width="2" transform="rotate(7 117 34)"/><text x="85" y="44" font-size="14" text-anchor="middle" fill="#17171A" font-family="var(--font-jp)">${ch}</text></svg>`,
  tiles: ch => `<svg viewBox="0 0 160 84" preserveAspectRatio="xMidYMid slice"><rect width="160" height="84" fill="var(--surface-2)"/><g font-family="var(--font-jp)" font-size="13" text-anchor="middle"><rect x="24" y="8" width="24" height="20" fill="var(--surface)" stroke="var(--line)"/><text x="36" y="22" fill="var(--text)">${ch[0]}</text><rect x="70" y="30" width="24" height="20" fill="var(--text)"/><text x="82" y="44" fill="var(--bg)">${ch[1]}</text><rect x="114" y="14" width="24" height="20" fill="var(--surface)" stroke="var(--line)"/><text x="126" y="28" fill="var(--text)">${ch[2]}</text></g><rect y="80" width="160" height="4" fill="var(--g-seal)"/></svg>`,
  sushi: () => '<svg viewBox="0 0 160 84" preserveAspectRatio="xMidYMid slice"><rect width="160" height="84" fill="var(--surface-2)"/><rect y="30" width="160" height="40" fill="var(--g-belt)" stroke="var(--line)"/><circle cx="40" cy="50" r="16" fill="#FBF8EE" stroke="var(--g-seal)" stroke-width="4"/><circle cx="90" cy="50" r="16" fill="#FBF8EE" stroke="#3C6E91" stroke-width="4"/><circle cx="140" cy="50" r="16" fill="#FBF8EE" stroke="#C9A13B" stroke-width="4"/><rect x="34" y="46" width="12" height="7" fill="#E8835E"/></svg>',
  listening: () => '<svg viewBox="0 0 160 84" preserveAspectRatio="xMidYMid slice"><rect width="160" height="84" fill="var(--surface-2)"/><rect x="14" y="12" width="132" height="22" fill="#17171A"/><text x="24" y="27" fill="#F2B34E" font-size="11" font-family="Manrope" font-weight="800">23:58  ▸ 2</text><rect x="20" y="52" width="100" height="16" fill="var(--text)"/><rect x="120" y="52" width="12" height="16" fill="var(--g-seal)"/><rect y="70" width="160" height="2" fill="var(--line)"/></svg>',
  match: (ch, m) => `<svg viewBox="0 0 160 84" preserveAspectRatio="xMidYMid slice"><rect width="160" height="84" fill="var(--surface-2)"/><g><rect x="22" y="14" width="30" height="56" fill="var(--text)"/><rect x="58" y="14" width="30" height="56" fill="var(--surface)" stroke="var(--g-good)"/><rect x="94" y="14" width="30" height="56" fill="var(--surface)" stroke="var(--g-good)"/><rect x="130" y="14" width="30" height="56" fill="var(--text)"/></g><text x="73" y="46" text-anchor="middle" font-size="13" fill="var(--text)" font-family="var(--font-jp)">${ch}</text><text x="109" y="46" text-anchor="middle" font-size="10" fill="var(--text)" font-family="Manrope" font-weight="700">${m}</text></svg>`,
  quiz: () => '<svg viewBox="0 0 160 84" preserveAspectRatio="xMidYMid slice"><rect width="160" height="84" fill="var(--surface-2)"/><circle cx="80" cy="42" r="28" fill="none" stroke="var(--line)" stroke-width="6"/><circle cx="80" cy="42" r="28" fill="none" stroke="var(--g-seal)" stroke-width="6" stroke-dasharray="120 176" transform="rotate(-90 80 42)"/><text x="80" y="48" text-anchor="middle" font-size="16" font-weight="800" fill="var(--text)" font-family="Manrope">60</text></svg>',
};

/** The little picture on a game's card in the Play tab. */
export function art(id, lang) {
  const ko = lang === 'ko';
  const f = ART[id];
  if (!f) return '';
  if (id === 'karuta') return f(ko ? '네' : 'ね');
  if (id === 'tiles') return f(ko ? ['바', '다', '가'] : ['や', 'ま', 'か']);
  if (id === 'match') return f(ko ? '개' : 'いぬ', 'dog');
  return f();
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
 * say(text): the Kotobu voice; done(score, stars) -> XP the round paid; quit(): back to the Play tab.
 */
export function start(el, words, opt, say, done, quit) {
  stop();
  root = el; W = words; OPT = opt; L = opt.labels || {}; SPEAK = say; DONE = done; QUIT = quit; run = 0;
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
const fitSize = (s, base, min) => Math.max(min, Math.min(base, Math.floor(base * 4 / Math.max(4, [...s].length))));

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
    const b = $(`.g-kcard[data-i="${target}"]`); b.classList.add('rival'); rv++; $('#rv').textContent = rv; sfx.bad();
    $('#hint').textContent = tr('Rival took {w}', { w: cards[target].f });
    after(900, () => { b.classList.add('gone'); deal(); });
  }
  $$('.g-kcard').forEach(b => b.onclick = () => {
    if (lock || target == null || b.classList.contains('got')) return;
    const i = +b.dataset.i;
    if (i === target) {
      lock = true; cancelAnimationFrame(G.raf); b.classList.add('got'); me++;
      $('#me').textContent = me; $('#score').textContent = me * 100; popAt(b, '+100'); sfx.good();
      $('#hint').textContent = `${cards[i].f} · ${cards[i].m}`;
      after(800, () => { b.classList.add('gone'); deal(); });
    } else {
      hearts--; setHearts(hearts); shake(b); sfx.bad();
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
      if (got === need.length) { score += 50; built++; speed += 6; sfx.good(); popAt($('#bt'), '+50'); speak(word.f); after(500, nextWord); }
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
      combo++; served++; const pts = 10 * Math.min(combo, 5); score += pts; popAt(p.el, '+' + pts); sfx.good(); speak(p.w.f); speed += 7; newOrder();
      $('#chef').textContent = combo > 1 ? tr('{n} in a row!', { n: combo }) : tr('Good catch');
    } else {
      combo = 0; hearts--; setHearts(hearts); sfx.bad(); shake(p.el);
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
          combo = 0; hearts--; setHearts(hearts); sfx.bad(); $('#combo').textContent = '';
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
        score += pts; b.classList.add('right', 'go'); popAt(b, '+' + pts); sfx.good();
        $('#ann').textContent = `${t.f} · ${t.m}`; $('#score').textContent = score;
        $('#combo').textContent = streak > 1 ? tr('{n} streak', { n: streak }) : '';
        after(1000, round);
      } else miss(b, o.indexOf(t), t);
    });
  }
  function miss(b, ri, t) {
    lock = true; streak = 0; $('#combo').textContent = ''; hearts--; setHearts(hearts); sfx.bad();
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
          open.forEach(x => { x.classList.remove('up'); x.classList.add('ok'); }); open = []; busy = false; sfx.good();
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
      lock = true; total++;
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
