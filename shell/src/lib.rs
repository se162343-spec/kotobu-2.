//! The shell: a window on the app's screens (plain HTML, CSS and JS in web/), plus what a page
//! can't do by itself: save a backup file, set the daily reminder and speak with the device's own voice.
use std::io::Write;

use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};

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
        .plugin(tauri_plugin_tts::init())
        // Beta 14: the speak-aloud part of lessons records the learner's voice (it never leaves the device)
        .on_permission_request(|_, kind| match kind {
            tauri::webview::PermissionKind::Microphone => tauri::webview::PermissionResponse::Allow,
            _ => tauri::webview::PermissionResponse::Default,
        })
        .invoke_handler(tauri::generate_handler![save_backup, set_reminder])
        .run(tauri::generate_context!())
        .expect("Kotobu could not start");
}
