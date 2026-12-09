# Kotobu 2.0

Kotobu teaches Japanese and Korean for travellers, from zero to JLPT N5 / TOPIK 1 (Level 1, Beta 19) and N4 / TOPIK 2 (Level 2, next).

- `DECISIONS.md` lists every product decision with its date. Read it before changing anything.
- `web/` is the whole app: plain HTML, CSS and JavaScript, no build step.
  - `js/core.js`: icons, language helpers (romaji, furigana `駅{えき}`, Korean romanisation), the content reader, FSRS memory, saved state, streak and XP, sound (Google voice online), the microphone.
  - `js/app.js`: every screen (Learn path, unit pages, lessons, encounters, stories, Review, Boost games, Me, Settings, onboarding).
  - `js/scene.js`: the Tokyo and Seoul landscapes. `js/art.js`: the app icon, profile pictures, game art.
  - `content/ja-1.js` … `ko-5.js`: the course, one file per stage. The text format is described at the top of `course()` in `core.js`.
- `shell/` is the Tauri 2 app for Windows, Android and Linux (its own Rust workspace). It only adds saving a backup file and the Android reminder.
- `tools/check.mjs` checks the course (5 lessons per unit, encounters, stories, readings, dictionary cover) and the engine. Run `node tools/check.mjs`.
- `tools/icon/` makes the app icons from `full-v2.svg`.

To see the app in a browser: `cd web && python3 -m http.server` and open http://localhost:8000.
