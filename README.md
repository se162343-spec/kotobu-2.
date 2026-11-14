# Kotobu 2.0

Kotobu teaches Japanese and Korean from zero, in English, Spanish and Brazilian Portuguese. This is the 2.0 rebuild in Rust: Tauri 2 with a Leptos front end and a pure-Rust core.

- `DECISIONS.md` lists every product decision with its date. Read it before changing anything.
- `crates/kotobu-core` holds the learning engine: spaced repetition, the daily path, streak and XP.
- `crates/kotobu-content` holds the content tool, which checks every lesson, word and story and builds one database the app reads.
- `content/` holds everything Kotobu teaches, as plain files. See `content/README.md`.
- `tools/` holds one-off scripts: the 1.0 content export and the recording of the 1.0 engine used by the golden test.

Run all checks with `cargo test --workspace`.
