//! The shell only opens a window on the app's screens (built by trunk into app/dist).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default().run(tauri::generate_context!()).expect("Kotobu could not start");
}
