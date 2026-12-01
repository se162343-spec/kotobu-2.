//! Speak aloud (Beta 14): record yourself, then compare with the Kotobu voice. Everything stays on the
//! device: the recording lives in memory only, and the pitch is worked out here, offline.
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
let rec = null;
const MAX_SEC = 7;
// the pitch of each 10 ms of sound (0 where nobody speaks) and how loud it is, from autocorrelation
function analyse(data, rate) {
  const step = Math.max(1, Math.round(rate / 11025)), sr = rate / step;
  const x = new Float32Array(Math.floor(data.length / step));
  for (let i = 0; i < x.length; i++) x[i] = data[i * step];
  const hop = Math.round(sr * 0.01), win = Math.round(sr * 0.04);
  const minLag = Math.floor(sr / 450), maxLag = Math.ceil(sr / 70);
  const pitch = [], env = [];
  let top = 0;
  for (let at = 0; at + win + maxLag < x.length; at += hop) {
    let e = 0; for (let i = 0; i < win; i++) e += x[at + i] * x[at + i];
    env.push(Math.sqrt(e / win)); top = Math.max(top, env[env.length - 1]);
  }
  let k = 0;
  for (let at = 0; at + win + maxLag < x.length; at += hop, k++) {
    if (env[k] < top * 0.12) { pitch.push(0); continue; }
    let best = 0, lag = 0;
    let e0 = 0; for (let i = 0; i < win; i++) e0 += x[at + i] * x[at + i];
    for (let l = minLag; l <= maxLag; l++) {
      let c = 0, e1 = 0;
      for (let i = 0; i < win; i++) { c += x[at + i] * x[at + i + l]; e1 += x[at + i + l] * x[at + i + l]; }
      const r = c / Math.sqrt(e0 * e1 + 1e-9);
      if (r > best) { best = r; lag = l; }
    }
    pitch.push(best > 0.55 ? sr / lag : 0);
  }
  return { pitch, env: env.map(v => top > 0 ? v / top : 0) };
}
function wav(chunks, rate) {
  const n = chunks.reduce((a, c) => a + c.length, 0);
  const buf = new ArrayBuffer(44 + n * 2), v = new DataView(buf);
  const w = (o, s) => { for (let i = 0; i < s.length; i++) v.setUint8(o + i, s.charCodeAt(i)); };
  w(0, 'RIFF'); v.setUint32(4, 36 + n * 2, true); w(8, 'WAVEfmt '); v.setUint32(16, 16, true); v.setUint16(20, 1, true);
  v.setUint16(22, 1, true); v.setUint32(24, rate, true); v.setUint32(28, rate * 2, true); v.setUint16(32, 2, true); v.setUint16(34, 16, true);
  w(36, 'data'); v.setUint32(40, n * 2, true);
  let o = 44; const all = new Float32Array(n); let p = 0;
  for (const c of chunks) { all.set(c, p); p += c.length; }
  for (let i = 0; i < n; i++, o += 2) v.setInt16(o, Math.max(-1, Math.min(1, all[i])) * 0x7fff, true);
  return { url: URL.createObjectURL(new Blob([buf], { type: 'audio/wav' })), all };
}
export async function mic_start(onauto) {
  try {
    const stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
    const ctx = new (window.AudioContext || window.webkitAudioContext)();
    await ctx.resume();
    const src = ctx.createMediaStreamSource(stream);
    const node = ctx.createScriptProcessor(4096, 1, 1);
    const chunks = [];
    node.onaudioprocess = e => { if (rec) chunks.push(new Float32Array(e.inputBuffer.getChannelData(0))); };
    src.connect(node); node.connect(ctx.destination);
    rec = { stream, ctx, node, src, chunks, timer: setTimeout(() => onauto(), MAX_SEC * 1000) };
    return true;
  } catch (e) { rec = null; return false; }
}
export function mic_stop() {
  if (!rec) return null;
  const r = rec; rec = null;
  clearTimeout(r.timer);
  try { r.src.disconnect(); r.node.disconnect(); } catch (e) {}
  r.stream.getTracks().forEach(t => t.stop());
  const rate = r.ctx.sampleRate; r.ctx.close();
  if (!r.chunks.length) return null;
  const { url, all } = wav(r.chunks, rate);
  const a = analyse(all, rate);
  return { url, pitch: a.pitch, env: a.env };
}
export function mic_cancel() { if (rec) { mic_stop(); } }
export async function clip_shape(path) {
  try {
    const t = window.__TAURI_INTERNALS__;
    const bytes = t ? new Uint8Array(await t.invoke('voice', { path })) : new Uint8Array(await (await fetch(path)).arrayBuffer());
    const ctx = new (window.OfflineAudioContext || window.webkitOfflineAudioContext)(1, 44100, 44100);
    const b = await ctx.decodeAudioData(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
    return analyse(b.getChannelData(0), b.sampleRate);
  } catch (e) { return null; }
}
let cur = null;
export function play_url(url) { if (cur) cur.pause(); cur = new Audio(url); return new Promise(ok => { cur.onended = ok; cur.onerror = ok; cur.play().catch(ok); }); }
"#)]
extern "C" {
    async fn mic_start(onauto: &js_sys::Function) -> JsValue;
    fn mic_stop() -> JsValue;
    pub fn mic_cancel();
    async fn clip_shape(path: String) -> JsValue;
    async fn play_url(url: String) -> JsValue;
}

/// A recording's sound: pitch in Hz each 10 ms (0 = silence) and loudness 0..1.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Shape {
    pub url: String,
    pub pitch: Vec<f64>,
    pub env: Vec<f64>,
}

