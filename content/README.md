# Content

Everything Kotobu teaches, as plain files. The content tool checks all of it and compiles it into the one database the app reads:

```
cargo run --release -p kotobu-content -- check content          # check, with a summary
cargo run --release -p kotobu-content -- warnings content       # every error and warning
cargo run --release -p kotobu-content -- build content build/kotobu-content.db
```

Errors stop the build. Warnings are things a person should look at.

| Folder | What it holds |
| --- | --- |
| `lessons/ja`, `lessons/ko` | One file per level and meaning language (`N5.en.json`, `N5.es.json`, `N5.pt.json`...), in the v8 lesson format (Meet, Hear it, Scene, Your turn). `course.json` has the 1.0 course data (readings, cards), `branches.json` the branching scenes, `index.json` the level names and unit list. |
| `words` | The core word lists, one list per level. |
| `stories` | Stories: words (`L`), stories (`S`) and grammar notes (`G`). |
| `dictionary` | The dictionary: word, reading, meaning, part of speech. |
| `kanji` | Kanji notes (meaning, on and kun readings, level) and stroke order for drawing practice (kanji and kana). | Kana strokes (Beta 15) come from [KanjiVG](https://kanjivg.tagaini.net) by Ulrich Apel, CC BY-SA 3.0.
| `path` | Monthly checkpoints, and the spine: the one home lesson of every core word and story. |
| `i18n` | Spanish and Portuguese for everything outside the lessons, keyed by the English text. |
| `voices/lines.tsv` | Every spoken line: its id, the text shown, and the kana or hangul a voice reads. |
| `checks` | Lists the checks use: reading traps (`readings.tsv`) and lines that are the same in every language. |

All of it was exported from Kotobu 1.0.3 on Nov 14, 2026 (`tools/export-1x/export.mjs`), then fixed where the checks found mistakes.

What the checks look at: lesson counts and ids, exercises that must add up (gaps, tiles, scene lines), safe furigana markup, that Spanish and Portuguese have the same lessons and lines as English with every translation filled in, that every word and story has one home lesson, story words and grammar notes that exist, the dictionary, kanji, voice line ids, and reading traps in every spoken line, furigana and story.
