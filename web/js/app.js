// Kotobu Beta 19: the screens. One App draws everything into #app from the saved state (core.js) and the course (content/*.js).
'use strict';
const NAV = [['learn', 'Learn'], ['review', 'Review'], ['boost', 'Boost'], ['me', 'Me']];
const FULL = ['lesson', 'enc', 'flash', 'quiz', 'speak', 'match', 'trace', 'finish', 'streakup', 'ob', 'read', 'karuta', 'sushi', 'train'];
const VERSION = '2.0 beta 20';
const SEAL = { ja: '言', ko: '말' }, FRIEND = { ja: 'Yui', ko: 'Jiwoo' };
const PRAISE = ['Right!', 'Nice!', 'Exactly.', 'Well done!', 'Spot on.', 'Great!'];
let APP = null, LG = 0;
function logo(sz) { if (typeof ICONSVG === 'undefined') return `<span class="logo-i" style="display:inline-block;width:${sz}px;height:${sz}px"></span>`; const k = ++LG; return `<svg class="logo-i" width="${sz}" height="${sz}" viewBox="0 0 1024 1024" aria-hidden="true"><clipPath id="sq${k}"><rect width="1024" height="1024" rx="230"/></clipPath><g clip-path="url(#sq${k})">${ICONSVG.replaceAll('__K', '_' + k)}</g></svg>`; }
const avatarHtml = (cls = 'av') => (ST.photo ? `<img class="${cls} photo" src="${esc(ST.photo)}" alt="">` : `<span class="${cls} avs">${typeof AVATARS === 'undefined' ? '' : AVATARS[ST.avatar] || AVATARS.user}</span>`);
// the letters a unit teaches, spread over its first four lessons
function lessonLetters(u, l) { const L = CO().units[u].letters, per = Math.ceil(L.length / 4); return l < 4 ? L.slice(l * per, l * per + per) : []; }
function learntLetters() { const set = new Set(); CO().units.forEach((u) => u.lessons.forEach((_, l) => { if (l < lesDone(u.i)) lessonLetters(u.i, l).forEach((x) => set.add(x.c)); })); return set; }
const HIRA = 'あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをんがぎぐげござじずぜぞだぢづでどばびぶべぼぱぴぷぺぽ';
const KATA = [...HIRA].map((c) => String.fromCharCode(c.charCodeAt(0) + 0x60)).join('');
const KO_C = 'ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎㄲㄸㅃㅆㅉ', KO_V = 'ㅏㅑㅓㅕㅗㅛㅜㅠㅡㅣㅐㅒㅔㅖㅘㅙㅚㅝㅞㅟㅢ';
const letterRoma = (c) => (JAMO[c] || (/[㐀-鿿]/.test(c) ? '' : roma(c)));
const letterInfo = (c) => { for (const u of CO().units) for (const x of u.letters) if (x.c === c) return x; return { c }; };

class App {
  constructor(el) {
    this.el = el; this.v = { tab: 'learn', page: null, arg: null }; this.stack = []; this.s = {}; this.sheet = null; this.mp = 'streak'; this.anim = 'fade'; this.stage = null;
    this.pc = innerWidth >= 900;
    el.addEventListener('click', (e) => this.click(e));
    el.addEventListener('input', (e) => { if (e.target.id === 'nm') { ST.name = e.target.value.slice(0, 24); save(); } });
    addEventListener('resize', () => { const pc = innerWidth >= 900; if (pc !== this.pc) { this.pc = pc; this.anim = ''; this.draw(); } });
    addEventListener('keydown', (e) => this.key(e));
    document.addEventListener('visibilitychange', () => { if (!document.hidden) { rollover(); if (!this.v.page) { this.anim = ''; this.draw(); } } });
  }
  key(e) {
    if (e.target.tagName === 'INPUT') return;
    if (e.key === 'Escape') { if (this.sheet != null) { this.sheet = null; return this.draw(); } if (this.v.page) return this.click({ target: { closest: () => ({ dataset: { a: FULL.includes(this.v.page) ? 'quit' : 'home' } }) } }); }
    const n = +e.key; if (n >= 1 && n <= 6) { const b = [...this.el.querySelectorAll('.lfoot .ch button, .lb .ch button, .four button, .kar button')][n - 1]; if (b && !b.disabled) b.click(); }
    if (e.key === 'Enter') { const b = this.el.querySelector('.lfoot .btn:not([disabled])') || this.el.querySelector('.sticky .btn'); if (b) { e.preventDefault(); b.click(); } }
    if (e.key === ' ' && this.v.page) { const b = this.el.querySelector('.lb .play'); if (b) { e.preventDefault(); b.click(); } }
  }
  go(page, arg, replace) { stopVoice(); if (!replace) this.stack.push({ page: this.v.page, arg: this.v.arg }); this.v.page = page; this.v.arg = arg; this.s = { step: 0, miss: 0, tries: 0, right: 0, t0: Date.now(), xs: [] }; this.sheet = null; this.anim = 'push'; this.prep(); this.draw(); }
  back() { stopVoice(); clearInterval(this.timer); const p = this.stack.pop() || { page: null }; this.v.page = p.page; this.v.arg = p.arg; this.s = {}; this.sheet = null; this.anim = 'pop'; this.draw(); }
  home() { stopVoice(); clearInterval(this.timer); this.stack = []; this.v.page = null; this.sheet = null; this.anim = 'fade'; this.draw(); }
  tab(t) { if (t === this.v.tab && !this.v.page) { const sc = this.el.querySelector('.scroll'); if (sc) sc.scrollTo({ top: 0, behavior: 'smooth' }); return; } this.v.tab = t; this.v.page = null; this.stack = []; this.sheet = null; this.anim = 'fade'; if (t === 'learn') this.stage = null; this.draw(); }
  toast(m) { this.el.querySelectorAll('.toast').forEach((t) => t.remove()); this.el.insertAdjacentHTML('beforeend', `<div class="toast" role="status">${m}</div>`); clearTimeout(this.tt); this.tt = setTimeout(() => this.el.querySelectorAll('.toast').forEach((t) => t.remove()), 2800); }
  setLang(l) { ST.lang = l; save(); document.body.classList.toggle('ko', l === 'ko'); this.stage = null; }
  setTheme(t) { ST.theme = t; save(); document.documentElement.dataset.theme = t; }

  click(e) {
    const b = e.target.closest('[data-a]'); if (!b) return;
    const [a, x, y] = b.dataset.a.split(':'), s = this.s;
    this.anim = '';
    if (a === 'tab') return this.tab(x);
    if (a === 'go') return this.go(x, b.dataset.arg !== undefined ? JSON.parse(b.dataset.arg) : x === 'unit' || x === 'tips' ? +y : y);
    if (a === 'home') return this.back();
    if (a === 'quit') { if (s.step > 0 && !['finish', 'streakup'].includes(this.v.page)) { this.sheet = 'quit'; return this.draw(); } return this.back(); }
    if (a === 'quitok') return this.back();
    if (a === 'sheet') { this.sheet = isNaN(+x) ? (y !== undefined ? x + ':' + y : x) : +x; return this.draw(); }
    if (a === 'close') { this.sheet = null; return this.draw(); }
    if (a === 'locked') { this.sheet = null; this.draw(); return this.toast(b.dataset.m); }
    if (a === 'stage') { this.stage = Math.min(CO().stages.filter(Boolean).length, Math.max(1, (this.stage || curStage()) + +x)); this.anim = 'fade'; return this.draw(); }
    if (a === 'streak') { this.mp = 'streak'; return this.tab('me'); }
    if (a === 'mp') { this.mp = x; return this.draw(); }
    if (a === 'opt') { ST.opt[x] = !ST.opt[x]; save(); document.body.classList.toggle('noroma', !OPT().romaji); if (x === 'remind') setReminder(); return this.draw(); }
    if (a === 'remindAt') { const T = ['08:00', '12:00', '18:00', '20:00', '21:30']; ST.opt.remindAt = T[(T.indexOf(OPT().remindAt) + 1) % T.length]; save(); setReminder(); return this.draw(); }
    if (a === 'voice') { stopVoice(); ST.opt.voice = x; save(); this.draw(); return say(LANG() === 'ko' ? '안녕하세요' : 'こんにちは'); }
    if (a === 'goal') { ST.goal = ST.goal % 3 + 1; save(); return this.draw(); }
    if (a === 'theme') { this.setTheme(x); return this.draw(); }
    if (a === 'course') { this.sheet = null; return ensureLang(x).then(() => { this.setLang(x); this.draw(); this.toast(x === 'ko' ? 'Switched to Korean' : 'Switched to Japanese'); }); }
    if (a === 'play') { b.classList.remove('go2'); void b.offsetWidth; b.classList.add('go2'); return say(b.dataset.t || s.say || '', LANG(), b.dataset.slow ? true : undefined); }
    if (a === 'playall') { const st = this.cur(); if (st && st.lines) sayAll(st.lines.map((z) => z.s)); return; }
    if (a === 'next') return this.next();
    if (a === 'pick') return this.pick(+x);
    if (a === 'tile') { s.built = s.built || []; if (s.done || s.built.includes(+x)) return; s.built.push(+x); if (s.built.length === s.need) { const norm = (t) => plain(t).toLowerCase(), ok = s.built.map((ti) => norm(s.tiles[ti][0])).join(' ') === s.parts.map(norm).join(' '); const st = this.cur(); this.mark(ok, st && st.z ? { s: st.z.s, e: st.z.e, kind: 'x' } : null); s.done = true; say(s.target); } return this.draw(); }
    if (a === 'untile') { if (s.done) return; s.built.splice(+x, 1); return this.draw(); }
    if (a === 'clear') { if (s.done) return; s.built = []; return this.draw(); }
    if (a === 'rec') return this.rec();
    if (a === 'mine') return MIC.play();
    if (a === 'flip') { if (!s.flip) { s.flip = true; sfx('flip'); const c = s.deck[s.step]; if (c && c.k !== 'l') say(c.x.s); } return this.draw(); }
    if (a === 'card') return this.card(+x);
    if (a === 'm') return this.matchTap(x, +y);
    if (a === 'say') return this.encPick(+x);
    if (a === 'w') { s.w = s.w === x + ':' + y ? null : x + ':' + y; if (s.w) { const ln = s.lines[+x]; say(chunks(ln.s)[+y]); } return this.draw(); }
    if (a === 'kt') { s.kt = +x; return this.draw(); }
    if (a === 'tr') { s.tr = !s.tr; return this.draw(); }
    if (a === 'buy') { if (ST.shields >= 2) return this.toast('You already hold 2 shields'); if (spendable() < 800) return this.toast(`You need 800 XP to spend. You have ${spendable()}.`); ST.spent += 800; ST.shields++; save(); this.draw(); return this.toast('Shield added'); }
    if (a === 'restore') { const ok = restore(x === 'free'); this.sheet = null; this.draw(); return this.toast(ok ? `Streak restored: ${ST.streak} days` : x === 'free' ? 'Do 3 lessons today to restore it for free' : 'Not enough XP yet'); }
    if (a === 'save') { const k = s.wsave; if (k) { const c = CS(); if (!c.saved.includes(k.w)) { c.saved.push(k.w); addCard('w', plain(k.w), { s: k.w, e: k.e }); save(); } this.toast('Saved. It comes back in Review.'); } return; }
    if (a === 'fin') { const i = this.v.arg; if (i.streak && this.v.page === 'finish') { sfx('streak'); return this.go('streakup', i, true); } return this.after(i); }
    if (a === 'ob') return this.onboard(x, y);
    if (a === 'av') { ST.avatar = x; ST.photo = ''; save(); this.sheet = null; return this.draw(); }
    if (a === 'photo') { pickPhoto().then((u) => { if (u) { ST.photo = u; save(); this.sheet = null; this.draw(); } }); return; }
    if (a === 'backup') { saveFile(`kotobu-backup-${today()}.json`, JSON.stringify(ST)).then(() => this.toast('Backup saved')).catch(() => {}); return; }
    if (a === 'restorefile') return this.restoreFile();
    if (a === 'erase') { localStorage.removeItem(KEY); ST = fresh(); save(); this.stack = []; this.v = { tab: 'learn', page: 'ob', arg: 0 }; this.sheet = null; this.setTheme('dark'); return Promise.all([ensureLang('ja'), ensureLang('ko'), ensureArt()]).then(() => { this.setLang('ja'); this.draw(); }); }
    if (a === 'redraw') { s.drew = false; return this.draw(); }
    if (a === 'sushi') return this.sushiTap(+x);
  }
  async restoreFile() {
    const f = await pickFile('.json,application/json'); if (!f) return;
    try { const d = JSON.parse(await f.text()); if (d.v !== 19) throw 0; localStorage.setItem(KEY, JSON.stringify(d)); load(); rollover(); await ensureLang(ST.lang); this.setTheme(ST.theme); this.setLang(ST.lang); this.stack = []; this.v = { tab: 'learn', page: null, arg: null }; this.sheet = null; this.draw(); this.toast('Progress restored'); } catch (e) { this.toast('That file is not a Kotobu Beta 19 backup'); }
  }
  after(i) {
    if (['enc', 'first', 'review', 'exam'].includes(i.kind)) { this.home(); this.v.tab = 'learn'; this.stage = null; this.draw(); } else this.back();
    if (i.next) setTimeout(() => this.toast(i.next), 250);
  }
  onboard(x, y) {
    if (x === 'start') { this.v.arg = 1; this.anim = 'step'; return this.draw(); }
    if (x === 'lang') { this.setLang(y); this.v.arg = 2; this.anim = 'step'; return this.draw(); }
    if (x === 'goal') { ST.goal = +y; save(); this.v.arg = 3; this.anim = 'step'; return this.draw(); }
    if (x === 'lvl') { this.s.lvl = +y; this.v.arg = 4; this.anim = 'step'; return this.draw(); }
    if (x === 'done') { ST.onboarded = true; save(); this.stack = []; this.v = { tab: 'learn', page: null, arg: null }; this.anim = 'fade'; this.sheet = 0; this.draw(); }
    if (x === 'have') return this.restoreFile();
  }

