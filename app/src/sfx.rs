//! Sound effects, Kobu's recorded koto, bell, wood and paper from 1.0.3, kept as they were tuned there:
//! each one retuned onto A major pentatonic so sounds that follow each other never clash, a run of
//! right answers climbs the scale, a soft low-pass and compressor, and effects sit under the voice.
//! One listener watches the screen, so no screen needs to know about sound: a "right" or "wrong"
//! verdict appearing, a flashcard turning, a stamp or a grade button plays its cue. Moving around the app
//! and choosing things is silent (David, beta 7): sounds belong to learning, not to navigation.
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
const VOL = { correct: 0.3, wrong: 0.22, flip: 0.32, good: 0.28, easy: 0.26, again: 0.22, complete: 0.42, streak: 0.3 };
const TUNE = { correct: -10, easy: -34, good: -29, complete: -11, wrong: -314, again: -301, flip: -28, streak: 0 };
const PENTA = [0, 2, 4, 7, 9, 12, 14, 16];
let ac = null, out = null, master = 0.4, on = true, run = 0, started = false;
const bufs = {}, lastAt = {}, ringing = {};
function ctx() {
  if (!ac) {
    ac = new (window.AudioContext || window.webkitAudioContext)({ latencyHint: 'interactive' });
    const lp = ac.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 6200; lp.Q.value = 0.5;
    const comp = ac.createDynamicsCompressor();
    comp.threshold.value = -20; comp.knee.value = 18; comp.ratio.value = 3; comp.attack.value = 0.004; comp.release.value = 0.2;
    out = ac.createGain(); out.gain.value = 0.62 * master;
    lp.connect(comp).connect(out).connect(ac.destination); out.input = lp;
  }
  if (ac.state === 'suspended') ac.resume();
  return ac;
}
async function buf(name) {
  if (!bufs[name]) bufs[name] = fetch('assets/sfx/' + name + '.ogg').then(r => r.arrayBuffer()).then(b => ac.decodeAudioData(b)).catch(() => null);
  return bufs[name];
}
async function play(name, semis) {
  if (!on) return;
  try {
    ctx();
    const b = await buf(name); if (!b) return;
    const now = ac.currentTime;
    if (lastAt[name] && now - lastAt[name] < 0.06) return;
    lastAt[name] = now;
    const prev = ringing[name];
    if (prev) { try { prev.g.gain.setTargetAtTime(0, now, 0.03); prev.s.stop(now + 0.2); } catch (e) {} }
    const s = ac.createBufferSource(), g = ac.createGain();
    s.buffer = b; s.detune.value = (TUNE[name] || 0) + (semis || 0) * 100;
    const vol = VOL[name] * (window.__kotobuSpeaking ? 0.55 : 1);
    g.gain.setValueAtTime(0, now); g.gain.linearRampToValueAtTime(vol, now + 0.006);
    const len = Math.min(b.duration, name === 'complete' ? 2.4 : 1.2);
    g.gain.setTargetAtTime(0, now + len * 0.55, len * 0.18);
    s.connect(g).connect(out.input); s.start(now); s.stop(now + len + 0.6);
    ringing[name] = { s, g }; s.onended = () => { if (ringing[name] && ringing[name].s === s) delete ringing[name]; };
  } catch (e) {}
}
export function set_on(v) { on = v; }
export function set_volume(v) { master = v; if (out) out.gain.value = 0.62 * master; }
export function start() {
  if (started) return; started = true;
  window.__kotobuCue = (n, s) => play(n, s); // the games (games.js) call their cues directly
  // browsers only let sound start after a touch; the first one wakes the audio
  document.addEventListener('pointerdown', () => { try { ctx(); Object.keys(VOL).forEach(buf); } catch (e) {} }, { once: true, capture: true });
  document.addEventListener('click', e => {
    const el = e.target.closest && e.target.closest('.grade');
    if (!el || el.disabled) return;
    play(el.classList.contains('again') ? 'again' : el.classList.contains('easy') ? 'easy' : 'good');
  }, true);
  new MutationObserver(list => {
    for (const m of list) {
      if (m.type === 'attributes') {
        const t = m.target;
        if (t.classList.contains('card3') && t.classList.contains('flipped') && !(m.oldValue || '').includes('flipped')) play('flip');
        continue;
      }
      for (const n of m.addedNodes) {
        if (n.nodeType !== 1) continue;
        const v = n.matches('.verdict') ? n : n.querySelector('.verdict');
        if (v) {
          if (v.classList.contains('right')) { play('correct', PENTA[Math.min(run, PENTA.length - 1)]); run++; }
          else { play('wrong'); run = 0; }
        } else if (n.matches('.stamp') || n.querySelector('.stamp')) { play('complete'); run = 0; }
      }
    }
  }).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['class'], attributeOldValue: true });
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = set_on)]
    pub fn set_on(on: bool);
    #[wasm_bindgen(js_name = set_volume)]
    pub fn set_volume(v: f64);
    pub fn start();
}
