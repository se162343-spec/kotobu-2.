//! The shell: a window on the app's screens (built by trunk into app/dist), plus the three things a page
//! can't do by itself: read the voice clips packed with the app, save a backup file, and set the daily reminder.
use std::io::Write;

use tauri::{path::BaseDirectory, AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};

/// Where a clip lives: "voices/f/ja/0a1b2c3d4e5f.ogg" is in the bucket file "voices/f-ja/0a.kv".
fn bucket_of(path: &str) -> Option<(String, [u8; 6])> {
    let mut p = path.strip_suffix(".ogg")?.split('/');
    let (dir, voice, lang, id) = (p.next()?, p.next()?, p.next()?, p.next()?);
    let ok = dir == "voices" && matches!(voice, "f" | "m") && matches!(lang, "ja" | "ko") && id.len() == 12 && p.next().is_none();
    let mut raw = [0u8; 6];
    for (i, b) in raw.iter_mut().enumerate() {
        *b = u8::from_str_radix(id.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    ok.then(|| (format!("voices/{voice}-{lang}/{}.kv", &id[..2]), raw))
}

/// One clip out of a bucket. The layout (made by tools/voices/pack.py): "KV1", a count (u32, little-endian),
/// then per clip its 6-byte id and its length (u32), then the clips themselves, in the same order.
fn clip_in<'a>(bucket: &'a [u8], id: &[u8; 6]) -> Option<&'a [u8]> {
    let n = u32::from_le_bytes(bucket.strip_prefix(b"KV1")?.get(..4)?.try_into().ok()?) as usize;
    let mut at = 7 + n * 10;
    for row in bucket.get(7..at)?.chunks_exact(10) {
        let len = u32::from_le_bytes(row[6..].try_into().ok()?) as usize;
        if &row[..6] == id {
            return bucket.get(at..at + len);
        }
        at += len;
    }
    None
}

/// A voice clip's sound. An error just means "no clip for this line"; the app then uses the online voice.
#[tauri::command]
async fn voice(app: AppHandle, path: String) -> Result<tauri::ipc::Response, String> {
    let (file, id) = bucket_of(&path).ok_or("not a clip")?;
    let file = app.path().resolve(file, BaseDirectory::Resource).map_err(|e| e.to_string())?;
    // through the fs plugin, because on Android the clips sit inside the APK
    let bucket = app.fs().read(file).map_err(|e| e.to_string())?;
    clip_in(&bucket, &id).map(|c| tauri::ipc::Response::new(c.to_vec())).ok_or_else(|| "no clip".into())
}

/// Ask where to save the backup, then write it. Returns the file's name, or an error if the learner backed out.
#[tauri::command]
async fn save_backup(app: AppHandle, name: String, text: String) -> Result<String, String> {
    let to = app.dialog().file().set_file_name(&name).add_filter("Kotobu", &["json"]).blocking_save_file().ok_or("cancelled")?;
    let mut f = app.fs().open(to, OpenOptions::new().write(true).create(true).truncate(true).clone()).map_err(|e| e.to_string())?;
    f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(name)
}

/// The daily reminder at "HH:MM"; an empty time turns it off.
#[tauri::command]
async fn set_reminder(app: AppHandle, time: String, title: String, body: String) -> Result<(), String> {
    // shortcut: Android only. Windows has no scheduled notifications in Tauri yet, so the app hides the setting there.
    #[cfg(mobile)]
    {
        use tauri_plugin_notification::{NotificationExt, PermissionState, Schedule, ScheduleInterval};
        let n = app.notification();
        n.cancel_all().map_err(|e| e.to_string())?;
        let Some((h, m)) = time.split_once(':').and_then(|(h, m)| Some((h.parse().ok()?, m.parse().ok()?))) else {
            return Ok(());
        };
        if n.request_permission().map_err(|e| e.to_string())? != PermissionState::Granted {
            return Err("not allowed".into());
        }
        let daily = ScheduleInterval { hour: Some(h), minute: Some(m), second: Some(0), ..Default::default() };
        n.builder()
            .id(1)
            .title(title)
            .body(body)
            .schedule(Schedule::Interval { interval: daily, allow_while_idle: true })
            .show()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(mobile))]
    let _ = (app, time, title, body);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        // Beta 14: the speak-aloud part of lessons records the learner's voice (it never leaves the device)
        .on_permission_request(|_, kind| match kind {
            tauri::webview::PermissionKind::Microphone => tauri::webview::PermissionResponse::Allow,
            _ => tauri::webview::PermissionResponse::Default,
        })
        .invoke_handler(tauri::generate_handler![voice, save_backup, set_reminder])
        .run(tauri::generate_context!())
        .expect("Kotobu could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clip_is_found_in_its_bucket() {
        let (file, id) = bucket_of("voices/f/ja/0a1b2c3d4e5f.ogg").unwrap();
        assert_eq!(file, "voices/f-ja/0a.kv");
        assert!(bucket_of("voices/f/ja/../../secret.ogg").is_none());
        // two clips: "one" and "three"
        let mut b = b"KV1".to_vec();
        b.extend(2u32.to_le_bytes());
        b.extend([9, 9, 9, 9, 9, 9]);
        b.extend(3u32.to_le_bytes());
        b.extend(id);
        b.extend(5u32.to_le_bytes());
        b.extend(b"onethree");
        assert_eq!(clip_in(&b, &id), Some(&b"three"[..]));
        assert_eq!(clip_in(&b, &[0; 6]), None);
        assert_eq!(clip_in(b"junk", &id), None);
    }

    #[test]
    fn reads_what_pack_py_writes() {
        // tests/sample.kv was made by tools/voices/pack.py from two clips, "one" and "second clip"
        let b = include_bytes!("../tests/sample.kv");
        let (_, id) = bucket_of("voices/f/ja/0a00000000ff.ogg").unwrap();
        assert_eq!(clip_in(b, &id), Some(&b"second clip"[..]));
        let (_, id) = bucket_of("voices/f/ja/0a0000000001.ogg").unwrap();
        assert_eq!(clip_in(b, &id), Some(&b"one"[..]));
    }
}
