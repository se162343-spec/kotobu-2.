# Kotobu 2.0

Kotobu teaches Japanese and Korean from zero, in English, Spanish and Brazilian Portuguese. This is the 2.0 rebuild in Rust: Tauri 2 with a Leptos front end and a pure-Rust core.

- `DECISIONS.md` lists every product decision with its date. Read it before changing anything.
- `crates/kotobu-core` holds the learning engine: spaced repetition, the daily path, streak and XP.
- `crates/kotobu-content` holds the content tool, which checks every lesson, word and story and builds one database the app reads.
- `app/` holds the screens (Leptos, Window Seat v2). They read the course as static files that `kotobu-content web` writes into `app/assets/content` before each build.
- `shell/` holds the Tauri 2 app shell for Windows and Android (its own workspace). GitHub builds the Windows installer and Android APK on every push (Actions → Apps → Artifacts).
- `content/` holds everything Kotobu teaches, as plain files. See `content/README.md`.
- `tools/` holds one-off scripts: the 1.0 content export, the map art copied from 1.0, and the recording of the 1.0 engine used by the golden test.

Run all checks with `cargo test --workspace`.

To see the app in a browser: `cargo install trunk`, `rustup target add wasm32-unknown-unknown`, then `cd app && trunk serve` and open http://localhost:8080.