  /* ---------- drawing ---------- */
  draw() {
    const pg = this.v.page, body = pg ? this.page(pg, this.v.arg) : this[this.v.tab]();
    const full = pg && FULL.includes(pg), cur = (k) => (this.v.tab === k ? 'true' : 'false'), due = dueCards().length;
    const badge = (k) => (k === 'review' && due ? `<span class="badge">${due > 99 ? '99+' : due}</span>` : '');
    const old = this.el.querySelector('.scroll'), keep = !this.anim && old ? old.scrollTop : 0;
    const view = `<div class="view ${this.anim}">${body}</div>${this.sheet != null ? this.sheetHtml(this.sheet) : ''}`;
    this.el.className = 'app' + (this.pc ? ' pc' : '');
    if (this.pc) this.el.innerHTML = `${pg === 'ob' ? '' : `<aside class="side"><div class="logo">${logo(34)}Kotobu</div>${NAV.map(([k, n]) => `<button class="nav" data-a="tab:${k}" aria-current="${cur(k)}">${I(k)}${n}${badge(k)}</button>`).join('')}<button class="foot" data-a="streak">${I('flame')} ${ST.streak} day streak</button></aside>`}<div class="main">${view}</div>`;
    else this.el.innerHTML = `<div class="main">${view}</div>${full || pg === 'ob' ? '' : `<nav class="tabs">${NAV.map(([k, n]) => `<button data-a="tab:${k}" aria-current="${cur(k)}"><span class="tic">${I(k)}${badge(k)}</span>${n}</button>`).join('')}</nav>`}`;
    this.el.querySelectorAll('[data-land]').forEach((n) => { n.innerHTML = landImg(LANG(), n.dataset.land === 'ban' ? '0 150 1600 342' : '0 0 1600 600'); });
    if (keep) { const sc = this.el.querySelector('.scroll'); if (sc) sc.scrollTop = keep; }
    if (pg === 'trace') this.pad();
    if (!pg && this.v.tab === 'learn' && this.anim) { const n = this.el.querySelector('.stop.now'), sc = this.el.querySelector('.scroll'); if (n && sc && n.getBoundingClientRect().top > sc.clientHeight * 0.75) sc.scrollTop += n.getBoundingClientRect().top - sc.clientHeight * 0.45; }
    this.anim = '';
  }
  pad() {
    const cv = this.el.querySelector('canvas'); if (!cv) return;
    const r = cv.getBoundingClientRect(), k = 2; cv.width = r.width * k; cv.height = r.height * k;
    const g = cv.getContext('2d'); g.scale(k, k); g.lineCap = g.lineJoin = 'round'; g.lineWidth = 14; g.strokeStyle = getComputedStyle(this.el).getPropertyValue('--acc');
    let on = false; const pt = (e) => { const q = cv.getBoundingClientRect(); return [e.clientX - q.left, e.clientY - q.top]; };
    cv.onpointerdown = (e) => { on = true; cv.setPointerCapture(e.pointerId); const [x, y] = pt(e); g.beginPath(); g.moveTo(x, y); };
    cv.onpointermove = (e) => { if (!on) return; const [x, y] = pt(e); g.lineTo(x, y); g.stroke(); if (!this.s.drew) { this.s.drew = true; const d = this.el.querySelector('[data-a="next"]'); if (d) d.disabled = false; } };
    cv.onpointerup = () => { on = false; };
  }
  sheetHtml(u) {
    const wrap = (lbl, inner) => `<div class="sheetbg" data-a="close"></div><div class="sheet" role="dialog" aria-label="${lbl}"><span class="grab"></span>${inner}</div>`;
    const x = `<button class="back x" data-a="close" aria-label="Close">×</button>`;
    if (u === 'quit') return wrap('Quit', `<div class="shd"><div><b class="t">Leave now?</b><span>You'll lose this run's progress. Your streak is safe.</span></div></div><div class="sbtns"><button class="btn" data-a="close">Keep going</button><button class="btn n" data-a="quitok">Leave</button></div>`);
    if (u === 'erase') return wrap('Erase', `<div class="shd"><div><b class="t">Erase all progress?</b><span>Both courses, your streak, XP and cards go back to zero. Save a backup first if you might want them.</span></div></div><div class="sbtns"><button class="btn n" data-a="close">Keep my progress</button><button class="btn bad" data-a="erase">Erase everything</button></div>`);
    if (u === 'course') return wrap('Course', `<div class="shd"><div><b class="t">Your courses</b><span>Each keeps its own path and progress.</span></div>${x}</div><div class="list" style="margin:0">${[['ja', 'あ', 'Japanese', '日本語'], ['ko', '가', 'Korean', '한국어']].map(([k, g, n, nn]) => { const c = ST.c[k], ready = COURSE[k].units.length, cu = ready ? (() => { const sv = ST.lang; ST.lang = k; const r = curUnit(); ST.lang = sv; return r; })() : 0; return `<button class="li" data-a="course:${k}"><span class="ci jp">${g}</span><b>${n} <span class="jp" style="color:var(--mute);font-weight:500">${nn}</span><span style="display:block;font:600 13px Manrope;color:var(--mute)">${ready ? `Stage ${COURSE[k].units[cu].stage} · Unit ${cu + 1} · ` : ''}${wordsKnown(k)} words</span></b>${LANG() === k ? `<em>${I('check')}</em>` : ''}</button>`; }).join('')}</div>`);
    if (u === 'avatar') return wrap('Profile picture', `<div class="shd"><div><b class="t">Profile picture</b><span>Use your own photo or pick a Kotobu picture.</span></div>${x}</div><button class="btn n" data-a="photo">${I('photo')} Use my photo</button><div class="avgrid">${Object.keys(typeof AVATARS === 'undefined' ? {} : AVATARS).map((k) => `<button data-a="av:${k}" aria-pressed="${!ST.photo && ST.avatar === k}" aria-label="${k.replace('av-', '')}">${AVATARS[k]}</button>`).join('')}</div>`);
    if (u === 'restore') { const b = ST.broken; return wrap('Restore', `<div class="shd"><span class="ri rs" style="width:52px;height:52px">${I('replay')}</span><div><b class="t">Bring back your ${b.n}-day streak</b><span>You can restore it until ${addDays(b.day, 2) === today() ? 'the end of today' : 'the day after tomorrow'}.</span></div>${x}</div><div class="sbtns"><button class="btn" data-a="restore:xp" ${spendable() < 1500 ? 'disabled' : ''}>Restore for 1,500 XP</button><button class="btn n" data-a="restore:free" ${canFreeRestore() ? '' : 'disabled'}>Free: 3 lessons today (${Math.min(3, dayRec().n)}/3)${ST.freeRestore === today().slice(0, 7) ? ' · used this month' : ''}</button></div><p class="small mute" style="margin:0">You have ${spendable().toLocaleString()} XP to spend. Spending never lowers your level.</p>`); }
    if (typeof u === 'string' && u.startsWith('cp:')) return this.cpSheet(+u.slice(3), wrap, x);
    // a unit stop
    const U = CO().units[u], st = unitState(u), d = lesDone(u), lessonN = Math.min(d, 4), enc = st === 'now' && d >= 5;
    const dots = [0, 1, 2, 3, 4].map((i) => `<i class="${i < d ? 'on' : ''}"></i>`).join('') + `<i class="${CS().enc[u] ? 'on e' : 'e'}"></i>`;
    const btns = st === 'lock' ? `<p style="margin:0;color:var(--mute)">Finish the stop before it first, or take a short test if you already know this.</p><button class="btn" data-a="go:quiz" data-arg='{"mode":"test","u":${u}}'>Test out of ${esc(U.title)}</button>`
      : `${enc ? `<button class="btn" data-a="go:enc" data-arg="${u}">Start the encounter · ${esc(U.enc.title)}</button>` : `<button class="btn" data-a="go:lesson" data-arg='[${u},${st === 'done' ? 0 : lessonN}]'>${st === 'done' ? 'Practise again' : d ? 'Continue' : 'Start'} · Lesson ${st === 'done' ? 1 : lessonN + 1}</button>`}<button class="btn n" data-a="go:unit:${u}">See the whole unit</button>`;
    const nx = U.lessons[lessonN];
    const nxt = st === 'lock' ? '' : `<div class="nw"><div class="tx"><div style="font-weight:800">${st === 'done' ? 'Finished · stamped on your map' : enc ? 'Encounter · ' + esc(U.enc.title) : 'Next · ' + esc(nx.t)}</div><div class="jp" style="color:var(--mute)">${enc ? 'Use everything from this unit in one real chat' : st === 'done' ? esc(U.place) : this.teaser(nx)}</div></div></div>`;
    return wrap(U.title, `<div class="shd"><span class="med sm ${st}">${I(U.icon)}</span><div><b class="t">${esc(U.title)}</b><span>Stage ${U.stage} · Unit ${u + 1} · ${Math.min(d, 5)} of 5 lessons</span><span class="dots5">${dots}</span></div>${x}</div>${nxt}<div class="sbtns">${btns}</div>`);
  }
  teaser(x) { return x.block ? ruby(x.block.p) : x.words.map((w) => ruby(w.w)).join(' · '); }
  cpSheet(sn, wrap, x) {
    const st = CO().stages[sn - 1], done = stageDone(sn), passed = !!CS().rev[sn - 1];
    const exam = sn === 5 ? `<button class="btn ${passed ? '' : 'n'}" ${passed ? `data-a="go:quiz" data-arg='{"mode":"exam"}'` : 'data-a="locked" data-m="Pass the Stage 5 review first"'}>${CS().exam ? 'Retake' : 'Take'} the Level 1 exam${CS().exam ? ' · passed' : ''}</button>` : '';
    return wrap('Stage review', `<div class="shd"><span class="med sm ${passed ? 'done' : done ? 'now' : 'lock'}">${I('trophy')}</span><div><b class="t">Stage ${sn} review</b><span>${esc(st.title)} · 20 questions · pass with 70%</span></div>${x}</div><div class="nw"><div class="tx"><div style="font-weight:800">${passed ? 'Passed · the next stage is open' : done ? 'Ready when you are' : 'Finish all 8 stops of this stage first'}</div><div style="color:var(--mute);font-size:14px">Words, blocks, listening and reading from the whole stage.</div></div></div><div class="sbtns">${done ? `<button class="btn" data-a="go:quiz" data-arg='{"mode":"review","s":${sn}}'>${passed ? 'Practise the review again' : 'Start the stage review'}</button>` : ''}${exam}</div>`);
  }

