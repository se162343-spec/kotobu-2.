# Voice clips: what to do next (Nov 15 2026, approved by David)

1. In C:\kotobu-voices\repo: `git pull` on week-2-app. content/voices/lines.tsv now has 35,910 lines
   (4,218 new Korean story lines). Run the generator again; it only makes clips that don't exist yet.
2. Pack: `python tools/voices/pack.py C:\kotobu-voices\clips <fresh folder>` writes <f|m>-<ja|ko>/<2 hex>.kv.
3. Push that folder's contents as ONE commit on a new orphan branch `voices` of se162343-spec/kotobu-2.
   (packs at the branch root, e.g. f-ja/0a.kv). The app build copies them from there.
Never touch the 1.0 files or kotobu-release-2.jks.