/// Start recording. `on_auto` runs when the time limit stops it. False when there is no microphone (or no permission).
pub async fn start(on_auto: impl Fn() + 'static) -> bool {
    let f = Closure::<dyn Fn()>::new(on_auto).into_js_value();
    mic_start(f.unchecked_ref()).await.as_bool().unwrap_or(false)
}

fn shape_of(v: JsValue) -> Option<Shape> {
    if v.is_null() || v.is_undefined() {
        return None;
    }
    let j: String = js_sys::JSON::stringify(&v).ok()?.into();
    serde_json::from_str(&j).ok()
}

pub fn stop() -> Option<Shape> {
    shape_of(mic_stop())
}

/// The Kotobu clip's pitch and loudness (none when the line has no clip, e.g. with the online voice).
pub async fn clip(path: String) -> Option<Shape> {
    shape_of(clip_shape(path).await)
}

pub async fn play(url: String) {
    play_url(url).await;
}

/// The part where somebody speaks: from the first to the last loud enough moment.
fn spoken(s: &Shape) -> (usize, usize) {
    let loud = |v: &f64| *v > 0.12;
    let a = s.env.iter().position(loud).unwrap_or(0);
    let b = s.env.iter().rposition(loud).map_or(s.env.len(), |b| b + 1);
    (a, b.max(a + 1).min(s.env.len().max(a + 1)))
}

/// The pitch as semitones around the speaker's own middle, smoothed, so a high and a low voice line up.
pub fn contour(s: &Shape) -> Vec<Option<f64>> {
    let (a, b) = spoken(s);
    let part: Vec<f64> = s.pitch.get(a..b.min(s.pitch.len())).unwrap_or(&[]).to_vec();
    let mut voiced: Vec<f64> = part.iter().copied().filter(|p| *p > 0.0).collect();
    if voiced.len() < 3 {
        return vec![];
    }
    voiced.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let mid = voiced[voiced.len() / 2];
    let st: Vec<Option<f64>> = part.iter().map(|p| (*p > 0.0).then(|| 12.0 * (p / mid).log2())).collect();
    // octave slips (a frame read at half or double the pitch) are folded back next to the speaker's middle,
    // then a median over seven frames smooths what is left
    let st: Vec<Option<f64>> = st
        .into_iter()
        .map(|v| {
            v.map(|v| {
                if v < -8.0 {
                    v + 12.0
                } else if v > 8.0 {
                    v - 12.0
                } else {
                    v
                }
            })
        })
        .collect();
    (0..st.len())
        .map(|i| {
            let mut w: Vec<f64> = st[i.saturating_sub(3)..(i + 4).min(st.len())].iter().flatten().copied().collect();
            if st[i].is_none() || w.is_empty() {
                return None;
            }
            w.sort_by(|x, y| x.partial_cmp(y).unwrap());
            Some(w[w.len() / 2].clamp(-9.0, 9.0))
        })
        .collect()
}

/// One row of the comparison: the loudness as soft bars and, for Japanese, the pitch line over it.
pub fn svg(s: &Shape, pitch: bool, cls: &str) -> String {
    let (w, h) = (320.0, 72.0);
    let (a, b) = spoken(s);
    let env = s.env.get(a..b).unwrap_or(&[]);
    let n = env.len().max(1) as f64;
    let mut out = format!(r#"<svg class="voice {cls}" viewBox="0 0 {w} {h}" preserveAspectRatio="none" aria-hidden="true">"#);
    let bars = 64usize;
    for k in 0..bars {
        let from = (k as f64 / bars as f64 * n) as usize;
        let to = (((k + 1) as f64 / bars as f64 * n) as usize).max(from + 1).min(env.len());
        let v = env.get(from..to).map_or(0.0, |x| x.iter().copied().fold(0.0, f64::max));
        let bh = (v * (h - 12.0)).max(2.0);
        out += &format!(
            r#"<rect class="amp" x="{:.1}" y="{:.1}" width="{:.1}" height="{bh:.1}" rx="1.5"/>"#,
            k as f64 * w / bars as f64 + 1.0,
            (h - bh) / 2.0,
            w / bars as f64 - 2.0
        );
    }
    if pitch {
        let c = contour(s);
        let m = c.len().max(2) as f64 - 1.0;
        let mut d = String::new();
        let mut pen = false;
        for (i, p) in c.iter().enumerate() {
            match p {
                Some(v) => {
                    let (x, y) = (i as f64 / m * w, h / 2.0 - v / 9.0 * (h / 2.0 - 6.0));
                    d += &format!("{}{x:.1} {y:.1} ", if pen { "L" } else { "M" });
                    pen = true;
                }
                None => pen = false,
            }
        }
        if !d.is_empty() {
            out += &format!(r#"<path class="pitch" d="{d}"/>"#);
        }
    }
    out + "</svg>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rising_voice_draws_a_rising_line() {
        let pitch: Vec<f64> = (0..40).map(|i| 180.0 + i as f64 * 3.0).collect();
        let s = Shape { url: String::new(), env: vec![0.8; 40], pitch };
        let c = contour(&s);
        assert!(c.first().unwrap().unwrap() < c.last().unwrap().unwrap());
        assert!(svg(&s, true, "mine").contains("class=\"pitch\""));
        assert!(!svg(&s, false, "mine").contains("class=\"pitch\""));
    }
}