  /* ----- Learn: the path ----- */
  learn() {
    const sn = this.stage || curStage(), S = CO().stages[sn - 1], cu = curUnit();
    const W = this.pc ? 560 : Math.max(300, Math.min(368, innerWidth - 12)), gap = 168, top = 150, n = 9, us = S.units;
    const X = (i) => (i === 8 ? W / 2 : i % 2 ? W * 0.72 : W * 0.28), Y = (i) => top + i * gap;
    const done = (i) => (i < 8 ? unitDone(us[i].i) : !!CS().rev[sn - 1]);
    let d = `M${W / 2} 0C${W / 2} 60 ${X(0)} 60 ${X(0)} ${Y(0)}`, lit = '', litOn = sn <= curStage();
    for (let i = 0; i < n - 1; i++) { const seg = `M${X(i)} ${Y(i)}C${X(i)} ${Y(i) + gap * 0.55} ${X(i + 1)} ${Y(i + 1) - gap * 0.55} ${X(i + 1)} ${Y(i + 1)}`; d += seg.replace(/^M[^C]+/, ''); if (done(i)) lit += seg; }
    const stops = us.map((U, i) => { const st = unitState(U.i), side = i % 2 ? 'r' : 'l';
      return `<button class="stop ${st} ${side}" style="left:${X(i) - 52}px;top:${Y(i) - 52}px" data-a="sheet:${U.i}" aria-label="${esc(U.title)}"><span class="med">${I(U.icon)}${st === 'now' ? '<span class="flag">★</span>' : st === 'done' ? `<span class="stampm jp">${SEAL[LANG()]}</span>` : ''}</span><span class="lbl"><b>${esc(U.title)}</b><span>${st === 'done' ? 'Stamped' : `${Math.min(5, lesDone(U.i))}/5`}</span></span></button>`; }).join('');
    const cpSt = CS().rev[sn - 1] ? 'done' : stageDone(sn) ? 'now' : 'lock';
    const cp = `<button class="stop cp ${cpSt}" style="left:${X(8) - 52}px;top:${Y(8) - 52}px" data-a="sheet:cp:${sn}" aria-label="Stage review"><span class="med">${I(sn === 5 ? 'exam' : 'trophy')}${cpSt === 'now' ? '<span class="flag">★</span>' : ''}</span><span class="lbl c"><b>${sn === 5 ? 'Review + exam' : 'Stage review'}</b></span></button>`;
    const H = Y(8) + 140, litd = litOn ? `M${W / 2} 0C${W / 2} 60 ${X(0)} 60 ${X(0)} ${Y(0)}${lit}` : '';
    const path = `<div class="path" style="height:${H}px;width:${W}px">${this.bgmap(W, H, Y, X)}<svg class="rail" viewBox="0 0 ${W} ${H}"><path d="${d}" fill="none" stroke="var(--line)" stroke-width="9" stroke-linecap="round"/><path d="${d}" fill="none" stroke="var(--bg)" stroke-width="3"/><path d="${d}" fill="none" stroke="var(--line)" stroke-width="9" stroke-dasharray="2 9" stroke-linecap="butt"/>
      ${litd ? `<path d="${litd}" fill="none" stroke="var(--acc)" stroke-width="9" stroke-linecap="round"/><path d="${litd}" fill="none" stroke="var(--bg)" stroke-width="2.5" stroke-dasharray="6 8"/>` : ''}</svg>
      <button class="abc" style="left:${W - 76}px;top:${Y(0) - 46}px" data-a="go:abc" aria-label="Letters">${((g) => `<span class="jp ${g.length > 1 ? 'two' : ''}">${g}</span>`)(LANG() === 'ja' ? (sn >= 3 ? '字' : sn === 2 ? 'ア' : 'あア') : '가')}Letters</button>${stops}${cp}</div>`;
    const rec = dayRec(), ring = (v, m) => `<svg class="ring" viewBox="0 0 36 36"><circle cx="18" cy="18" r="15" fill="none" stroke="rgb(255 255 255/.25)" stroke-width="4"/><circle cx="18" cy="18" r="15" fill="none" stroke="var(--acc)" stroke-width="4" stroke-linecap="round" stroke-dasharray="${Math.min(1, v / m) * 94.2} 94.2" transform="rotate(-90 18 18)"/></svg>`;
    const lit2 = ST.last === today();
    const head = `<div class="hero"><div class="clip"><div class="lart" data-land="hero"></div></div><div class="hbar"><button class="glass jp" data-a="sheet:course">${LANG() === 'ko' ? '한국어' : '日本語'} ▾</button><span class="glass r" title="Daily goal">${ring(rec.n, ST.goal)}${Math.min(rec.n, ST.goal)}/${ST.goal}</span><button class="glass ${lit2 ? 'lit' : ''}" data-a="streak">${I('flame')}${ST.streak}</button></div></div>`;
    const stDone = us.filter((U) => unitDone(U.i)).length;
    const sh = `<div class="stagehd"><button class="snav" data-a="stage:-1" ${sn === 1 ? 'disabled' : ''} aria-label="Previous stage">${I('back')}</button><div style="flex:1"><b>Stage ${sn} · ${esc(S.title)}</b><span>${sn > curStage() ? 'Locked · ' + esc(S.sub) : sn < curStage() ? `Finished · ${esc(S.sub)}` : `Unit ${cu + 1} · ${esc(CO().units[cu].title)}`}</span></div><span class="bar"><i style="width:${(stDone / 8) * 100}%"></i></span><button class="snav" data-a="stage:1" ${sn >= CO().stages.filter(Boolean).length ? 'disabled' : ''} aria-label="Next stage">${I('next')}</button></div>`;
    const warn = ST.broken ? `<button class="restorebar" data-a="sheet:restore">${I('replay')}<span><b>Your ${ST.broken.n}-day streak ended</b>Restore it within 2 days</span>${I('next')}</button>` : '';
    if (!this.pc) return `<div class="scroll">${head}${warn}${sh}${path}</div>`;
    const U = CO().units[cu], dn = lesDone(cu), enc = dn >= 5 && !CS().enc[cu], nx = U.lessons[Math.min(dn, 4)], due = dueCards().length;
    const wk = this.week();
    return `<div class="scroll">${head}<div class="cols"><div>${warn}${sh}${path}</div><div class="rail2">
      <div class="box"><h4>Up next · ${esc(U.title)}</h4><b class="t" style="font-size:22px">${enc ? 'Encounter' : esc(nx.t)}</b><p class="jp" style="margin:4px 0 0;color:var(--mute)">${enc ? esc(U.enc.title) : this.teaser(nx)}</p>${enc ? `<button class="go" data-a="go:enc" data-arg="${cu}">Start encounter <i>${I('next')}</i></button>` : `<button class="go" data-a="go:lesson" data-arg="[${cu},${Math.min(dn, 4)}]">Start lesson <i>${I('next')}</i></button>`}</div>
      <button class="box stat" data-a="streak" style="text-align:left">${I('flame')}<b>${ST.streak}</b><span class="mute">day streak · goal ${Math.min(rec.n, ST.goal)} of ${ST.goal} today</span></button>
      <div class="box"><h4>Review</h4><div class="stat"><b>${due}</b><span>cards due</span></div><button class="go" data-a="${due ? 'go:flash' : 'tab:review'}">${due ? 'Review now' : 'All caught up'} <i>${I('next')}</i></button></div>
      <div class="box"><h4>This week</h4><div class="wk">${wk.map((w) => `<span><i class="${w.on ? 'on' : w.today ? 'today' : ''}"></i>${w.c}</span>`).join('')}</div></div></div></div></div>`;
  }
  week() { const t = today(), wd = (new Date().getDay() + 6) % 7; return 'MTWTFSS'.split('').map((c, i) => { const k = addDays(t, i - wd), r = ST.days[k]; return { c, k, on: !!(r && (r.n || r.sh || r.rs || (ST.last === k))) || (k === ST.last), today: k === t, sh: r && r.sh }; }); }
  bgmap(W, H, Y, X) {
    const P2 = this.pc ? 460 : 30, x0 = -P2, w = W + 2 * P2, x1 = x0 + w, mid = (i) => (Y(i) + Y(i + 1)) / 2, id = 'bg';
    const ic = {
      cloud: 'M-12 6h22a7 7 0 0 0 0-14 10 10 0 0 0-19-2A7 7 0 0 0-12 6z', star: 'M0-12C1-3 3-1 12 0 3 1 1 3 0 12-1 3-3 1-12 0-3-1-1-3 0-12z',
      plane: 'M-13 1 13-9 4 11 0 3zM0 3l13-12', ticket: 'M-14-8h28v5a3 3 0 0 0 0 6v5h-28V3a3 3 0 0 0 0-6zM-4-8v16', lantern: 'M-7-9h14M-7 9h14M-8-6c-3 4-3 8 0 12h16c3-4 3-8 0-12zM0-12v3M0 9v4',
      flower: 'M0-3a4.5 4.5 0 1 1 0-9 4.5 4.5 0 1 1 0 9zM2.9-.9a4.5 4.5 0 1 1 8.6-2.8 4.5 4.5 0 1 1-8.6 2.8zM1.8 2.4a4.5 4.5 0 1 1 5.3 7.3 4.5 4.5 0 1 1-5.3-7.3zM-1.8 2.4a4.5 4.5 0 1 1-5.3 7.3 4.5 4.5 0 1 1 5.3-7.3zM-2.9-.9a4.5 4.5 0 1 1-8.6-2.8 4.5 4.5 0 1 1 8.6 2.8z',
      mount: 'M-15 9 -4-8 2 0 6-5 15 9zM-7.5-2.5l3.5 2 3-3', wave: 'M-14 4c4-8 10-8 14 0s10 8 14 0M-14-4c4-8 10-8 14 0s10 8 14 0', bowl: 'M-12-1h24a12 12 0 0 1-24 0zM-4-6c0-3 2-3 2-6M3-6c0-3 2-3 2-6',
    };
    const set = LANG() === 'ja' ? ['cloud', 'flower', 'plane', 'lantern', 'mount', 'star', 'ticket', 'wave', 'bowl', 'cloud', 'star', 'flower'] : ['cloud', 'flower', 'plane', 'lantern', 'mount', 'star', 'ticket', 'cloud', 'bowl', 'star', 'wave', 'flower'];
    let s = `<defs><radialGradient id="gl${id}"><stop offset="0" stop-color="var(--acc)" stop-opacity=".16"/><stop offset="1" stop-color="var(--acc)" stop-opacity="0"/></radialGradient><radialGradient id="gb${id}"><stop offset="0" stop-color="var(--mp-cool)" stop-opacity=".14"/><stop offset="1" stop-color="var(--mp-cool)" stop-opacity="0"/></radialGradient><linearGradient id="wv${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--mp-wave)"/><stop offset="1" stop-color="var(--mp-wave)" stop-opacity="0"/></linearGradient></defs>`;
    [[W * 0.85, Y(0) + 40, 210, 'gl'], [W * 0.1, Y(2) + 20, 240, 'gb'], [W * 0.9, Y(4), 230, 'gl'], [W * 0.15, Y(6) - 20, 220, 'gb'], [W * 0.8, Y(8), 180, 'gl']].forEach(([cx, cy, r, g]) => { s += `<circle cx="${cx}" cy="${cy}" r="${this.pc ? r * 1.5 : r}" fill="url(#${g}${id})"/>`; });
    [1.5, 3.5, 5.5].forEach((k, j) => { const y = mid(Math.floor(k)) + 10, a = 26 + j * 6; s += `<path d="M${x0} ${y}C${W * 0.2} ${y - a} ${W * 0.45} ${y + a} ${W * 0.7} ${y}S${x1 - 60} ${y - a} ${x1} ${y}V${y + 90}H${x0}Z" fill="url(#wv${id})"/><path d="M${x0} ${y}C${W * 0.2} ${y - a} ${W * 0.45} ${y + a} ${W * 0.7} ${y}S${x1 - 60} ${y - a} ${x1} ${y}" fill="none" stroke="var(--mp-line)" stroke-width="1.5"/>`; });
    let q = LANG() === 'ko' ? 5 : 3; const r2 = () => ((q = (q * 16807) % 2147483647) / 2147483647);
    for (let k = 0; k < (this.pc ? 80 : 40); k++) s += `<circle cx="${(x0 + r2() * w).toFixed(0)}" cy="${(r2() * H).toFixed(0)}" r="${(1 + r2() * 1.6).toFixed(1)}" fill="var(--mp-dot)"/>`;
    const place = (name, x, y, sc, rot, k) => `<g class="bob" style="animation-delay:-${(k * 1.3).toFixed(1)}s"><g transform="translate(${x.toFixed(0)} ${y.toFixed(0)}) rotate(${rot}) scale(${sc})"><path d="${ic[name]}" fill="none" stroke="var(--mp-ic)" stroke-width="${(1.7 / sc).toFixed(2)}" stroke-linecap="round" stroke-linejoin="round"/></g></g>`;
    let art = '';
    for (let i = 0; i < 8; i++) { const right = i % 2 === 0, y = mid(Math.min(i, 7)) - 10, sc = this.pc ? 1.5 : 1.15; art += place(set[i], right ? W - 34 : 34, y, sc, (i % 3 - 1) * 10, i); }
    if (this.pc) for (let i = 0; i < 9; i++) art += place(set[(i + 4) % set.length], x0 + 120 + (i % 2) * 150, Y(i) - 10, 1.8, (i % 3 - 1) * 12, i + 2) + place(set[(i + 7) % set.length], W + 110 + (i % 2) * 160, Y(i) + 40, 1.8, (1 - i % 3) * 12, i + 5);
    return `<svg class="bgmap" style="left:${x0}px;width:${w}px" viewBox="${x0} 0 ${w} ${H}" aria-hidden="true">${s}${art}</svg>`;
  }

