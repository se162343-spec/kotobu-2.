# Decisions

Every choice David made for Kotobu, with its date. Newer decisions replace older ones where they conflict, and where that happened it says so. Ask David before changing any of these.

Part 1 is everything up to Kotobu 1.0.3 (Nov 1 to Nov 11, 2026), copied from the 2.0 starter kit. Part 2 is Kotobu 2.0, newest last.

## Part 1 · Kotobu 1.0 (Nov 1 to Nov 11, 2026)

### The product

- Kotobu teaches Japanese and Korean from zero. Meaning and interface languages: English, Spanish and Brazilian Portuguese (PT-BR added Nov 6; must stay equal to EN and ES in every part of the app).
- It is the merge of two earlier apps of David's: Tobu (the foundation: features, flashcards, PC layout) and Kobu (the look: night-metro style, ticket cards, lesson format). The rule for style: about 80% Kobu + the best 20% of Tobu, blended into Kotobu's own refined look.
- A completely new app: its own id (`com.kotobu.app`), own key, own storage.
- Platforms: Android (mid-range to top phones) and Windows PC. iPhone later.
- Offline, no accounts, no ads. Kobu's paid "Kobu Full" unlock was dropped.

### The daily path (Nov 6, final)

- Zero setup. Today = three stops: Warm-up (due cards, cap about 20, mistake-aware) → Lesson → Use it (a story at 95%+ known words using today's words, otherwise a game round from the last three lessons).
- Streak = Warm-up + Lesson. A story or game gives a once-a-day +30 XP bonus but does not keep the streak (decided Nov 4).
- Each core word, kanji and story has ONE home lesson. New cards come only from finished lessons; whole level decks are no longer installed.
- Also in: unit review every 6 lessons, adaptive catch-up lesson, monthly checkpoints, can-do progress, wrong-answer reasons, branching scenes, a "Say it" step.
- Start screen: pick the language + "can you read kana / hangul?" check. Reminder asked after day 1.

### Lessons, practice and content

- Lesson format: Kobu's v8 (Meet, Hear it, Scene, Your turn).
- Drawing practice inside lessons for hiragana, katakana, hangul and N5–N3 kanji. Easy and memorable, never strict: a "meet it" card (big character, sound, tip, play), then trace a thick grey glyph stroke by stroke with a coloured guide line and start/end arrows, plus Skip.
- Keep all of Tobu's features: Play with its games, XP, levels, seals, streak rewards. Keep Tobu's flashcard design.
- Content size: about 4,000 words each for Japanese (Kana, N5, N4, N3) and Korean (Hangul, Korean 1, 2 and 3), same lesson and story depth. Korean 3 was moved into 1.0 on Nov 6.
- Portuguese and Spanish were corrected by hand in 1.0.2. No machine translation.

### Screens and menus

- Five tabs: Today, Learn, Review, Read, Play. Keep five.
- Airier, more premium (references: Babbel and LingoDeer). Fewer things per screen.
- Seal journal + streak shop merged into one Rewards page. A proper Streak screen with "take a break". Statistics replaced by a simple "Your progress".
- Profile button on every tab, hidden during lessons and reviews. Settings live inside Profile.
- Settings is one short list: reminder, voice, app language, theme + colours, sky, text size, backup, privacy, help, start over, red "Reset progress" at the bottom. Removed on purpose: new words per day, max reviews, kanji per day, scheduler, memory goal, shuffle / second round, starter decks, card text size.
- Library holds level decks, kanji map and quiz, bulk import and deck health.
- Japanese / Korean switch: easy, Kobu style, at the top of every tab (top of the sidebar on PC). Must be instant. (David found the old あ|가 button glitchy.)
- Plain line icons in settings and lists, not Japanese/Korean characters.
- PC: sidebar with the JP/KR switch at the top, the tabs, then streak / Profile / Settings at the bottom.

### Look

- Chosen look (Nov 2): "Night Line": deep ink + gold, ticket and train-line layouts, combined with the existing landscapes and lesson map.
- Colours: ink #0D1222, surface #161C30, gold #F5B94A, Japanese red #F0533A, Korean teal #2FBF9B. Dark and light.
- Palettes: a Tobu-style icon picker; Night is the default. Core set Night, Sakura, Matcha, Ember (Ember replaced Harbor, flame icon). Storm and Wisteria were added in 0.9.2 and are still in 1.0.3. No other colour picker anywhere.
- Fonts: Kobu-style sans. Night Line uses Outfit for titles and Inter for body text.
- Landscapes: Tokyo and Seoul skylines with trains (bullet-train noses), Tobu's sun added, moons at night; a bit small on Today; sharp on phone and PC. No clouds (David dislikes Kobu's clouds).
- Keep the zig-zag lesson journey map and the kanji/hangul stamp tiles.
- App icon (final): "Paper pair": two fanned cream paper tickets on ink, teal 고 behind, red こ in front.
- Sounds: Kobu's recorded effects; not Tobu's synth sounds. Game sounds quiet and musical.
- No mascot, nothing cheap, no blue tap highlight.

