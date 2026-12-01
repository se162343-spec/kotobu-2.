//! Voices: the Kotobu clips (inside the app, offline) and Google's online voice.
//! Each is the other's quiet backup; a line that neither can say is simply silent.
use wasm_bindgen::prelude::*;

use crate::data::Saved;

// In the app the clips come from the shell (they are too many to sit with the pages); in a browser preview they are plain files.
#[wasm_bindgen(inline_js = r#"
let cur = null, token = 0;
async function clipUrl(path) {
  const t = window.__TAURI_INTERNALS__;
  if (!t) return path;
  const buf = await t.invoke('voice', { path });
  return URL.createObjectURL(new Blob([buf], { type: 'audio/ogg' }));
}
function playUrl(url, rate) {
  return new Promise((ok, no) => {
    const a = new Audio(url); cur = a; a.playbackRate = rate; a.preservesPitch = true;
    window.__kotobuSpeaking = true; a.onended = () => { window.__kotobuSpeaking = false; ok(); }; a.onerror = () => { window.__kotobuSpeaking = false; no(); }; a.play().catch(no);
  });
}
export async function speak_js(path, google, googleFirst, rate) {
  const my = ++token;
  if (cur) cur.pause();
  const clip = async () => playUrl(await clipUrl(path), rate);
  // Google's voice answers one client name and refuses another; try both, without a referrer
  const net = async () => { try { return await playUrl(google, rate); } catch (e) { return playUrl(google.replace('client=tw-ob', 'client=gtx'), rate); } };
  for (const f of googleFirst ? [net, clip] : [clip, net]) {
    if (my !== token) return false;
    try { await f(); return true; } catch (e) {}
  }
  return false;
}
export function hush() { token++; window.__kotobuSpeaking = false; if (cur) cur.pause(); }
"#)]
extern "C" {
    async fn speak_js(path: String, google: String, google_first: bool, rate: f64) -> JsValue;
    pub fn hush();
}

/// The clip's id, the same rule as content/voices/lines.tsv.
pub fn clip_id(lang: &str, text: &str) -> String {
    sha1_smol::Sha1::from(format!("{lang}|{text}")).digest().to_string()[..12].to_string()
}

/// Where a line's Kotobu clip lives (the shell reads it out of its bucket file).
pub fn clip_path(s: &Saved, lang: &str, text: &str) -> String {
    format!("voices/{}/{lang}/{}.ogg", s.voice, clip_id(lang, text.trim()))
}

/// Say a line and wait until it ends. `lang` is the line's own language.
pub async fn say(s: &Saved, lang: &str, text: &str, rate: f64) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    let path = clip_path(s, lang, text);
    let q: String = js_sys::encode_uri_component(text).into();
    let google = format!(
        "https://translate.google.com/translate_tts?ie=UTF-8&q={q}&tl={lang}&client=tw-ob&idx=0&total=1&textlen={}",
        text.chars().count()
    );
    speak_js(path, google, s.engine == "google", rate).await;
}

/// Say a line without waiting.
pub fn speak(s: &Saved, text: &str) {
    let (s, text) = (s.clone(), text.to_string());
    leptos::task::spawn_local(async move { say(&s, &s.lang.clone(), &text, 1.0).await });
}

#[cfg(test)]
mod tests {
    #[test]
    fn clip_ids_match_the_voice_list() {
        // first rows of content/voices/lines.tsv
        assert_eq!(super::clip_id("ja", "おはようございます"), "ede672cb1093");
        assert_eq!(super::clip_id("ja", "先生、おはようございます。"), "104522631a5c");
    }
}