  /* ----- pages ----- */
  page(p, a) {
    const hd = (title, sub, extra = '') => `<div class="ph"><div class="row"><button class="back" data-a="home" aria-label="Back">${I('back')}</button><h2>${title}</h2>${extra}</div>${sub ? `<p>${sub}</p>` : ''}</div>`;
    if (p === 'unit') return this.unitPage(a);
    if (p === 'tips') {
      const U = CO().units[a];
      return `<div class="scroll">${hd('Tips · ' + esc(U.title), 'What each lesson in this unit teaches. A block is a pattern with a slot: the red part stays, any word you know goes in the blue slot.')}<div class="rows" style="padding-bottom:24px">${U.lessons.map((x, l) => `<div class="box"><h4>Lesson ${l + 1} · ${esc(x.t)}</h4>${x.block ? this.blk(x.block.p) + `<p class="mute" style="margin:8px 0 0;font-size:14px">${esc(x.block.e)}</p>` : ''}${x.words.length ? `<div class="wl2">${x.words.map((w) => `<button class="wchip jp" data-a="play" data-t="${esc(plain(w.w))}"><b>${ruby(w.w)}</b><span class="rom">${esc(roma(w.w))}</span><small>${esc(w.e)}</small></button>`).join('')}</div>` : ''}${x.tips.map((t) => `<p class="tip">${I('bulb')}<span>${esc(t)}</span></p>`).join('')}${x.ex.map((z) => this.line(z)).join('')}</div>`).join('')}</div></div>`;
    }
    if (p === 'abc') return this.abcPage(hd);
    if (p === 'settings') return this.settings(hd);
    if (p === 'phrasebook') {
      const units = CO().units.filter((U) => lesDone(U.i) > 0), saved = CS().saved;
      const sv = saved.length ? `<p class="sec">Saved from stories</p><div class="list">${saved.map((w) => { const d = lookup(LANG(), w) || { w, e: '' }; return `<div class="li"><button class="play" data-a="play" data-t="${esc(plain(w))}" aria-label="Play">${I('play')}</button><span style="flex:1"><b class="jp" style="display:block">${ruby(d.w)}</b><span class="rom" style="display:block">${esc(roma(d.w))}</span><span class="mute" style="font-size:13px">${esc(d.e)}</span></span></div>`; }).join('')}</div>` : '';
      const body = units.length ? units.map((U) => `<p class="sec">${esc(U.title)}</p><div class="list">${U.lessons.slice(0, lesDone(U.i)).flatMap((x) => x.ex).map((z) => `<div class="li"><button class="play" data-a="play" data-t="${esc(plain(z.s))}" aria-label="Play">${I('play')}</button><span style="flex:1"><b class="jp" style="display:block">${ruby(z.s)}</b><span class="rom" style="display:block">${esc(roma(z.s))}</span><span class="mute" style="font-size:13px">${esc(z.e)}</span></span></div>`).join('')}</div>`).join('') : '<p class="empty">Phrases from your lessons collect here, ready to play on your trip.</p>';
      return `<div class="scroll">${hd('Travel phrasebook', 'Every phrase from the lessons you have done, by place. Tap to hear.')}${sv}${body}<div style="height:24px"></div></div>`;
    }
    if (p === 'finish') return this.finish(a);
    if (p === 'streakup') return this.streakup(a);
    if (p === 'ob') return this.ob(a);
    return this.run(p, a);
  }
  line(z, cls = '') { return `<div class="nw ${cls}"><button class="play" data-a="play" data-t="${esc(plain(z.s))}" aria-label="Play">${I('play')}</button><div class="tx"><div class="jp" style="font-size:19px;font-weight:700">${ruby(z.s)}</div><div class="rom">${esc(roma(z.s))}</div><div class="mute" style="font-size:14px">${esc(z.e)}</div></div></div>`; }
  blk(n) { return `<div class="blocks jp">${n.split(/(\[[^\]]+\])/).filter((z) => z.trim()).map((z) => (z.startsWith('[') ? `<div class="blk n"><small>slot</small>${esc(z.slice(1, -1))}</div>` : `<div class="blk p"><small>fixed</small>${ruby(z.trim())}</div>`)).join('')}</div>`; }
  unitPage(u) {
    const U = CO().units[u], ust = unitState(u), dn = lesDone(u), nl = Math.min(dn, 4);
    const icons = `<span class="ic"><span>${I('ear')}</span><span>${I('mic')}</span><span>${I('pen')}</span><span>${I('chat')}</span></span>`;
    const L = U.lessons.map((x, l) => { const st = lesState(u, l); return `<button class="les ${st}" ${st === 'lock' ? `data-a="locked" data-m="Finish Lesson ${l} first"` : `data-a="go:lesson" data-arg="[${u},${l}]"`}>${icons}<span class="tx"><b>Lesson ${l + 1} · ${esc(x.t)}</b><span class="jp">${this.teaser(x)}</span><span class="jp">${ruby(x.ex[0] ? x.ex[0].s : '')}</span></span><span class="st">${I(st === 'done' ? 'check' : st === 'now' ? 'next' : 'lock')}</span></button>`; }).join('');
    const tips = `<button class="les tips" data-a="go:tips:${u}"><span class="sq">${I('bulb')}</span><span class="tx"><b>Tips</b><span>Every word and block in this unit, with notes</span></span><span class="st">${I('next')}</span></button>`;
    const eOpen = dn >= 5 && ust !== 'lock', mis = `<button class="les ${eOpen ? '' : 'lock'}" ${eOpen ? `data-a="go:enc" data-arg="${u}"` : 'data-a="locked" data-m="Finish the 5 lessons to open the encounter"'}><span class="sq m">${I('chat')}</span><span class="tx"><b>Encounter · ${esc(U.enc.title)}</b><span>A real chat on your trip. Stamps the map.</span></span><span class="st">${I(CS().enc[u] ? 'check' : eOpen ? 'next' : 'lock')}</span></button>`;
    const sOpen = dn >= 2 && ust !== 'lock', story = `<button class="les ${sOpen ? '' : 'lock'}" ${sOpen ? `data-a="go:read" data-arg="${u}"` : 'data-a="locked" data-m="The story opens after Lesson 2"'}><span class="sq g">${I('book')}</span><span class="tx"><b>Story · Reading</b><span class="jp">${ruby(U.story.title)}</span></span><span class="st">${I(CS().story[u] ? 'check' : sOpen ? 'next' : 'lock')}</span></button><button class="les ${sOpen ? '' : 'lock'}" ${sOpen ? `data-a="go:speak" data-arg="${u}"` : 'data-a="locked" data-m="The story opens after Lesson 2"'}><span class="sq g">${I('mic')}</span><span class="tx"><b>Story · Speaking</b><span>Say your lines out loud</span></span><span class="st">${I(sOpen ? 'next' : 'lock')}</span></button>`;
    const h = `<div class="ph"><div class="row"><button class="back" data-a="home" aria-label="Back">${I('back')}</button><span class="med sm ${ust}">${I(U.icon)}</span><h2>${esc(U.title)}</h2></div><p>Stage ${U.stage} · Unit ${u + 1} · ${esc(U.place)}</p><div class="ubar"><i style="width:${(Math.min(dn, 5) + (CS().enc[u] ? 1 : 0)) / 6 * 100}%"></i></div></div>`;
    const cta = ust === 'lock' ? `<button class="btn" data-a="go:quiz" data-arg='{"mode":"test","u":${u}}'>Test out of ${esc(U.title)}</button>` : ust === 'now' && dn >= 5 ? `<button class="btn" data-a="go:enc" data-arg="${u}">Start the encounter</button>` : `<button class="btn" data-a="go:lesson" data-arg="[${u},${ust === 'done' ? 0 : nl}]">${ust === 'done' ? 'Practise again' : 'Continue'} · Lesson ${ust === 'done' ? 1 : nl + 1} · ${esc(U.lessons[ust === 'done' ? 0 : nl].t)}</button>`;
    if (this.pc) return `<div class="scroll">${h}<div class="unitgrid" style="padding:0 0 30px"><div><span class="pill">Learn by doing</span><div class="rows">${L}${tips}</div></div><div><span class="pill">Encounter</span><div class="rows">${mis}</div><span class="pill g">Practice with a story</span><div class="rows">${story}</div><div class="rows" style="margin-top:18px">${cta}</div></div></div></div>`;
    return `<div class="scroll">${h}<span class="pill">Learn by doing</span><div class="rows">${L}${tips}</div><span class="pill">Encounter</span><div class="rows">${mis}</div><span class="pill g">Practice with a story</span><div class="rows" style="padding-bottom:24px">${story}</div></div><div class="sticky">${cta}</div>`;
  }
  abcPage(hd) {
    const lit = learntLetters(), ja = LANG() === 'ja', kt = this.s.kt || 0;
    const kanji = CO().units.flatMap((u) => u.letters).filter((x) => /[㐀-鿿]/.test(x.c));
    const sets = ja ? [['Hiragana', 'あ', [...HIRA]], ['Katakana', 'ア', [...KATA]], ['Kanji', '字', kanji.map((x) => x.c)]] : [['Consonants', 'ㄱ', [...KO_C]], ['Vowels', 'ㅏ', [...KO_V]]];
    const [, , set] = sets[kt] || sets[0], n = set.filter((k) => lit.has(k)).length;
    const tabs = `<div class="seg ktab" role="tablist">${sets.map(([t, g], i) => `<button data-a="kt:${i}" aria-pressed="${kt === i}">${t} <small>${g}</small></button>`).join('')}</div>`;
    const sub = ja ? ['Hiragana spells everyday Japanese words. Lit ones are learnt in your lessons. Tap any letter to trace it.', 'Katakana spells foreign words: コーヒー (coffee), ホテル (hotel). It arrives in Stage 2.', 'About 100 kanji arrive in Stages 3 to 5, always with their reading on top at first.'][kt] : ['Hangul has 19 consonants. They arrive in your lessons; lit ones are learnt. Tap any letter to trace it.', 'and 21 vowels, written next to or under the consonant: 가, 고.'][kt];
    const cell = (k) => { const info = letterInfo(k), r = info.r ? (/[㐀-鿿]/.test(k) ? info.r : info.r) : letterRoma(k); return `<button class="${lit.has(k) ? 'on' : ''}" data-a="go:trace:${encodeURIComponent(k)}">${k}<small>${esc(info.m || r)}</small></button>`; };
    return `<div class="scroll">${hd(ja ? 'Letters' : 'Hangul', sub)}${tabs}<p class="kcount">${n} of ${set.length} learnt</p><div class="kana jp ${kt === 2 ? 'kj' : ''}" style="padding-bottom:24px">${set.length ? set.map(cell).join('') : '<p class="empty">Kanji arrive in Stage 3.</p>'}</div></div>`;
  }
  settings(hd) {
    const tg = (k) => `<button class="tog" role="switch" aria-checked="${!!OPT()[k]}" data-a="opt:${k}" aria-label="${k}"><i></i></button>`;
    const row = (ic, name, right, act) => `<${act ? `button data-a="${act}"` : 'div'} class="li"><span class="ci">${I(ic)}</span><b>${name}</b>${right}</${act ? 'button' : 'div'}>`, val = (t) => `<span class="val">${t}</span>`;
    const dk = ST.theme !== 'light', g = (t, rows) => `<p class="sgrp">${t}</p><div class="list">${rows}</div>`;
    const look = `<span class="seg"><button data-a="theme:dark" aria-pressed="${dk}">Ink</button><button data-a="theme:light" aria-pressed="${!dk}">Paper</button></span>`;
    const left = g('You', `<div class="li"><span class="ci">${I('me')}</span><b>Name</b><input id="nm" class="inp" maxlength="24" placeholder="Traveller" value="${esc(ST.name)}" aria-label="Your name"></div>` + row('photo', 'Profile picture', val('Change ›'), 'sheet:avatar'))
      + g('Learning', row('globe', 'Course', `<span class="seg"><button data-a="course:ja" aria-pressed="${LANG() === 'ja'}">日本語</button><button data-a="course:ko" aria-pressed="${LANG() === 'ko'}">한국어</button></span>`) + row('target', 'Daily goal', val(`${ST.goal} lesson${ST.goal > 1 ? 's' : ''} ›`), 'goal') + row('abc', LANG() === 'ko' ? 'Romanisation' : 'Romaji', tg('romaji')) + (LANG() === 'ja' ? row('learn', 'Furigana over kanji', tg('furi')) : ''))
      + g('Sound', row('play', 'Voice', `<span class="seg"><button data-a="voice:google" aria-pressed="${OPT().voice !== 'device'}">Google · online</button><button data-a="voice:device" aria-pressed="${OPT().voice === 'device'}">Device · offline</button></span>`) + row('slow', 'Slower voice', tg('slow')) + row('boost', 'Sound effects', tg('sfx')));
    const right = g('Look', row('me', 'Theme', look)) + (isAndroid() ? g('Reminder', row('bell', 'Daily reminder', tg('remind')) + (OPT().remind ? row('clock', 'Time', val(OPT().remindAt + ' ›'), 'remindAt') : '')) : '')
      + g('Your data', row('download', 'Save a backup', val('Export ›'), 'backup') + row('upload', 'Restore a backup', val('Import ›'), 'restorefile') + row('trash', 'Erase all progress', val('›'), 'sheet:erase'))
      + g('About', row('book', 'Version', val(VERSION)) + row('cards', 'Cards in memory', val(myCards().length)));
    return `<div class="scroll">${hd('Settings')}<div class="${this.pc ? 'pcgrid' : ''}" style="padding-bottom:24px"><div>${left}</div><div>${right}</div></div></div>`;
  }
  finish(i) {
    const m = Math.floor(i.secs / 60), sc = String(i.secs % 60).padStart(2, '0');
    const tile = (cls, ic, lbl, v) => `<div class="ftile ${cls}"><small>${lbl}</small><b>${ic}${v}</b></div>`;
    return `<div class="lb fin">${i.fail ? `<div class="stamp jp off">${SEAL[LANG()]}</div>` : `<div class="stamp jp">${SEAL[LANG()]}</div>`}<h3 class="t">${esc(i.head)}</h3><p>${esc(i.sub || '')}</p><div class="ftiles">${tile('x', I('boost'), 'Total XP', '+' + i.xp)}${tile('t', I('clock'), 'Time', `${m}:${sc}`)}${tile('a', I('target'), i.score ? 'Score' : 'Accuracy', i.acc + '%')}</div>${i.extra ? `<p class="small">${esc(i.extra)}</p>` : ''}</div><div class="lfoot"><button class="btn" data-a="fin">Continue</button></div>`;
  }
  streakup() {
    const w = this.week(), rec = dayRec();
    return `<div class="lb fin"><div class="bigflame">${I('flame')}</div><div class="snum"><span class="old">${ST.streak - 1}</span><b>${ST.streak}</b></div><h3 class="t">day streak!</h3><p>${ST.streak === 1 ? 'Day one. Come back tomorrow to keep it going.' : `You kept it going. Come back tomorrow for day ${ST.streak + 1}.`}</p><div class="wkrow">${w.map((d) => `<span class="${d.on ? 'on' : ''} ${d.today ? 'now' : ''}"><i>${d.on ? I(d.sh ? 'shield' : 'check') : ''}</i>${d.c}</span>`).join('')}</div><p class="small">Daily goal: ${Math.min(rec.n, ST.goal)} of ${ST.goal} lessons${rec.n >= ST.goal ? ' · done!' : ''}${ST.streak % 7 === 0 && ST.shields ? ' · you earned a streak shield' : ''}</p></div><div class="lfoot"><button class="btn" data-a="fin">Continue</button></div>`;
  }
  ob(k) {
    const top = (n) => `<div class="lt"><span style="width:28px"></span><div class="prog"><i style="width:${n / 4 * 100}%"></i></div></div>`;
    if (!k) return `<div class="welcome"><div class="wl lart" data-land="hero"></div><div class="wtx"><span class="big2">${logo(76)}</span><h1 class="t">Kotobu</h1><p>Learn the Japanese or Korean you need for your trip, one small step a day.</p><button class="btn" data-a="ob:start">Get started</button><button class="btn n" data-a="ob:have">Restore my progress from a backup</button></div></div>`;
    const opt = (act, big, t, sub, on) => `<button class="obo ${on ? 'on' : ''}" data-a="${act}"><span class="jp">${big}</span><span class="tx"><b>${t}</b><span>${sub}</span></span></button>`;
    if (k === 1) return `${top(1)}<div class="lb"><p class="q">What do you want to learn?</p>${opt('ob:lang:ja', 'あ', 'Japanese', 'For Tokyo, Kyoto, Osaka…', LANG() === 'ja')}${opt('ob:lang:ko', '가', 'Korean', 'For Seoul, Busan, Jeju…', LANG() === 'ko')}<p class="mute" style="margin:0;font-size:14px">You can add the other one later. Each keeps its own path.</p></div>`;
    if (k === 2) return `${top(2)}<div class="lb"><p class="q">How much a day?</p><p style="margin:0;color:var(--mute)">A lesson takes about 5 minutes. You can change this later.</p>${[[1, 'Easy', '1 lesson · 5 min'], [2, 'Steady', '2 lessons · 10 min'], [3, 'Serious', '3 lessons · 15 min']].map(([n, t, sub]) => opt('ob:goal:' + n, n, t, sub, ST.goal === n)).join('')}</div>`;
    if (k === 3) return `${top(3)}<div class="lb"><p class="q">How much ${LANG() === 'ko' ? 'Korean' : 'Japanese'} do you know?</p>${opt('ob:lvl:0', '0', 'I\'m new', 'Start at the first stop: ' + esc(CO().units[0].title), false)}${opt('ob:lvl:1', '1', 'I know a few words', 'Start at the beginning, test out of any stop later', false)}${opt('ob:lvl:2', '2', 'I know the basics', 'Take a short test on the path to skip ahead', false)}</div>`;
    return `${top(4)}<div class="lb fin"><div class="stamp jp">${SEAL[LANG()]}</div><h3 class="t">Your trip starts at ${esc(CO().units[0].title)}</h3><p>Lesson 1 is "${esc(CO().units[0].lessons[0].t)}". About five minutes.</p></div><div class="lfoot"><button class="btn" data-a="ob:done">Go to my path</button></div>`;
  }