### Voices (replaced on Nov 14, see Part 2)

- Supertonic 3 for BOTH Japanese and Korean (Nov 8). David listened to VOICEVOX, AivisSpeech (several voices; "too childish") and Supertonic and chose Supertonic.
- Voices picked: F3 (female) and M1 (male).
- The app says the voices are AI-generated, and Kotobu's terms include the OpenRAIL-M banned-use list.
- A missing clip falls back to the device voice. (2.0 drops device voices, see Nov 15 in Part 2.)

### Signing and installs

- One signing key from 0.9 onward: `kotobu-release-2.jks`. Never replace it. (Anyone still on 0.5 had to back up and reinstall.)
- Builds are delivered to David through a download page; files are too big for chat.

### Ideas David said NO to (Nov 6)

Audio-only ride, quick ride for busy days, generating voices on the PC as a user feature, learning log, calm mode, bridge weeks, fading reading helps, gentle first week, test-out of a unit, grammar cards.

### Open for later (ask first)

Native-speaker review of content, real beta testers, accounts and sync, app stores and iPhone, pronunciation scoring, an AI conversation partner, per-level voice downloads.

### How David wants to work

- He isn't a programmer: plain words, simple numbered steps for anything on his PC.
- Show options with a recommendation when taste is involved; wait for his pick.
- "Go With no Mistakes!" (Nov 7). After 1.0.1 he asked for a full rebuild with exhaustive testing and a content audit before anything ships.

## Part 2 · Kotobu 2.0 (from Nov 14, 2026)