  /* ----- runs: lessons, encounters, stories, reviews, quizzes and games ----- */
  prep() {
    const p = this.v.page, a = this.v.arg, s = this.s;
    if (p === 'lesson') { s.plan = this.planLesson(a[0], a[1]); this.prepStep(s.plan[0]); }
    if (p === 'enc') { s.turn = 0; s.log = []; s.order = []; setTimeout(() => say(CO().units[a].enc.turns[0].them.s), 400); }
    if (p === 'read' || p === 'speak') { const U = CO().units[a]; s.lines = U.story.lines; s.qs = U.story.qs.map((q) => { const o = shuffle([q.a, ...q.wrong]); return { q: q.q, opts: o, ri: o.indexOf(q.a) }; }); s.phase = 'read'; }
    if (p === 'flash') { const extra = a && a !== 'flash' ? a : ''; const d = extra === 'weak' ? myCards().filter((c) => c.reps).sort((x, y) => x.s - y.s).slice(0, 12) : dueCards().slice(0, 30); s.deck = d.length ? d : []; s.extra = extra; if (s.deck[0] && s.deck[0].k === 'x') setTimeout(() => say(s.deck[0].x.s), 300); }
    if (p === 'quiz') s.qs = this.makeQuiz(a);
    if (p === 'match') { const W = shuffle(gameWords()).slice(0, 6); s.items = W; s.R = shuffle(W.map((_, i) => i)); s.m = { gone: [] }; }
    if (p === 'karuta') { s.pool = gameWords(); s.rounds = 8; this.karutaRound(); }
    if (p === 'sushi') { s.pool = gameWords(); s.lives = 3; s.rounds = 10; this.sushiRound(); }
    if (p === 'train') { s.sents = shuffle(learntExamples().filter((z) => chunks(z.s).length >= 2)).slice(0, 5); this.buildPrep(s.sents[0]); }
    if (p === 'trace') s.k = decodeURIComponent(a);
  }
  // Beta 20 lesson (~5 minutes): warm-up → letters → each new word met and checked at once (three kinds of check)
  // → pairing → the sentences → listening and fill the gap → building blocks (English → target, target → English,
  // dictation) → comprehension (pick the right reply, a short listened dialogue) → say it → the mistakes again.
  // Each group keeps its exercises but shuffles their order, so no two lessons feel the same.
  planLesson(u, l) {
    const U = CO().units[u], x = U.lessons[l], items = itemsOf(x), lets = lessonLetters(u, l), steps = [];
    const prevItems = CO().units.slice(0, u + 1).flatMap((uu) => uu.lessons.slice(0, uu.i === u ? l : 5).flatMap(itemsOf)).filter((z) => z.kind === 'w' || chunks(z.s).length <= 3);
    const pool = CO().units.slice(0, Math.max(u + 2, 3)).flatMap((uu) => uu.lessons.flatMap(itemsOf));
    const wPool = pool.filter((z) => z.kind === 'w'), sPool = pool.map((z) => z.s).filter((z) => chunks(z).length > 1);
    const meanQ = (w, kick) => ({ k: 'pick', kick, q: 'What does this mean?', show: w, ...this.opts(w.e, pool.filter((z) => z.kind === w.kind).map((z) => z.e)), item: w });
    const recallQ = (w, kick) => ({ k: 'pick', kick, q: `Which one means "${w.e}"?`, jp: true, ...this.opts(w.s, pool.filter((z) => z.kind === w.kind).map((z) => z.s)), item: w });
    const hearQ = (w, kick) => ({ k: 'pick', kick, q: 'What did you hear?', play: w.s, auto: true, ...this.opts(w.e, pool.filter((z) => z.kind === w.kind).map((z) => z.e)), item: w });
    // warm-up from earlier lessons: read it or hear it
    if (prevItems.length) { const recent = prevItems.slice(-30), w = recent[Math.floor(rnd() * recent.length)]; steps.push(rnd() < 0.5 ? meanQ(w, 'Warm-up · from last time') : hearQ(w, 'Warm-up · listen')); }
    if (lets.length) { steps.push({ k: 'letters', lets }); const t = lets[Math.floor(rnd() * lets.length)], all = U.letters.concat(CO().units[Math.max(0, u - 1)].letters); const rr = (z) => z.r || letterRoma(z.c); steps.push({ k: 'pick', kick: 'Letters', q: 'Which sound is this?', big: t.c, play: t.c, ...this.opts(rr(t), all.map(rr)), item: { s: t.c, e: rr(t) } }); }
    const ws = items.filter((z) => z.kind === 'w'), ex = x.ex, checks = [hearQ, recallQ, meanQ];
    ws.forEach((w, i) => { steps.push({ k: 'meetw', w, auto: true, play: w.s, n: i + 1, of: ws.length }); steps.push(checks[(i + l) % 3](w, 'Quick check')); });
    const mItems = uniq(ws.concat(ex.slice(0, Math.max(1, 4 - ws.length))).concat(prevItems.slice(-2))).slice(0, 4);
    if (mItems.length >= 3) steps.push({ k: 'match', items: mItems, R: shuffle(mItems.map((_, i) => i)), sound: (u + l) % 2 === 1 });
    steps.push({ k: 'meet', x });
    const e0 = ex[0], e1 = ex[1] || ex[0];
    const A = [], B = [], C = [];
    if (e0) A.push({ k: 'pick', kick: 'Listen', q: 'Which one did you hear?', play: e0.s, auto: true, jp: true, ...this.opts(e0.s, sPool), item: e0 });
    if (e1) { const g = this.gapOf(e1, ws, pool); if (g) A.push(g); }
    if (e0 && this.enTiles(e0, pool)) B.push({ k: 'buildE', z: e0, pool }); else if (e0) B.push(meanQ({ ...e0, kind: 'x' }, 'Read it'));
    if (e1) B.push({ k: 'build', z: e1, pool });
    const short = ex.filter((z) => chunks(z.s).length >= 2 && chunks(z.s).length <= 4);
    if (short.length && l % 2 === 0) B.push({ k: 'dict', z: short[short.length - 1], auto: true, play: short[short.length - 1].s });
    const T = (U.enc ? U.enc.turns : []).filter((t) => t.opts.length >= 2 && t.opts.some((o) => o.ok));
    if (T.length) { const t = T[l % T.length], o = shuffle(t.opts); C.push({ k: 'reply', them: t.them, o, opts: o.map((z) => z.s), ri: o.findIndex((z) => z.ok), item: { s: o.find((z) => z.ok).s, e: o.find((z) => z.ok).e, kind: 'x' }, auto: true, play: t.them.s, who: U.enc.who }); }
    const SL = U.story ? U.story.lines : [];
    if (l >= 1 && SL.length >= 3) { const i = (l * 2) % (SL.length - 1), pair = [SL[i], SL[i + 1]], ask = pair[Math.floor(rnd() * 2)], others = SL.filter((z) => z !== ask).map((z) => z.e).concat(pool.filter((z) => z.kind === 'x').map((z) => z.e));
      C.push({ k: 'dialog', lines: pair, ask, q: ask.who === 'You' ? 'What do you say?' : `What does ${ask.who} say?`, ...this.opts(ask.e, others), item: null }); }
    steps.push(...shuffle(A), ...B.slice(0, 1), ...shuffle(B.slice(1)), ...shuffle(C));
    if (ex.length) steps.push({ k: 'say', z: ex[ex.length - 1] });
    return steps;
  }
  // English word tiles for building a translation (null when the English is too long or has notes in brackets).
  enTiles(z, pool) {
    if (/[()\/]/.test(z.e)) return null;
    const words = z.e.replace(/[.!?,;:"]/g, '').split(/\s+/).filter(Boolean); if (words.length < 2 || words.length > 9) return null;
    const lw = words.map((w) => w.toLowerCase()), dis = uniq(pool.flatMap((q) => q.e.replace(/[.!?,;:"()\/]/g, '').split(/\s+/)).filter((w) => w.length > 2 && !lw.includes(w.toLowerCase())));
    return { words, dis: pickN(dis, 2) };
  }
  opts(right, from, n = 3) { const o = shuffle(uniq([right, ...pickN(uniq(from).filter((z) => z !== right && z), n - 1)])); return { opts: o, ri: o.indexOf(right) }; }
  gapOf(z, ws, pool) {
    const ch = chunks(z.s); if (ch.length < 2) return null;
    let hi = ch.findIndex((c) => ws.some((w) => bare(c).startsWith(plain(w.s)))); if (hi < 0) hi = ch.reduce((m, c, i) => (bare(c).length > bare(ch[m]).length ? i : m), 0);
    const ans = bareR(ch[hi]), dis = uniq(pool.flatMap((q) => chunks(q.s).map(bareR))).filter((c) => c && plain(c) !== plain(ans) && plain(c).length > 1);
    return { k: 'gap', z, hi, ans, ...this.opts(ans, dis) };
  }
  buildPrep(z, en) {
    const s = this.s;
    if (en) { const t = this.enTiles(z, CO().units.flatMap((u) => u.lessons.flatMap(itemsOf))) || { words: z.e.split(/\s+/), dis: [] }; const tiles = shuffle([...t.words.map((w, i) => [w, i]), ...t.dis.map((w) => [w, -1])]); Object.assign(s, { tiles, parts: t.words, need: t.words.length, built: [], done: false, target: z.s, en: true }); return; }
    s.en = false;
    const parts = chunks(z.s).map(bareR), pool = CO().units.flatMap((u) => u.lessons.flatMap((x) => x.ex));
    const extra = shuffle(pool).map((q) => bareR(chunks(q.s)[0])).find((c) => !parts.includes(c)) || '…';
    const tiles = shuffle([...parts.map((t, i) => [t, i]), [extra, -1]]); s.tiles = tiles; s.parts = parts; s.order = tiles.map((t) => t[1]); s.need = parts.length; s.built = []; s.done = false; s.target = z.s;
  }
  prepStep(st) {
    const s = this.s; if (!st) return;
    if (st.k === 'build' || st.k === 'dict') this.buildPrep(st.z); if (st.k === 'buildE') this.buildPrep(st.z, true); if (st.k === 'match') s.m = { gone: [] };
    if (st.k === 'dialog') setTimeout(() => sayAll(st.lines.map((z) => z.s)), 300);
    else if (st.auto && st.play) setTimeout(() => say(st.play), 300);
  }
  mark(ok, item) { const s = this.s; s.tries++; if (ok) { s.right++; s.combo = (s.combo || 0) + 1; s.best = Math.max(s.best || 0, s.combo); } else { s.miss++; s.combo = 0; if (item && !s.xs.some((z) => z.s === item.s)) s.xs.push(item); } sfx(ok ? 'correct' : 'wrong'); }
  pick(i) {
    const s = this.s, st = this.cur(); if (s.pick != null || !st) return;
    s.pick = i; const ok = i === st.ri; this.mark(ok, st.item); if (this.v.page === 'lesson') { if (st.k === 'reply') say(st.opts[st.ri]); else if (st.play && ok && !st.auto) say(st.play); }
    if (this.v.page === 'quiz' && st.listen && ok) say(st.opts[st.ri]);
    this.draw();
  }
  cur() { const s = this.s, p = this.v.page; if (p === 'lesson') return s.plan[s.step] || s.again; if (p === 'karuta') return { ri: s.ri, item: s.cur }; if (p === 'quiz') return s.qs[s.step]; if (p === 'read' || p === 'speak') return s.qs[s.qi]; return null; }
  next() {
    const s = this.s, p = this.v.page; stopVoice();
    if (p === 'lesson') {
      Object.assign(s, { pick: null, built: [], done: false, heard: false, nomic: false, tiles: null });
      if (s.step < s.plan.length - 1) {
        s.step++; const st = s.plan[s.step];
        this.prepStep(st);
        this.anim = 'step'; return this.draw();
      }
      if (s.xs.length) { // the mistakes-again round
        const it = s.xs.shift(), pool = CO().units.flatMap((u) => u.lessons.flatMap(itemsOf)).filter((z) => (z.kind === 'x') === (chunks(it.s).length > 1));
        s.agN = (s.agN || 0) + 1;
        s.again = s.agN % 2 ? { k: 'pick', kick: 'Mistakes come back · one more time', q: `Which one means "${it.e}"?`, jp: true, ...this.opts(it.s, pool.map((z) => z.s)), item: null }
          : { k: 'pick', kick: 'Mistakes come back · listen', q: 'What did you hear?', play: it.s, auto: true, ...this.opts(it.e, pool.map((z) => z.e)), item: null };
        this.prepStep(s.again);
        s.step = Math.max(s.step + 1, s.plan.length); this.anim = 'step'; return this.draw();
      }
      return this.complete();
    }
    if (p === 'quiz') { if (s.step >= s.qs.length - 1) return this.complete(); s.step++; s.pick = null; s.built = []; const st = s.qs[s.step]; if (st.k === 'build') this.buildPrep(st.z); if (st.listen) setTimeout(() => say(st.play), 250); this.anim = 'step'; return this.draw(); }
    if (p === 'read') { if (s.phase === 'read' && !s.qs.length) return this.complete(); if (s.phase === 'read') { s.phase = 'q'; s.qi = 0; s.pick = null; s.w = null; this.anim = 'step'; return this.draw(); } if (s.qi >= s.qs.length - 1) return this.complete(); s.qi++; s.pick = null; this.anim = 'step'; return this.draw(); }
    if (p === 'speak') { s.li = (s.li || 0) + 1; s.heard = false; s.step++; if (s.li >= this.myLines().length) return this.complete(); this.anim = 'step'; return this.draw(); }
    if (p === 'train') { s.step++; if (s.step >= s.sents.length) return this.complete(); this.buildPrep(s.sents[s.step]); this.anim = 'step'; return this.draw(); }
    if (p === 'karuta') { if (s.step >= s.rounds - 1) return this.complete(); s.step++; this.karutaRound(); this.anim = 'step'; return this.draw(); }
    if (p === 'trace' || p === 'match' || p === 'enc') return this.complete();
  }
  rec() {
    const s = this.s; if (s.rec) { MIC.stop(); return; }
    s.rec = true; this.draw();
    MIC.start((ok) => { s.rec = false; s.heard = ok; s.nomic = !ok; if (ok) { s.tries++; s.right++; s.step = Math.max(s.step, 1); } this.draw(); });
  }
  card(g) {
    const s = this.s, c = s.deck[s.step]; if (!c) return;
    if (!s.extra) { grade(c, g + 1); if (g === 0) s.deck.push(c); }
    s.tries++; if (g > 0) s.right++; s.n = (s.n || 0) + 1;
    sfx(['again', 'good', 'good', 'easy'][g]);
    s.flip = false; s.step++;
    if (s.step >= s.deck.length || s.step >= 40) return this.complete();
    const nx = s.deck[s.step]; if (nx && nx.k === 'l') setTimeout(() => say(nx.x.s), 200);
    this.anim = 'step'; this.draw();
  }
  matchTap(side, i) {
    const s = this.s, st = this.v.page === 'lesson' ? s.plan[s.step] : s, m = s.m || (s.m = { gone: [] });
    if (m.gone.includes(i)) return; m[side] = i; m.bad = null;
    if (side === 'L') say(st.items[i].s);
    if (m.L != null && m.R != null) { const ok = m.L === m.R; this.mark(ok); if (ok) m.gone.push(m.L); else m.bad = [m.L, m.R]; m.L = m.R = null; }
    if (this.v.page === 'match' && m.gone.length === st.items.length) return this.complete();
    this.draw();
  }
  encPick(i) {
    const s = this.s, U = CO().units[this.v.arg], T = U.enc.turns, t = T[s.turn], o = s.order[s.turn][i];
    if (s.done || !t) return;
    const op = t.opts[o]; this.mark(op.ok);
    s.log.push({ me: op, ok: op.ok });
    if (op.ok) { s.turn++; const nx = T[s.turn]; if (nx) setTimeout(() => say(nx.them.s), 350); if (!nx || !nx.opts.length) s.done = true; }
    this.draw();
  }
  myLines() { const L = this.s.lines, me = L.filter((z) => z.who === 'You'); return me.length ? me : L.filter((z) => z.who === FRIEND[LANG()]); }
  karutaRound() { const s = this.s, w = s.pool[Math.floor(rnd() * s.pool.length)], o = shuffle(uniq([w, ...pickN(s.pool.filter((z) => z.s !== w.s), 5)])); s.cur = w; s.opts = o; s.ri = o.indexOf(w); s.pick = null; setTimeout(() => say(w.s), 300); }
  sushiRound() { const s = this.s, w = s.pool[Math.floor(rnd() * s.pool.length)], o = shuffle(uniq([w, ...pickN(s.pool.filter((z) => z.s !== w.s), 3)])); s.cur = w; s.plates = o; s.ri = o.indexOf(w); s.gone = []; s.key = (s.key || 0) + 1; clearTimeout(this.sushiT); const key = s.key; this.sushiT = setTimeout(() => { if (this.s === s && s.key === key && this.v.page === 'sushi') { s.lives--; s.tries++; s.xs.push(w); sfx('wrong'); this.sushiAfter(); } }, 9000); }
  sushiTap(i) { const s = this.s; if (s.gone.includes(i)) return; if (i === s.ri) { s.tries++; s.right++; sfx('correct'); say(s.cur.s); this.sushiAfter(); } else { s.gone.push(i); s.lives--; s.tries++; sfx('wrong'); if (s.lives <= 0) this.sushiAfter(); else this.draw(); } }
  sushiAfter() { const s = this.s; clearTimeout(this.sushiT); s.step++; if (s.lives <= 0 || s.step >= s.rounds) return this.complete(); this.sushiRound(); this.anim = 'step'; this.draw(); }
  makeQuiz(a) {
    const mode = a.mode, U = CO().units;
    let src = [], N = 10, title = 'Quick quiz';
    const take = (us) => us.flatMap((u) => u.lessons.flatMap(itemsOf));
    if (mode === 'test') { src = take([U[a.u]]); N = 10; title = 'Test out · ' + U[a.u].title; }
    else if (mode === 'review') { src = take(CO().stages[a.s - 1].units); N = 20; title = `Stage ${a.s} review`; }
    else if (mode === 'exam') { src = take(U.filter((u) => u.stage <= 5)); N = 30; title = 'Level 1 exam'; }
    else if (mode === 'daily') { src = myCards().filter((c) => c.k === 'w' || c.k === 'x').map((c) => ({ s: c.x.s, e: c.x.e, kind: c.k })); N = 10; title = 'Daily challenge'; }
    else { const k = mode === 'blocks' ? 'x' : 'w'; src = myCards().filter((c) => (mode === 'listen' ? c.k === 'x' || c.k === 'w' : c.k === k)).map((c) => ({ s: c.x.s, e: c.x.e, kind: c.k })); title = { words: 'Vocabulary drill', blocks: 'Block drill', listen: 'Listening drill', quiz: 'Quick quiz' }[mode] || 'Quick quiz'; }
    if (mode === 'reading') return this.readingQuiz();
    src = uniq(src); this.s.title = title; this.s.mode = mode;
    const pool = src.length >= 4 ? src : take(U.slice(0, 2)), out = [];
    const items = shuffle(src).slice(0, N);
    items.forEach((it, i) => {
      const kind = mode === 'listen' ? 'listen' : mode === 'blocks' ? (i % 2 ? 'build' : 'gap') : ['mean', 'rev', 'listen', it.kind === 'x' ? 'gap' : 'mean', it.kind === 'x' ? 'build' : 'rev'][i % 5];
      if (kind === 'mean') out.push({ k: 'pick', q: 'What does this mean?', show: it, ...this.opts(it.e, pool.filter((z) => z.kind === it.kind).map((z) => z.e)) });
      else if (kind === 'rev') out.push({ k: 'pick', q: `Which one means "${it.e}"?`, jp: true, ...this.opts(it.s, pool.filter((z) => z.kind === it.kind).map((z) => z.s)) });
      else if (kind === 'listen') { out.push({ k: 'pick', q: 'Which one did you hear?', play: it.s, listen: true, jp: true, ...this.opts(it.s, pool.filter((z) => z.kind === it.kind).map((z) => z.s)) }); }
      else if (kind === 'gap') { const g = this.gapOf(it, [], pool); out.push(g || { k: 'pick', q: 'What does this mean?', show: it, ...this.opts(it.e, pool.map((z) => z.e)) }); }
      else out.push({ k: 'build', z: it });
    });
    if (out[0] && out[0].k === 'build') this.buildPrep(out[0].z);
    if (out[0] && out[0].listen) setTimeout(() => say(out[0].play), 300);
    return out;
  }
  readingQuiz() { const done = CO().units.filter((u) => lesDone(u.i) >= 2); this.s.title = 'Listening and reading'; this.s.mode = 'reading'; const out = []; shuffle(done).slice(0, 4).forEach((u) => u.story.qs.forEach((q) => { const o = shuffle([q.a, ...q.wrong]); out.push({ k: 'pick', q: q.q, sub: u.story.title, ...{ opts: o, ri: o.indexOf(q.a) } }); })); return out.slice(0, 8); }

  run(p, a) {
    const s = this.s, tops = (n, at = s.step) => `<div class="lt"><button class="back" data-a="quit" aria-label="Close">×</button><div class="prog"><i style="width:${Math.min(100, (at / n) * 100)}%"></i></div>${p === 'lesson' && s.combo >= 3 ? `<span class="combo">${I('flame')}${s.combo}</span>` : ''}${s.miss && p === 'lesson' ? `<span class="miss">${I('replay')}${s.xs.length}</span>` : ''}</div>`;
    const wrap = (n, body, foot, at) => `${tops(n, at)}<div class="lb">${body}</div><div class="lfoot">${foot}</div>`;
    const cont = (lbl = 'Continue', dis) => `<button class="btn" data-a="next" ${dis ? 'disabled' : ''}>${lbl}</button>`;
    const verdict = (ok, right, more = '') => `<div class="verd ${ok ? 'r' : 'w'}">${ok ? (s.combo >= 3 ? `${I('flame')} ${s.combo} in a row!` : PRAISE[(s.right + s.step) % PRAISE.length]) : 'Answer: <span class="jp">' + ruby(right) + '</span>'}${more ? `<small>${more}</small>` : ''}</div>`;
    const play = (t, big) => `<button class="play ${big ? 'big3' : ''}" data-a="play" data-t="${esc(plain(t))}" aria-label="Play">${I('play')}</button>`;
    const choose = (st) => `<div class="ch ${st.jp ? 'jp' : ''}">${st.opts.map((o, i) => `<button data-a="pick:${i}" class="${s.pick == null ? '' : i === st.ri ? 'r' : i === s.pick ? 'w' : ''}">${st.jp ? ruby(o) : esc(o)}</button>`).join('')}</div>`;
    const showItem = (z) => `<div class="nw">${play(z.s)}<div class="tx"><div class="big jp">${ruby(z.s)}</div><div class="rom">${esc(roma(z.s))}</div></div></div>`;
    const pickScreen = (st, N, last) => wrap(N, `${st.kick ? `<p class="kick">${st.kick}</p>` : ''}<p class="q">${esc(st.q)}</p>${st.sub ? `<p class="mute" style="margin:-6px 0 0">${ruby(st.sub)}</p>` : ''}${st.big ? `<div class="nw" style="justify-content:center">${play(st.play)}<div class="big jp" style="font-size:56px">${esc(st.big)}</div></div>` : ''}${st.show ? showItem(st.show) : ''}${st.play && !st.big && !st.show ? play(st.play, true) : ''}${choose(st)}`, (s.pick != null ? verdict(s.pick === st.ri, st.opts[st.ri]) : '') + cont(last ? 'Finish' : 'Continue', s.pick == null));
    const buildScreen = (z, N, kick, last, mode = 'ja') => { const b = s.built || [], full = b.length >= s.need, norm = (t) => plain(t).toLowerCase(), ok = full && b.map((ti) => norm(s.tiles[ti][0])).join(' ') === s.parts.map(norm).join(' '), jc = mode === 'en' ? '' : 'jp';
      const prompt = mode === 'en' ? `<p class="q">Build it in English</p><div class="nw">${play(z.s)}<div class="tx"><div class="big jp" style="font-size:22px">${ruby(z.s)}</div><div class="rom">${esc(roma(z.s))}</div></div></div>`
        : mode === 'dict' ? `<p class="q">Tap what you hear</p><div class="dictp">${play(z.s, true)}<button class="play slow" data-a="play" data-t="${esc(plain(z.s))}" data-slow="1" aria-label="Play slowly">${I('slow')}</button></div>`
        : `<p class="q">Build: "${esc(z.e)}"</p>`;
      const right = mode === 'en' ? z.e : z.s, more = mode === 'dict' && full ? esc(z.e) : mode === 'en' && full && !ok ? '' : '';
      return wrap(N, `<p class="kick">${kick}</p>${prompt}<div class="slot ${jc}">${b.map((ti, q) => `<button class="tile" data-a="untile:${q}">${ruby(s.tiles[ti][0])}</button>`).join('')}</div><div class="tiles ${jc}">${s.tiles.map((t, i) => `<button class="tile ${b.includes(i) ? 'used' : ''}" data-a="tile:${i}">${ruby(t[0])}</button>`).join('')}</div>${b.length && !full ? '<button data-a="clear" class="linkb">Clear</button>' : ''}`, (full ? verdict(ok, right, more) : '') + cont(last ? 'Finish' : 'Continue', !full)); };
    const matchBoard = (items, R, m, sound) => { const cls = (side, i) => (m.gone.includes(i) ? 'gone' : m[side] === i ? 'sel' : m.bad && m.bad[side === 'L' ? 0 : 1] === i ? 'bad' : ''); return `<div class="mgrid"><div>${items.map((z, i) => `<button class="mt jp ${sound && !m.gone.includes(i) ? 'snd' : ''} ${cls('L', i)}" data-a="m:L:${i}" aria-label="Sound ${i + 1}">${sound && !m.gone.includes(i) ? `${I('play')}<span>${i + 1}</span>` : ruby(z.s)}</button>`).join('')}</div><div>${R.map((i) => `<button class="mt ${cls('R', i)}" data-a="m:R:${i}">${esc(items[i].e)}</button>`).join('')}</div></div>`; };

    if (p === 'lesson') {
      const [u, l] = a, U = CO().units[u], x = U.lessons[l], N = s.plan.length + 1, st = s.plan[s.step] || s.again, last = s.step >= s.plan.length - 1 && !s.xs.length;
      if (!st) return wrap(N, '', cont('Finish'));
      if (st.k === 'meet') {
        const card = x.block ? `<div class="box">${this.blk(x.block.p)}<p style="margin:10px 0 0;color:var(--mute);font-size:14px">${esc(x.block.e)} · the red part stays the same, any word fits the blue slot.</p></div>` : '';
        const words = x.words.map((w) => `<div class="nw">${play(w.w)}<div class="tx"><div class="big jp">${ruby(w.w)}</div><div class="rom">${esc(roma(w.w))}</div><div class="mute" style="font-size:14px">${esc(w.e)}</div></div></div>`).join('');
        return wrap(N, `<p class="kick">${x.block ? 'New block' : 'In a sentence'}</p><p class="q">${esc(x.t)}</p>${card}${x.words.length ? '' : words}${x.ex.slice(0, 2).map((z) => this.line(z)).join('')}${x.tips[0] ? `<p class="tip">${I('bulb')}<span>${esc(x.tips[0])}</span></p>` : ''}`, cont('Got it'));
      }
      if (st.k === 'letters') return wrap(N, `<p class="kick">New letters</p><p class="q">${LANG() === 'ko' ? 'Hangul' : /[㐀-鿿]/.test(st.lets[0].c) ? 'Kanji' : /[ァ-ヶ]/.test(st.lets[0].c) ? 'Katakana' : 'Hiragana'}</p><div class="lets jp">${st.lets.map((z) => `<button data-a="play" data-t="${esc(z.c)}"><b>${esc(z.c)}</b><small>${esc(z.r || letterRoma(z.c))}${z.m ? ' · ' + esc(z.m) : ''}</small></button>`).join('')}</div><p class="mute" style="margin:0;font-size:14px">Tap a letter to hear it. Trace them any time in Letters.</p>`, cont('Got it'));
      if (st.k === 'meetw') { const w = st.w; return wrap(N, `<p class="kick">New word · ${st.n} of ${st.of}</p><div class="meetw"><button class="play big3" data-a="play" data-t="${esc(plain(w.s))}" aria-label="Play">${I('play')}</button><div class="big jp">${ruby(w.s)}</div><div class="rom">${esc(roma(w.s))}</div><b>${esc(w.e)}</b><button class="linkb" data-a="play" data-t="${esc(plain(w.s))}" data-slow="1">${I('slow')} Slower</button></div>`, cont('Got it')); }
      if (st.k === 'reply') { const o = st.o, picked = s.pick != null;
        return wrap(N, `<p class="kick">Comprehension · reply</p><p class="q">What's the best reply?</p><div class="chat2"><div class="bub them jp"><button class="play sm" data-a="play" data-t="${esc(plain(st.them.s))}" aria-label="Play">${I('play')}</button>${ruby(st.them.s)}${picked ? `<small>${esc(st.them.e)}</small>` : ''}</div></div>${choose({ ...st, jp: true })}`,
          (picked ? verdict(s.pick === st.ri, st.opts[st.ri], s.pick === st.ri ? esc(o[st.ri].e) : esc(o[s.pick].why || o[st.ri].e)) : '') + cont(last ? 'Finish' : 'Continue', !picked)); }
      if (st.k === 'dialog') { const picked = s.pick != null;
        return wrap(N, `<p class="kick">Comprehension · listen and read</p><p class="q">${esc(st.q)}</p><div class="chat2">${st.lines.map((z) => `<div class="bub ${z.who === 'You' ? 'me' : 'them'} jp"><span class="who2">${esc(z.who)}</span>${ruby(z.s)}${picked ? `<small>${esc(z.e)}</small>` : ''}</div>`).join('')}<button class="linkb" data-a="playall" style="align-self:center">${I('play')} Play the dialogue</button></div>${choose(st)}`,
          (picked ? verdict(s.pick === st.ri, st.opts[st.ri]) : '') + cont(last ? 'Finish' : 'Continue', !picked)); }
      if (st.k === 'buildE') { if (!s.tiles) this.buildPrep(st.z, true); return buildScreen(st.z, N, 'Building blocks · translate', last, 'en'); }
      if (st.k === 'dict') { if (!s.tiles) this.buildPrep(st.z); return buildScreen(st.z, N, 'Listening · dictation', last, 'dict'); }
      if (st.k === 'pick') return pickScreen(st, N, last);
      if (st.k === 'match') { const m = s.m || (s.m = { gone: [] }), done = m.gone.length === st.items.length; return wrap(N, `<p class="kick">${st.sound ? 'Pairing · listen' : 'Pairing'}</p><p class="q">${st.sound ? 'Tap a sound, then its meaning' : 'Tap the pairs'}</p>${matchBoard(st.items, st.R, m, st.sound)}`, (done ? '<div class="verd r">All pairs found!</div>' : '') + cont('Continue', !done)); }
      if (st.k === 'gap') { const ch = chunks(st.z.s), sent = ch.map((c, i) => (i === st.hi ? `<span class="gapb">${s.pick != null ? ruby(st.opts[s.pick]) : '&nbsp;'}</span>${esc(c.slice(bareR(c).length))}` : ruby(c))).join(' ');
        return wrap(N, `<p class="kick">Fill the gap</p><p class="q">"${esc(st.z.e)}"</p><div class="box gapline jp">${sent}</div>${choose({ ...st, jp: true })}`, (s.pick != null ? verdict(s.pick === st.ri, st.z.s) : '') + cont(last ? 'Finish' : 'Continue', s.pick == null)); }
      if (st.k === 'build') { if (!s.tiles) this.buildPrep(st.z); return buildScreen(st.z, N, 'Building blocks', last); }
      if (st.k === 'say') return this.sayScreen(wrap, N, st.z, last, cont);
    }
    if (p === 'quiz') {
      const st = s.qs[s.step], N = s.qs.length, last = s.step >= N - 1;
      if (!st) return wrap(1, `<p class="q">Nothing to practise yet</p><p class="mute">Finish a lesson and its words show up here.</p>`, `<button class="btn" data-a="quitok">Back</button>`);
      const kick = `${esc(s.title)} · ${s.step + 1} of ${N}`;
      if (st.k === 'build') { if (!s.tiles || s.target !== st.z.s) this.buildPrep(st.z); return buildScreen(st.z, N, kick, last); }
      if (st.k === 'gap') { const ch = chunks(st.z.s), sent = ch.map((c, i) => (i === st.hi ? `<span class="gapb">${s.pick != null ? ruby(st.opts[s.pick]) : '&nbsp;'}</span>${esc(c.slice(bareR(c).length))}` : ruby(c))).join(' ');
        return wrap(N, `<p class="kick">${kick}</p><p class="q">"${esc(st.z.e)}"</p><div class="box gapline jp">${sent}</div>${choose({ ...st, jp: true })}`, (s.pick != null ? verdict(s.pick === st.ri, st.z.s) : '') + cont(last ? 'Finish' : 'Continue', s.pick == null)); }
      return pickScreen({ ...st, kick }, N, last);
    }
    if (p === 'enc') {
      const U = CO().units[a], E = U.enc, T = E.turns, n = T.filter((t) => t.opts.length).length;
      let chat = '';
      const bubThem = (z) => `<div class="bub them jp"><button class="play sm" data-a="play" data-t="${esc(plain(z.s))}" aria-label="Play">${I('play')}</button>${ruby(z.s)}<small>${OPT().romaji ? esc(roma(z.s)) + ' · ' : ''}${esc(z.e)}</small></div>`;
      let ti = 0; chat += bubThem(T[0].them);
      s.log.forEach((m) => { chat += `<div class="bub me jp ${m.ok ? '' : 'no'}">${ruby(m.me.s)}<small>${esc(m.me.e)}</small></div>`; if (m.ok) { ti++; if (T[ti]) chat += bubThem(T[ti].them); } else chat += `<div class="coach">${I('bulb')}<span>${esc(m.me.why || 'Not quite. Try another way.')}</span></div>`; });
      const t = T[s.turn];
      if (t && t.opts.length && !s.order[s.turn]) s.order[s.turn] = shuffle(t.opts.map((_, i) => i));
      s.last = !!s.done; s.step = s.turn;
      const want = t && t.opts.find((o) => o.ok);
      return `${tops(n, s.turn)}<div class="lb chat"><p class="kick">Encounter · ${esc(E.title)}${E.who ? ` · ${esc(E.who)}` : ''}</p>${chat}</div><div class="lfoot">${s.done ? cont('Finish') : `<p class="goal">You want to say: <b>${esc(want.e)}</b></p><div class="ch jp">${s.order[s.turn].map((o, i) => `<button data-a="say:${i}">${ruby(t.opts[o].s)}</button>`).join('')}</div>`}</div>`;
    }
    if (p === 'read') {
      const U = CO().units[a], who = (z) => (z.who === 'You' ? 'me' : '');
      if (s.phase === 'q') { const st = s.qs[s.qi]; return wrap(s.qs.length + 1, `<p class="kick">Story · question ${s.qi + 1} of ${s.qs.length}</p><p class="q">${esc(st.q)}</p>${choose(st)}`, (s.pick != null ? verdict(s.pick === st.ri, st.opts[st.ri]) : '') + cont(s.qi >= s.qs.length - 1 ? 'Finish' : 'Next question', s.pick == null), s.qi + 1); }
      const sel = s.w ? s.w.split(':').map(Number) : null;
      const body = s.lines.map((z, li) => `<div class="sl ${who(z)}"><span class="av2">${esc(z.who.slice(0, 1))}</span><div><small>${esc(z.who)}</small><p class="jp">${chunks(z.s).map((c, k) => `<button class="tok ${sel && sel[0] === li && sel[1] === k ? 'on' : ''}" data-a="w:${li}:${k}">${ruby(c)}</button>`).join(' ')}<button class="play sm" data-a="play" data-t="${esc(plain(z.s))}" aria-label="Play">${I('play')}</button></p><span class="rom">${esc(roma(z.s))}</span>${s.tr ? `<em>${esc(z.e)}</em>` : ''}</div></div>`).join('');
      let pop = '';
      if (sel) { const c = chunks(s.lines[sel[0]].s)[sel[1]], d = lookup(LANG(), c); s.wsave = d ? { w: d.w, e: d.e } : null; pop = `<div class="wpop"><div><b class="jp">${ruby(d ? d.w : bareR(c))}</b><span class="rom">${esc(roma(d ? d.w : c))}</span><p>${d ? esc(d.e) + (d.rest ? ` <span class="mute">+ ${esc(d.rest)}${d.restE ? ': ' + esc(d.restE) : ''}</span>` : '') : esc(s.lines[sel[0]].e)}</p></div><button class="play" data-a="play" data-t="${esc(plain(bareR(c)))}" aria-label="Play">${I('play')}</button>${d ? `<button class="play" data-a="save" aria-label="Save">${I('mark')}</button>` : ''}</div>`; }
      return `<div class="scroll">${hdStory(U)}<div class="story2">${body}</div><div style="height:90px"></div></div>${pop}<div class="sticky"><button class="btn" data-a="next">Questions</button></div>`;
    }
    if (p === 'speak') {
      const L = this.myLines(), z = L[s.li || 0], idx = s.lines.indexOf(z), before = s.lines[idx - 1];
      return wrap(L.length, `<p class="kick">Story · Speaking</p><p style="margin:0;color:var(--mute)">You are ${z.who === 'You' ? 'you' : esc(z.who)}. Read your line aloud.</p>${before ? `<div class="bub them jp">${ruby(before.s)}<small>${esc(before.e)}</small></div>` : ''}<div class="bub me jp">${ruby(z.s)}<small>${esc(roma(z.s))} · ${esc(z.e)}</small></div>${this.micBlock(z)}`, cont(s.li >= L.length - 1 ? 'Finish' : 'Next line', s.rec) + (s.heard ? '' : `<button class="btn ghost" data-a="next">Skip this line</button>`), s.li || 0);
    }
    if (p === 'trace') {
      const k = s.k, info = letterInfo(k);
      return wrap(1, `<p class="kick">${LANG() === 'ko' ? 'Hangul' : /[㐀-鿿]/.test(k) ? 'Kanji' : /[ァ-ヶ]/.test(k) ? 'Katakana' : 'Hiragana'} · trace it</p><div class="nw">${play(info.r && /[㐀-鿿]/.test(k) ? info.r : k)}<div class="tx"><div class="big jp">${esc(k)}</div><div class="rom">${esc(info.r || letterRoma(k))}${info.m ? ' · ' + esc(info.m) : ''}</div></div></div><div class="pad"><span class="jp">${esc(k)}</span><canvas aria-label="Trace here"></canvas></div><button data-a="redraw" class="linkb" style="align-self:center">Clear</button>`, cont('Done', !s.drew));
    }
    if (p === 'match') { const m = s.m; return wrap(s.items.length, `<p class="kick">Game · Match</p><p class="q">Clear the board</p>${matchBoard(s.items, s.R, m)}`, cont(`${m.gone.length} of ${s.items.length}`, true), m.gone.length); }
    if (p === 'karuta') { const N = s.rounds; return wrap(N, `<p class="kick">Game · Karuta · ${s.step + 1} of ${N}</p><p class="q">Grab the card you hear</p>${play(s.cur.s, true)}<div class="kar jp">${s.opts.map((o, i) => `<button data-a="pick:${i}" class="${s.pick == null ? '' : i === s.ri ? 'r' : i === s.pick ? 'w' : ''}">${ruby(o.s)}</button>`).join('')}</div>`, (s.pick != null ? verdict(s.pick === s.ri, s.cur.s + ' · ' + s.cur.e) : '') + cont(s.step >= N - 1 ? 'Finish' : 'Next card', s.pick == null)); }
    if (p === 'sushi') { const N = s.rounds; return wrap(N, `<p class="kick">Game · Sushi rush · ${'♥'.repeat(Math.max(0, s.lives))}${'♡'.repeat(Math.max(0, 3 - s.lives))}</p><p class="q">Grab the plate that means "${esc(s.cur.e)}"</p><div class="belt" key="${s.key}"><div class="plates">${s.plates.concat(s.plates).map((o, j) => { const i = j % s.plates.length; return `<button class="plate jp ${s.gone.includes(i) ? 'gone' : ''}" data-a="sushi:${i}">${ruby(o.s)}</button>`; }).join('')}</div></div>`, `<p class="mute" style="margin:0;text-align:center">Plates leave the belt in a few seconds. A wrong grab costs a heart.</p>`); }
    if (p === 'train') { const z = s.sents[s.step]; if (!z) return wrap(1, `<p class="q">No sentences yet</p><p class="mute">Finish a lesson first.</p>`, `<button class="btn" data-a="quitok">Back</button>`); return buildScreen(z, s.sents.length, `Game · Sentence train · ${s.step + 1} of ${s.sents.length}`, s.step >= s.sents.length - 1).replace('class="slot jp"', 'class="slot jp trainl"'); }
    if (p === 'flash') {
      const c = s.deck[s.step], N = s.deck.length;
      if (!c) return wrap(1, `<p class="q">All caught up</p><p class="mute">No cards are due. New ones arrive with each lesson.</p>`, `<button class="btn" data-a="quitok">Back to Review</button>`);
      const kind = { w: 'Word', x: 'Listen', b: 'Block', k: 'Letter', l: 'Listen' }[c.k] || 'Card';
      const pic = c.k === 'w' ? '' : '';
      const front = c.k === 'x' ? `${play(c.x.s, true)}<span class="mute">What does it mean?</span>` : c.k === 'b' ? `<span class="mute">Say it in ${LANG() === 'ko' ? 'Korean' : 'Japanese'}</span><b style="font-size:20px">${esc(c.x.e)}</b>` : c.k === 'k' ? `<span class="big jp" style="font-size:64px">${esc(c.x.s)}</span><span class="mute">How does it sound?</span>` : `${pic}<span class="big jp">${ruby(c.x.s)}</span>`;
      const back = c.k === 'x' ? `<span class="big jp" style="font-size:22px">${ruby(c.x.s)}</span><span class="rom">${esc(roma(c.x.s))}</span><b style="font-size:18px">${esc(c.x.e)}</b>` : c.k === 'b' ? `<span class="big jp" style="font-size:24px">${ruby(c.x.s)}</span><span class="rom">${esc(roma(c.x.s))}</span>` : `<span class="rom">${esc(c.k === 'k' ? c.x.e : roma(c.x.s))}</span><b style="font-size:18px">${esc(c.k === 'k' ? '' : c.x.e)}</b>`;
      const iv = FSRS.next(c);
      return wrap(N, `<p class="kick">${s.extra ? 'Weak words · practice, no schedule change' : 'Review'} · ${kind} · ${s.step + 1} of ${N}</p><button class="flash ${s.flip ? 'on' : ''}" data-a="flip">${c.k === 'x' && s.flip ? '' : front}${s.flip ? back : c.k === 'x' ? '' : '<span class="mute">Tap to show</span>'}${c.reps ? `<span class="dots">${[0, 1, 2, 3, 4].map((i) => `<i class="${i <= strengthOf(c) - 1 ? 'on' : ''}"></i>`).join('')}</span>` : '<span class="newb">New</span>'}</button>`, s.flip ? `<div class="four">${['Again', 'Hard', 'Good', 'Easy'].map((n, i) => `<button class="g${i}" data-a="card:${i}"><b>${n}</b><small>${s.extra ? '' : ivlLabel(iv[i])}</small></button>`).join('')}</div>` : `<button class="btn" data-a="flip">Show answer</button>`);
    }
    return '';
    function hdStory(U) { return `<div class="ph sm"><div class="row"><button class="back" data-a="quit" aria-label="Back">${I('back')}</button><h2 class="jp">${ruby(U.story.title)}</h2><span class="tgl"><button class="tog" role="switch" aria-checked="${!!s.tr}" data-a="tr" aria-label="Show meanings"><i></i></button>Meanings</span></div><p>Story · ${esc(U.title)} · tap any word to look it up.</p></div>`; }
  }
  micBlock(z) {
    const s = this.s;
    return `<button class="mic ${s.rec ? 'rec' : ''}" data-a="rec" aria-label="${s.rec ? 'Stop' : 'Record'}">${I('mic')}</button>${s.heard ? `<div class="cmp"><div><small>Kotobu</small><i class="wave"></i><button class="play sm" data-a="play" data-t="${esc(plain(z.s))}" aria-label="Play Kotobu">${I('play')}</button></div><div><small>You</small><i class="wave you"></i><button class="play sm" data-a="mine" aria-label="Play yours">${I('play')}</button></div></div><div class="verd r">Recorded. Compare the two and try again if you like.</div>` : `<p style="text-align:center;color:var(--mute);margin:0">${s.nomic ? 'The microphone is not available. You can skip this.' : s.rec ? 'Listening… tap to stop' : 'Tap and speak. Recordings stay on your device.'}</p>`}`;
  }
  sayScreen(wrap, N, z, last, cont) {
    const s = this.s;
    return wrap(N, `<p class="kick">Say it</p><p class="q">Say it out loud</p><div class="box" style="text-align:center"><button class="play" data-a="play" data-t="${esc(plain(z.s))}" aria-label="Play" style="margin:0 auto 8px">${I('play')}</button><div class="jp" style="font-size:26px;font-weight:700">${ruby(z.s)}</div><div class="rom">${esc(roma(z.s))}</div><div class="mute" style="font-size:14px">${esc(z.e)}</div></div>${this.micBlock(z)}`, cont(last ? 'Finish' : 'Continue', s.rec) + (s.heard ? '' : `<button class="btn ghost" data-a="next">Can't speak now</button>`));
  }

  /* ----- finishing a run: progress, cards, XP, streak ----- */
  complete() {
    const p = this.v.page, a = this.v.arg, s = this.s, c = CS(), secs = Math.max(20, Math.round((Date.now() - s.t0) / 1000));
    const acc = s.tries ? Math.round((s.right / s.tries) * 100) : 100;
    let i = { kind: 'practice', head: 'Done', xp: 10 }, kind = 'other';
    clearInterval(this.timer); clearTimeout(this.sushiT); stopVoice();
    if (p === 'lesson') {
      const [u, l] = a, U = CO().units[u], x = U.lessons[l], first = lesState(u, l) === 'now';
      if (first) c.les[u] = l + 1;
      x.words.forEach((w) => addCard('w', plain(w.w), { s: w.w, e: w.e }));
      x.ex.forEach((z, k) => addCard(k === 0 && x.block ? 'b' : 'x', plain(z.s), { s: z.s, e: z.e }));
      lessonLetters(u, l).forEach((z) => addCard('k', z.c, { s: z.c, e: (z.r || letterRoma(z.c)) + (z.m ? ' · ' + z.m : '') }));
      const xp = first ? 20 : 10; gainXp(xp); kind = 'lesson';
      i = { kind: 'lesson', head: 'Lesson complete', sub: x.t, xp, next: first ? (l < 4 ? `Lesson ${l + 2} is open` : 'The encounter is open') : '' };
    } else if (p === 'enc') {
      const u = a, first = !c.enc[u]; c.enc[u] = true; gainXp(40); kind = 'enc';
      const nu = CO().units[u + 1], stageEnd = !nu || nu.stage !== CO().units[u].stage;
      i = { kind: 'enc', head: 'Encounter stamped', sub: 'A new stamp for your map', xp: 40, next: first ? (stageEnd ? 'The stage review is open' : `${nu.title} is open on your map`) : '' };
    } else if (p === 'read') { const first = !c.story[a]; c.story[a] = true; const xp = first ? 15 : 5; gainXp(xp); kind = 'story'; i = { kind: 'practice', head: 'Story finished', sub: CO().units[a].story.title.replace(KANJI, '$1'), xp }; }
    else if (p === 'speak') { gainXp(10); kind = 'story'; i = { kind: 'practice', head: 'Story spoken', xp: 10 }; }
    else if (p === 'flash') {
      const n = s.n || 0; let xp = 0;
      if (!s.extra) { if (ST.revXp.d !== today()) ST.revXp = { d: today(), n: 0 }; xp = Math.min(n, 30 - ST.revXp.n); ST.revXp.n += xp; gainXp(xp); kind = 'review'; }
      const left = dueCards().length; i = { kind: 'practice', head: s.extra ? 'Practice done' : 'Reviews done', sub: `${n} card${n === 1 ? '' : 's'}`, xp, next: left ? `${left} cards still due` : 'All caught up for today' };
    } else if (p === 'quiz') {
      const mode = s.mode, pass = { test: 80, review: 70, exam: 60 }[mode];
      if (pass) {
        const ok = acc >= pass; i = { kind: mode === 'test' ? 'practice' : 'review', head: ok ? 'Passed!' : 'Not yet', score: true, xp: ok ? { test: 20, review: 50, exam: 100 }[mode] : 5, fail: !ok, sub: `${s.title} · needs ${pass}%` };
        if (ok && mode === 'test') { for (let u = 0; u <= a.u; u++) { if (!unitDone(u)) { c.les[u] = 5; c.enc[u] = true; CO().units[u].lessons.forEach((x) => x.words.forEach((w) => addCard('w', plain(w.w), { s: w.w, e: w.e }))); } } CO().stages.forEach((st, k) => { if (st.units[7].i < a.u) c.rev[k] = true; }); i.kind = 'enc'; i.next = 'You skipped ahead. Welcome!'; }
        if (ok && mode === 'review') { c.rev[a.s - 1] = true; i.next = a.s < 5 ? `Stage ${a.s + 1} is open` : 'The Level 1 exam is open'; }
        if (ok && mode === 'exam') { c.exam = true; i.head = 'Level 1 complete!'; i.extra = 'You passed the N5 / TOPIK 1 style exam. Level 2 arrives in the next update.'; }
        gainXp(i.xp); kind = 'review';
      } else {
        const daily = mode === 'daily' && ST.daily !== today(); if (mode === 'daily') ST.daily = today();
        const xp = daily ? 20 : 10; gainXp(xp); i = { kind: 'practice', head: s.title + ' done', xp };
      }
    } else if (['match', 'karuta', 'sushi', 'train'].includes(p)) { gainXp(10); i = { kind: 'practice', head: { match: 'Board cleared', karuta: 'Karuta done', sushi: 'Sushi rush over', train: 'All aboard!' }[p], xp: 10, score: true }; }
    else if (p === 'trace') { gainXp(2); i = { kind: 'practice', head: 'Letter practised', xp: 2 }; }
    c.mins += Math.max(1, Math.round(secs / 60)); dayRec().m += Math.max(1, Math.round(secs / 60));
    if (['lesson', 'enc', 'story', 'review'].includes(kind)) i.streak = studied(kind);
    save(); sfx('complete');
    Object.assign(i, { acc, secs, from: p });
    this.go('finish', i, true);
  }

  /* ----- tabs ----- */
  review() {
    const row = (ic, name, n, act, arg) => `<button class="li" data-a="${act}" ${arg ? `data-arg='${arg}'` : ''}><span class="ci">${I(ic)}</span><b>${name}</b><em>${n}</em></button>`;
    const all = myCards(), due = dueCards().length, w = all.filter((c) => c.k === 'w').length;
    const now = Date.now(), fc = [0, 1, 2, 3, 4, 5, 6].map((d) => all.filter((c) => (d === 0 ? c.due <= now + DAY / 2 : c.due > now + (d - 0.5) * DAY && c.due <= now + (d + 0.5) * DAY)).length), mx = Math.max(...fc, 1);
    const dn = (d) => (d === 0 ? 'Today' : new Date(now + d * DAY).toLocaleDateString('en', { weekday: 'short' }));
    const hero = due ? `<div class="top2"><div><b>Spaced repetition</b><span class="n">${due}</span><small>cards due · about ${Math.max(1, Math.round(Math.min(due, 30) / 6))} min</small></div><span class="deck"><i></i><i class="jp">${SEAL[LANG()]}</i></span></div><div class="fc">${fc.map((v, i) => `<span class="${i ? '' : 'now'}"><i style="height:${Math.max(4, (v / mx) * 100)}%"></i><em>${dn(i)}</em></span>`).join('')}</div><button class="btn" data-a="go:flash">Start review</button>`
      : `<div class="top2"><div><b>All caught up</b><span class="n">${I('check')}</span><small>${all.length ? 'Next cards come back ' + (fc.findIndex((v) => v) > 0 ? dn(fc.findIndex((v) => v)) : 'soon') : 'Finish a lesson and its words show up here'}</small></div></div>${all.some((c) => c.reps) ? `<button class="btn n" data-a="go:flash" data-arg='"weak"' style="margin-top:14px">Practise weak words anyway</button>` : ''}`;
    const k = (kind) => all.filter((c) => c.k === kind).length;
    return `<div class="scroll"><div class="ph" style="padding-bottom:10px"><h2>Review</h2><p>Everything you've learnt comes back here, just before you'd forget it.</p></div>
      <p class="sec">Memory</p><div class="srs2">${hero}</div>
      <div class="${this.pc ? 'pcgrid' : ''}"><div><p class="sec">Practise by type</p><div class="list">${row('abc', LANG() === 'ko' ? 'Letters' : 'Kana and kanji', k('k'), 'go:abc')}${row('cards', 'Words', w, 'go:quiz', '{"mode":"words"}')}${row('chat', 'Blocks', k('b') + k('x'), 'go:quiz', '{"mode":"blocks"}')}${row('head', 'Listening', w + k('x'), 'go:quiz', '{"mode":"listen"}')}</div></div>
      <div><p class="sec">More practice</p><div class="list">${row('quiz', 'Quick quiz', w, 'go:quiz', '{"mode":"quiz"}')}${row('flame', 'Weak words', Math.min(12, all.filter((c) => c.reps).length), 'go:flash', '"weak"')}${row('mark', 'Phrasebook and saved', CS().saved.length, 'go:phrasebook')}${row('bulb', 'Tips for this unit', curUnit() + 1, 'go:tips:' + curUnit())}</div></div></div><div style="height:24px"></div></div>`;
  }
  boost() {
    const ready = gameWords().length >= 4, need = 'data-a="locked" data-m="Finish a few lessons first: games use the words you know"';
    const c2 = (ic, t, sub, act, arg) => `<button class="card2" ${act ? `data-a="${act}"` : need} ${arg ? `data-arg='${arg}'` : ''}><span class="sq">${I(ic)}</span><span class="tx"><b>${t}</b><span>${sub}</span></span><span style="color:var(--acc)">${I('next')}</span></button>`;
    const G = [['karuta', 'Karuta', 'go:karuta'], ['sushi', 'Sushi rush', 'go:sushi'], ['match', 'Match', 'go:match'], ['quiz', 'Quick quiz', 'go:quiz']];
    const games = `<div class="games">${G.map(([k, n, act]) => `<button class="game" ${ready ? `data-a="${act}"` : need} ${k === 'quiz' ? `data-arg='{"mode":"quiz"}'` : ''}><img class="art" alt="" src="data:image/svg+xml;charset=utf-8,${encodeURIComponent((typeof GAMEART === 'undefined' ? {} : GAMEART)[k + '-' + LANG()] || '')}"><b>${n}</b></button>`).join('')}</div>`;
    const dailyDone = ST.daily === today();
    const drills = c2('pen', LANG() === 'ko' ? 'Letter drills' : 'Character drills', LANG() === 'ko' ? 'Read and trace every Hangul letter' : 'Trace all kana, then your kanji', 'go:abc') + c2('cards', 'Vocabulary drills', 'Many ways to practise your words', ready && 'go:quiz', '{"mode":"words"}') + c2('chat', 'Block drills', 'Fill gaps and build with every pattern you know', ready && 'go:quiz', '{"mode":"blocks"}') + c2('book', 'Listening and reading', 'Questions on the stories you have opened', CO().units.some((u) => lesDone(u.i) >= 2) ? 'go:quiz' : null, '{"mode":"reading"}');
    const feat = c2('star', 'Daily challenge', dailyDone ? 'Done today · come back tomorrow for more XP' : '10 mixed questions · bonus XP once a day', ready && 'go:quiz', '{"mode":"daily"}') + c2('train', 'Sentence train', 'Put the cars in order to build real sentences', learntExamples().length >= 2 ? 'go:train' : null) + c2('plane', 'Travel phrasebook', 'Every phrase for your trip, ready to play', 'go:phrasebook');
    return `<div class="scroll"><div class="ph" style="padding-bottom:10px"><h2>Boost</h2><p>Games and drills with the words you already know.</p></div>
      ${this.pc ? `<div class="pcgrid"><div><p class="sec">Featured</p>${feat}<p class="sec">Games</p>${games}</div><div><p class="sec">Skill drills</p>${drills}</div></div>` : `<p class="sec">Featured</p>${feat}<p class="sec">Games</p>${games}<p class="sec">Skill drills</p>${drills}`}<div style="height:24px"></div></div>`;
  }
  me() {
    const c = CS(), lv = levelOf(), stamps = c.enc.filter(Boolean).length;
    const T = [['boost', 'XP', ST.xp.toLocaleString(), 'xp'], ['flame', 'Streak', ST.streak, 'streak'], ['shield', 'Shields', ST.shields, 'shield'], ['mark', 'Stamps', stamps, 'stamps'], ['cards', 'Words', wordsKnown(), 'words'], ['clock', 'Minutes', c.mins, 'time']];
    const strip = `<div class="strip">${T.map(([ic, n, v, k]) => `<button data-a="mp:${k}" aria-pressed="${this.mp === k}"><span class="si">${I(ic)}</span><b>${v}</b><small>${n}</small></button>`).join('')}</div>`;
    const head = `<div class="mehd"><div class="lart" data-land="ban"></div><div class="who"><button class="avb" data-a="sheet:avatar" aria-label="Change picture">${avatarHtml()}<span class="cam">${I('camera')}</span></button><div><b>${esc(ST.name || 'Traveller')}</b><span>${LANG() === 'ko' ? 'Korean' : 'Japanese'} · Level ${lv.L}</span></div><button class="gear" data-a="go:settings" aria-label="Settings">${I('gear')}</button></div></div>`;
    const courses = `<p class="sec">Courses</p><div class="list">${[['ja', 'あ', 'Japanese'], ['ko', '가', 'Korean']].map(([k, g, n]) => `<button class="li" data-a="course:${k}"><span class="ci jp">${g}</span><b>${n}<span style="display:block;font:600 13px Manrope;color:var(--mute)">${wordsKnown(k)} words · ${ST.c[k].enc.filter(Boolean).length} stamps</span></b><em>${LANG() === k ? 'Learning' : 'Switch'}</em></button>`).join('')}</div>
      <p class="sec">More</p><div class="list"><button class="li" data-a="go:settings"><span class="ci">${I('gear')}</span><b>Settings</b>${I('next')}</button><button class="li" data-a="go:phrasebook"><span class="ci">${I('mark')}</span><b>Phrasebook and saved words</b>${I('next')}</button></div><div style="height:24px"></div>`;
    return `<div class="scroll">${head}${strip}<div class="${this.pc ? 'pcgrid' : ''}"><div class="panel">${this.mePanel(this.mp)}</div><div>${courses}</div></div></div>`;
  }
  mePanel(k) {
    const c = CS(), lv = levelOf(), wk = this.week(), wd = ['M', 'T', 'W', 'T', 'F', 'S', 'S'];
    const bars = (v, now) => { const m = Math.max(...v, 1); return `<div class="bars">${v.map((x, i) => `<span class="${i === now ? 'now' : ''}"><i style="height:${Math.max(4, (x / m) * 100)}%"></i><em>${wd[i]}</em></span>`).join('')}</div>`; };
    const rule = (cls, ic, t, n, p) => `<div class="rule"><span class="ri ${cls}">${I(ic)}</span><div><b>${t}${n}</b><p>${p}</p></div></div>`;
    const ti = wk.findIndex((d) => d.today);
    const shields = rule('sh', 'shield', 'Streak shields', `<em>× ${ST.shields}</em>`, 'A shield covers a missed day on its own. Hold up to 2. You earn 1 free for every 7 days in a row, or buy one for 800 XP.') + rule('rs', 'replay', 'Streak restore', '<em class="bl">1,500 XP</em>', 'Missed a day with no shield? Within 2 days, restore your streak for 1,500 XP, or for free by doing 3 lessons in one day (once a month).') + `<div class="shop"><button class="btn n" data-a="buy">Buy a shield · 800 XP</button><p>${spendable().toLocaleString()} XP to spend. Spending XP never lowers your level.</p></div>` + (ST.broken ? `<button class="btn" data-a="sheet:restore" style="margin-bottom:16px">Restore my ${ST.broken.n}-day streak</button>` : '');
    if (k === 'streak' || k === 'shield') {
      const d0 = new Date(), y = d0.getFullYear(), m = d0.getMonth(), first = (new Date(y, m, 1).getDay() + 6) % 7, nd = new Date(y, m + 1, 0).getDate();
      let days = '<span></span>'.repeat(first);
      for (let d = 1; d <= nd; d++) { const key = `${y}-${pad2(m + 1)}-${pad2(d)}`, r = ST.days[key], cl = r && r.sh ? 'sh' : r && (r.n || r.rs || key === ST.last) ? 'on' : key === today() ? 'today' : ''; days += `<span class="${cl}">${cl === 'sh' ? `<i>${I('shield')}</i>` : cl ? `<i>${d}</i>` : d}</span>`; }
      if (k === 'shield') return `<div class="calhd"><b>Your shields</b><span>${ST.shields >= 2 ? 'full' : `next free at day ${(Math.floor(ST.streak / 7) + 1) * 7}`}</span></div>` + shields;
      return `<div class="calhd"><b>${d0.toLocaleDateString('en', { month: 'long', year: 'numeric' })}</b><span>${ST.streak} day${ST.streak === 1 ? '' : 's'} in a row · best ${ST.best}</span></div><div class="cal">${wd.map((w) => `<em>${w}</em>`).join('')}${days}</div>` + rule('fl', 'flame', 'Day streak', '', ST.last === today() ? 'Today\'s flame is lit. See you tomorrow.' : 'Finish one lesson to light today\'s flame.') + shields;
    }
    if (k === 'xp') return `<div class="calhd"><b>Level ${lv.L}</b><span>${lv.need - lv.into} XP to level ${lv.L + 1}</span></div><div class="lvl"><i style="width:${(lv.into / lv.need) * 100}%"></i></div>${bars(wk.map((d) => (ST.days[d.k] || {}).xp || 0), ti)}<p style="margin:0;color:var(--mute);font-size:14px">Lesson 20 XP · encounter 40 · story 15 · game 10 · review 1 per card (up to 30 a day) · daily goal +10.</p>`;
    if (k === 'time') { const v = wk.map((d) => (ST.days[d.k] || {}).m || 0), sum = v.reduce((x, y) => x + y, 0); return `<div class="calhd"><b>${sum} minutes this week</b><span>${c.mins} in this course</span></div>${bars(v, ti)}`; }
    if (k === 'words') { const cs = myCards().filter((x) => x.k === 'w'), split = [0, 1, 2, 3, 4].map((i) => cs.filter((x) => strengthOf(x) === i).length); return `<div class="calhd"><b>${cs.length} words</b><span>in your memory</span></div><div class="mem">${STRENGTH.map((n, i) => `<div><span>${n}</span><i style="width:${(split[i] / Math.max(...split, 1)) * 100}%;opacity:${0.35 + i * 0.15}"></i><em>${split[i]}</em></div>`).join('')}</div><p style="margin:12px 0 0;color:var(--mute);font-size:14px">Games use your Familiar and stronger words.</p>`; }
    const badges = [['First lesson', c.les.some((x) => x > 0)], ['First stamp', c.enc.some(Boolean)], ['First story', c.story.some(Boolean)], ['3-day streak', ST.best >= 3], ['7-day streak', ST.best >= 7], ['30-day streak', ST.best >= 30], ['100 words', wordsKnown() >= 100], ['Stage 1', !!c.rev[0]], ['Stage 2', !!c.rev[1]], ['Stage 3', !!c.rev[2]], ['Stage 4', !!c.rev[3]], ['Level 1', !!c.exam]];
    return `<div class="calhd"><b>Stamps and badges</b><span>${c.enc.filter(Boolean).length} of 40 stops stamped</span></div><div class="stamps">${badges.map(([n, got]) => `<span class="${got ? 'got' : ''}"><i class="jp">${got ? SEAL[LANG()] : '?'}</i>${n}</span>`).join('')}</div>`;
  }
}

/* ---------- start ---------- */
// Beta 20: only what the first screen needs loads before it draws (this course's content); the other course
// and the pictures load right after, while the learner is already looking at the app.
const JS = {};
const loadJs = (list) => Promise.all(list.map((src) => JS[src] || (JS[src] = new Promise((ok, no) => { const e = document.createElement('script'); e.src = src; e.async = false; e.onload = ok; e.onerror = () => { delete JS[src]; no(src); }; document.head.appendChild(e); }))));
const STAGE_FILES = 5;
const ensureLang = (l) => loadJs(Array.from({ length: STAGE_FILES }, (_, i) => `content/${l}-${i + 1}.js`));
const ensureArt = () => loadJs(['js/art.js']);
async function boot() {
  load(); rollover();
  document.documentElement.dataset.theme = ST.theme; document.body.classList.toggle('ko', ST.lang === 'ko'); document.body.classList.toggle('noroma', !OPT().romaji);
  const other = ST.lang === 'ko' ? 'ja' : 'ko', first = [ensureLang(ST.lang)];
  if (!ST.onboarded || innerWidth >= 900) first.push(ensureArt(), ensureLang(other));
  await Promise.all(first);
  APP = new App($('#app'));
  if (!ST.onboarded) { APP.v.page = 'ob'; APP.v.arg = 0; }
  APP.draw();
  if (ST.broken && ST.onboarded) setTimeout(() => APP.toast(`Your ${ST.broken.n}-day streak ended. You can restore it.`), 600);
  const rest = () => Promise.all([ensureArt(), ensureLang(other)]).then(() => { if (!APP.v.page && APP.sheet == null && ['me', 'boost'].includes(APP.v.tab)) APP.draw(); }).catch(() => {});
  (window.requestIdleCallback || ((f) => setTimeout(f, 200)))(rest, { timeout: 800 });
}