- Nov 14 2026: Rebuild from scratch in Rust. Stack: Tauri 2 with a Leptos front end and a pure-Rust core (`kotobu-core`, `kotobu-content`, `kotobu-app`). David accepted the Phase 0 plan.
- Nov 14 2026: Code lives in this private GitHub repo, `kotobu-2`.
- Nov 14 2026: 2.0 closes the Korean content gap (Korean stories 149 vs 602 Japanese, dictionary 430 vs 5,320 entries), written directly in English, Spanish and Brazilian Portuguese. No machine translation.
- Nov 14 2026: Keep all six palettes: Night, Sakura, Matcha, Ember, Storm, Wisteria.
- Nov 14 2026: Design direction: option C "Window Seat" (sky fills the top, rounded shapes, stamp tiles, floating tab bar, the train rides the progress bar).
- Nov 14 2026: David approved "Window Seat · version 2" with the illustrated rail-track lesson map ("You nailed it!"). Preview: https://claude.ai/artifact/9pCchzSxYovPrQkDLasFHi
- Nov 14 2026: Voices: replace Supertonic. Online voices are fine for the beta so no new clips are needed. David chose Azure neural voices (VOICEVOX has no Korean). The exact voices get picked by ear on a listening page. **This replaces the Nov 8 decision "Supertonic 3, voices F3 and M1".**
- Nov 14 2026: First beta plan: about 4 weeks (around Dec 12), installs next to 1.0.3 so nothing is lost. Plan: https://claude.ai/artifact/31psFWLekz1r2cogZDxtjg
- Nov 14 2026: Move fast, but at top quality.
- Nov 15 2026: David approved the rebuilt Learn map ("You nailed it! remember that design"): one illustrated neighbourhood with textured ground, streets with trees and lamps, planted parks, a river with shores and a bridge, a track with rails and sleepers lit gold where travelled, platform rings and a pulse on the next stop, and a top-down train in the line's colour. Screenshots: `/mnt/project-files/beta1-previews/map-v3-*.png`. Keep it.
- Nov 15 2026: Voices: Qwen3-TTS (open source, Apache 2.0), generated on David's PC (RTX 5060 Ti) and shipped as clips, replacing the Azure plan. David picked by ear on the listening page: female Ono Anna (Japanese) and Sohee (Korean), male Ryan (both languages). Every line is made in both a female and a male voice so Settings' voice choice keeps working. Slow lines play at 85% speed.
- Nov 15 2026: Only two voices in 2.0: the Kotobu voices (the Qwen clips) and Google TTS online, each the quiet backup for the other, never an error on screen. No device voices. Supertonic clips, code and credits are gone from 2.0, and the 1.0 translations of the device-voice and Supertonic wording were removed from `content/i18n`.
- Nov 15 2026: The Kotobu voice clips ship inside the app and play offline, first choice for every line. Google TTS is the online backup (and covers text with no clip). This replaces the earlier idea of hosting the clips online.
- Nov 15 2026: Beta 2 is the full beta: every screen (lessons with drawing and branching scenes, reviews and the daily warm-up, 602 + 602 stories, dictionary, six games, profile, streak, rewards, library, settings) in English, Spanish and Portuguese, for Windows and Android. The app's own screen text is translated by hand in `content/i18n/app.tsv`, and the build refuses any screen text without Spanish and Portuguese.
- Nov 15 2026: The voice clips ship as about 1,000 bucket files (`tools/voices/pack.py`, read by `shell/src/lib.rs`) instead of 70,000+ loose files, so Android gets every clip (1.0.3 had to drop the slow clips because of the APK file limit). The packs live on their own `voices` branch, which the Apps build copies in, so the code's history stays small.
- Nov 15 2026: Words met in a lesson come back in the next day's warm-up (not the same day).
- Nov 15 2026: The daily reminder is Android only for now; Windows hides the setting because Tauri has no scheduled notifications on desktop yet.

## 2026-11-16 · Beta 3
- Today's landscapes are drawn in code (app/src/sky.rs) like the Learn map, so they stay sharp at any size, and they move: the train crosses the viaduct, clouds drift, the sun's rays turn, stars, windows and tower beacons twinkle. All motion stops under "reduce motion".
- Every phone tab shows its name under the icon.
- 1.0's living streak flame, a card turn on flashcards, a fade between screens and a confetti burst on every finish screen.
- Package version is 2.0.3 for beta 3 (shown as "2.0 beta 3"). The old test build was 2.0.0, and installers treat "2.0.0-beta.2" as older than that, so beta 2 did not replace it on David's PC. Beta numbers now only go up.

## 2026-11-16 · Beta 4
- Look: Station Sign (navy night, white sign boards with a line-colour bar, amber button with an arrow chip, flat tab bar with a line-colour top border). Fonts: Manrope, Zen Kaku Gothic New (Japanese), Gothic A1 (Korean), bundled offline. Everything is about 8% larger by default.
- Lesson flow (David's pick): Briefing, Meet (all phrases), Prove (pick and build), Return (listening), Teach and prove (writing, fill the gap, say it), Scene, then the finish screen with an overview and the new phrases added to the flashcards.
- More motion: steps and choices rise in, the finish stamp lands, the main button glows. All of it stops for "reduce motion".
- Voices: all 71,820 Kotobu clips are being re-made with a neutral, calm narrator style on David's PC; they go into a later build once David has spot-checked them. Beta 4 still has the first set of clips.
- Package version 2.0.4 for beta 4.

## 2026-11-16 · Beta 4b (package 2.0.5)
- Every lesson step shows a seven-stage strip (Briefing, Meet, Prove, Return, Teach and prove, Scene, Completed) with "n / 7 · name", so the structure David chose is visible.
- Sign boards and the active tab are dark (no white boards). The 1.0.3 icon set (Phosphor fill) is back in the tabs and buttons, with Kotobu's line icons only where 1.0.3 had none.
- Review has a Library row near the top. The sakura branch is redrawn: tapered limb, twigs, five-petal blossoms and buds.
- GitHub builds run only on request and keep files 3 days (the free quota ran out). Installers are built on David's PC.
- Beta 4b lessons really run the seven stages: Prove = a pick question for every phrase, then a build-the-line exercise for every phrase that can be built (lesson tiles, the words of a spaced line, or pieces of a short line); Return = listening, alternating "what does it mean" and "which did you hear"; Teach and prove = writing, then read each phrase back for its meaning, fill the gap and say it where the lesson has them; Scene; Completed with an overview and the flashcards added.
- Installers are named Kotobu-Beta-4b-Windows-setup.exe and Kotobu-Beta-4b-Android.apk.

## 2026-11-16 · Beta 5 (code ready, waiting for the neutral voices)
- Landscapes go back to the 1.0.3 pictures (back, front, train); everything that moves is drawn on top in code: shaded clouds in two speeds, mist, twinkling stars and windows (positions found in the pictures, `app/assets/landscape/lights.tsv`), tower and moon glow, river glints, sakura with sway and petals, birds that flap. The code-drawn skyline from beta 3 to 4b is gone.
- Profile like 1.0.3 (picture banner, ringed avatar, three numbers) with 13 profile pictures; statistics gain a weekly bar chart and all-time totals; the streak shop has its own page, reached from Play and Settings; Settings is a list of rows with a page each.
- Flashcards like 1.0.3: a card that turns (0.6 s with a small lift), picture on the back, two answer buttons by default (four in Settings), Romaji / Furigana / Reverse toggles, keys: Space or Enter flips, 1 and 2/Enter answer, 3 and 4 in four-button mode, P says the word, Esc ends.
- New voices go in as soon as they are approved by ear; the build is 2.0.6 ("2.0 beta 5").

## 2026-11-17 · Beta 6: Sumi (package 2.0.7)
- Look (David's pick, after rejecting Washi and choosing from Aizome / Celadon / Sumi): Sumi, ink on paper with one seal colour. Square corners, hairlines instead of shadows, Shippori Mincho titles, Manrope for everything else. Sumi is a new palette and the default (light side); everyone is moved to it once, then their own choice stands. The six older palettes stay in Settings in the same shapes.
- Seal colours: Japanese vermilion (#C8432E on paper), Korean keeps its own jade, toned for Sumi (#2E8A70 on paper).
- Landscapes: "Soft colour", the 1.0.3 paintings with their colours calmed to about 42% and the reds kept bright. The lesson map takes the Sumi colours. Lessons and the app's icons stay as they were.
- Lessons, made less repetitive (David: "some steps and exercises are redundant"): Briefing, Meet (letters are written right after they are met), Recognise (one choice per phrase, in turn read-for-meaning and pick-for-the-moment), Build (tiles, new kanji, fill the gap, say it), Listen (sound only, the other way round from Recognise), Scene (you put your own replies together when the line comes apart into real words), Completed. Before, each phrase was asked by choice four or five times.
- App icon (David picked "Ink tickets", 2026-11-17): the two tickets, flat and square-cornered, jade 고 behind and vermilion こ in front, on ink #17171A. Source and generator in tools/icon.
- Fixes: no blue tap flash on Android; one progress bar in lessons (seven segments); Streak shop on top of Play; flashcards turn both ways once the answer is shown (tap, Space or Left arrow); the train rides on the deck (Tokyo y = 795, Seoul y = 764); the landscape fades into the page.

## 2026-11-17 · Beta 7 (2.0.8)
- Lesson Scene rebuilt as a role-play chat (their lines, your replies from a pinned reply box, corrections shown in your bubble, branch ending with "try the other answer"). A scene with mistakes no longer repeats at the end.
- Lesson map sized with the page zoom and centred; sideways scroll and pinch zoom turned off.
- New palette: Hinoki (cypress wood). Flashcards: smoother flip, deal-in and slide-out on grade.
- Sounds only for learning (answers, flips, grades, finishing); navigation is silent.
- Loaded screens are cached; faster screen fade; release builds use LTO.
- Seoul front-house layers: solid ground under the first row of houses.
- Removed unused CSS, Inter and Outfit fonts, the tap sound and unused strings.

## 2026-11-17 · Beta 8 (2.0.9)
- Beta 7 could not scroll on Android: `overflow-x: hidden` on both html and body made body its own scroller. Now only html clips sideways (`overflow-x: clip`) and `touch-action: pan-x pan-y` keeps pinch zoom off.
- The Streak shop always shows the streak reviver (10,000 XP); it can be bought only within 2 days of a streak of 2+ days breaking.

## 2026-11-22 · Beta 10 (2.0.11)
- Lessons in four parts, always in this order: Learn (pairs: learn, check, learn, compare; then a culture or writing note), Practise (Recognise → Recall → Produce), Challenge (30-second speed round) and Use it (the role-play scene). No warm-up inside lessons (reviews live in the Review tab). Each part opens with a title card; a header row shows the group and "n of m".
- The lesson opens with its scene: translations hidden behind a "Show translation" switch (no blur), a sound button on every line. Question text uses the normal UI/Japanese font, not Shippori Mincho.
- No kanji seals in lessons: the streak is a lightning icon with a number; the finish is a self-drawing ring and tick. Mastery bars per phrase, fast track past easy steps on a streak, a missed step comes back once, 2–3 steps later.
- Hiragana and Hangul lessons use the same four parts (tap-to-hear letters, tracing, letter dictation, read the signs).
- The ½× slow button on every new phrase. The "pitch line" from the preview was left out: the content has no pitch data.
- Flashcards: Romaji and Furigana switches rebuilt (both ways, on Android and Windows); the front word sizes itself to stay on one line. Decks stay as they are (about 4,000 cards per language already; David, Nov 22: no new words).
- Six real games, as in the approved preview: Karuta Duel, Tile Drop, Sushi Rush (Plate Rush in Korean), Last Train, Memory Pairs, Lightning 60. Hearts, combos, stars and a best score; XP per round up to 15, inside the daily game cap.
- Learn page: an Up next card (goal, time, scene) on every screen size, and a list of the unit's stops with one line on what each is for, ending with the unit's story and the unit checkpoint.
- Android: no blur anywhere; the last box-shadow pulse is now transform-only; long story lists skip drawing what is off screen.
- Three new profile pictures with a Korean feel: hanbok, palace gate, paper lantern.

## 2026-11-29 · Beta 13 (2.0.14): Sumi with COSMIC ease of use
David approved the "Kotobu Sumi Cosmic" preview. Sumi stays the look (map, game pictures, landscapes, seal colours unchanged).
Added: PC header bar with word search (Ctrl K) and the language switch, seal brand mark, floating phone tab bar,
story dictionary beside the text on wide windows, grouped Profile/Settings lists, Alt 1-6 sections, 1-4 lesson answers.
Cleanup: 25 stylesheet rules no screen used were removed (next-bar, brief, old 7-segment lesson bar, ...).

## 2026-12-01 · Beta 15 (2.0.16): lesson fixes and a livelier lesson
David asked for: writing for every kana (the 5th of each row, お こ そ と の..., was cut by a 4-per-line limit),
better kana strokes (now KanjiVG, CC BY-SA 3.0, credited in Help; の is 1 stroke, ね 2), no doubled exercises
("spot the mistake" removed, it judged the same pairs as true/false; kana lessons swap the second "which did you hear?"
for writing a letter from memory), a speed round that does not repeat (shuffled bag, plus known and Discover words),
and a steady right-answer chime (no climbing pitch, also in games). "More dynamic": practice exercises come in a fresh
order inside each group, varied praise, the streak number pops and a cheer shows at 3, 5, 10, 15... in a row.
- Dec 5 2026: Beta 16 (2.0.17) learning spine, approved by David. Lessons = Learn (meet each phrase once) → Practise ladder (recognise → recall → produce; fast answers skip a rung, misses drop one and return 3 screens later) → Rewind (5 older words) → Use it. Dropped Compare, Recap, Match, True/False, second Listen, Speed round, Tricky words. One shared word memory (five dots: New, Learning, Familiar, Strong, Mastered) fed by lessons, cards, games and stories. Light day when more than 40 cards are due (streak safe). Unit review with a stamp at 70%. Skills-this-week card on Today; Use it picks the weakest skill.

## 2026-12-06 · Beta 16c (2.0.19): back to Beta 16, games fit the screen
David chose to go back to Beta 16 (Beta 17's lean system stays in the history at 90de16a, not shipped) and only fix
the game sizing and layout. Package version 2.0.19 so it replaces Beta 17 if it was installed (saves still load).
- Games fill the window on PC (no narrow column), 760px wide on big screens with larger words, cards, plates and buttons.
- Last Train and Lightning 60 sit in the middle of the screen instead of hugging the top.
- The picture on each game's start screen had lost its colours (it drew black); it now uses the game card colours.

## 2026-12-06 · Beta 16d (2.0.20): romaji with spaces, roomier stories on PC
- Romaji puts a space between words everywhere (lessons, cards, stories, dictionary): "Douzo yoroshiku onegai shimasu",
  "Asa desu.", particles は/へ/を read wa/e/o. Words come from a kana word list built from the course
  (tools/romaji/words.py -> crates/kotobu-core/src/lang/ja_words.txt) plus verb and adjective stems with their endings;
  stories use their own word breaks. Katakana words stay whole.
- Stories on PC: the page card fills the screen height, bigger text and picture, the line block centred, wider word panel.

## 2026-12-08 · Beta 18 (2.0.21): Kotobu Simple
David approved the "Kotobu Simple" preview (LingoDeer-style, map as home) and asked to build it as Beta 18.
- Four tabs: Learn (home), Practice, Stories, Me (Alt 1-4). Today, Discover, Rewind, light days and the skills card are gone.
- Learn: the city's vector landscape (Fuji, Tokyo Tower; Namsan with N Seoul Tower, Lotte), the unit card with Tips,
  and the illustrated map drawn at the window's width (app/src/scene.js). A unit is its 6 lessons, then a Conversation
  (the last lesson's role-play) and the Unit test. The test can be taken any time; 7 in 10 right stamps the map,
  counts the unit as done (test out) and opens the next one. Kana/hangul units are their lessons only.
  Learners from earlier betas keep their place: a unit counts as behind them once a later unit was started.
- Short lessons for phrase lessons: Meet the 4 phrases, Choose, Listen, Build, Match, Say it (or Can't speak now),
  one Check button with a feedback bar, a missed question comes back once at the end, ~4 minutes. Kana lessons keep
  their writing practice. The unit test uses the same screens (each phrase once, one said aloud).
- Practice: one Review button, weak words, Library, Dictionary, the monthly checkpoint when due, and the six games.
- Me: streak with this week's days, daily goal (1, 2 or 3 lessons), one free streak pass a week, then the old links.
- Streak: a day counts with any lesson, conversation, unit test, or a review session that clears the due cards.
- Ink (Sumi dark) is the default look; everyone is moved to it once (Saved.look = 2), Paper stays in Settings.

## 2026-12-09 · Beta 19 (2.0.22): a fresh start, "The Trip"
David approved the "Kotobu new direction" preview as the app's final look and asked for a clean rewrite with all-new content.
- The app is now plain web files (web/) inside the same Tauri shell: the screens are the approved preview's own code,
  so the app matches it exactly. Leptos, the Rust core and content crates, the old content (lessons, stories, words,
  i18n), the map art, the voice packs and the voice command are gone. Progress starts fresh (new save key kotobu.v19).
- Course "The Trip": Level 1 = JLPT N5 / TOPIK 1, 5 stages x 8 units. A unit = 5 lessons (~4 min: warm-up, meet,
  letters, match, listen, fill the gap, build, say it, mistakes again), a voiced encounter (wrong pick = friendly repair)
  that stamps the map, and a story with Yui (JA) / Jiwoo (KO) with a tap dictionary and 2 questions. Each stage ends
  with a stage review (70% to open the next stage); Level 1 ends with a mock exam (60%). Locked units: test out (80%).
- Letters ride inside lessons: hiragana (Stage 1), katakana (Stage 2), ~100 kanji (Stages 3-5); all of Hangul in 1-2.
- Memory: FSRS (Again/Hard/Good/Easy) on four card kinds born from lessons and stories: words, blocks (say it),
  listening, letters. One daily mix. Games (Karuta, Sushi rush, Match, Sentence train, Daily challenge) use Familiar+ words.
- XP: lesson 20 (replay 10), encounter 40, story 15, game 10, review 1 per card (30 a day), daily goal +10.
  Level comes from earned XP; spending never lowers it. Shields: hold 2, 1 free per 7-day run, buy for 800 XP.
  Restore a broken streak within 2 days for 1,500 XP, or free with 3 lessons in a day (once a month).
- Voices: Google voice online only for Beta 19 (Magpie Aria + Jason come later). Slower voice = 0.75x playback.
- Profile picture: own photo (cut to 256 px) or one of the Kotobu pictures.
- Level 2 (N4 / TOPIK 2, Stages 6-10) comes in Beta 20.

## 2026-12-10 · Beta 20 (2.0.23): fixes, faster start, device voice, richer lessons
David asked for: the Letters badge overlapping its kana, elements staying red after switching to Korean, the blue tap
flash, a faster start on Android, more varied ~5 minute lessons, and (added Dec 9) the device's own voice as an
offline option. Level 2 (N4 / TOPIK 2) moves to Beta 21, written on the new lesson format (David's pick).
- Letters badge: あア sits on one line inside the circle at its own size; the map is never wider than the phone.
- Korean colour: the map decorations took their colour from a page-level setting made before Korean applied; they now
  follow the course (jade in Korean). The red in the Seoul skyline (tower lights, lanterns) is scenery and stays.
- No blue flash when tapping, no text selection on buttons, taps react without the browser's delay.
- Faster start: the skyline is one cached picture instead of ~1,700 live shapes (page size 1,910 → 228 elements);
  only the current course loads before the first screen, the other course and the pictures right after.
- Voice: Settings › Voice = Google · online (default) or Device · offline (Android TextToSpeech / Windows voices, through
  tauri-plugin-tts). When the Google voice can't load, the device voice reads the line automatically.
- Lessons (~16–20 screens, about 5 minutes): warm-up (read or listen) → letters → each new word met on its own card and
  checked at once (listen, recall, or read, rotating) → pairing (every other lesson by sound) → the block and its
  sentences → listening + fill the gap → building blocks: English → target, target → English, dictation from audio
  (every other lesson) → comprehension: pick the right reply to a line from the unit's encounter (wrong picks show
  why) and, from Lesson 2, a listened two-line dialogue from the unit's story → say it → mistakes again (alternating
  recall and listening). Groups shuffle inside, a "n in a row" streak shows from 3 right answers.
