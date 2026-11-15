# Makes every Kotobu voice clip with Qwen3-TTS on a local NVIDIA GPU (David's RTX 5060 Ti 16 GB).
# Usage: python qwen_run.py lines.tsv out [--limit N]
#   Resumable: clips that already exist are skipped, so it can be stopped and started again.
#   Output: out/<f|m>/<lang>/<hash>.ogg (Opus, mono). Female: Ono Anna (ja), Sohee (ko). Male: Ryan (both).
import argparse, csv, ctypes, os, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

import soundfile as sf
import torch
from qwen_tts import Qwen3TTSModel

VOICES = {"f": {"ja": "ono_anna", "ko": "sohee"}, "m": {"ja": "ryan", "ko": "ryan"}}
LANG = {"ja": "Japanese", "ko": "Korean"}
SLOW = 0.85  # slow lines (beginner phrases) play at 85% speed, like 1.0


def batch_size(chars):
    # 32 at once was fastest on 16 GB for short lines; longer lines need more memory.
    return 32 if chars <= 20 else 16 if chars <= 40 else 8


def plausible(seconds, text):
    # catches a clip that came out empty or rambled on far past its text
    return 0.3 <= seconds <= 2.0 + len(text) * 0.45


def cap(chars):
    # the codec makes 12.5 tokens per second: stop 1 s past the longest plausible clip, so a rambling
    # clip (single characters often ramble) is cut short and still flagged, instead of running to 600
    return min(600, int(12.5 * (3.0 + chars * 0.45)))


def say(r):
    # a single kanji is not a word, so the model guesses or rambles (about 30% came out wrong): read its kana
    return r["speak"] if len(r["text"]) == 1 else r["text"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lines")
    ap.add_argument("out")
    ap.add_argument("--limit", type=int, default=0, help="only the first N lines per voice and language (test run)")
    ap.add_argument("--model", default="Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice")
    a = ap.parse_args()

    rows = list(csv.DictReader(open(a.lines, encoding="utf-8"), delimiter="\t", quoting=csv.QUOTE_NONE))  # a line that starts with a quote mark is not CSV quoting
    jobs = []
    for v, by_lang in VOICES.items():
        for lang in ("ja", "ko"):
            mine = [r for r in rows if r["lang"] == lang][: a.limit or None]
            os.makedirs(f"{a.out}/{v}/{lang}", exist_ok=True)
            jobs += [(v, lang, by_lang[lang], r) for r in mine if not os.path.exists(f"{a.out}/{v}/{lang}/{r['hash']}.ogg")]
    total = len(jobs)
    print(f"{total} clips to make", flush=True)
    if not total:
        return

    # keep the PC awake while this runs (no settings are changed; it ends with the script)
    if sys.platform == "win32":
        ctypes.windll.kernel32.SetThreadExecutionState(0x80000000 | 0x00000001)

    m = Qwen3TTSModel.from_pretrained(a.model, dtype=torch.bfloat16, device_map="cuda:0")
    tmp = f"{a.out}/_tmp"
    os.makedirs(tmp, exist_ok=True)
    failed = open(f"{a.out}/failed.tsv", "a", encoding="utf-8")
    pool = ThreadPoolExecutor(4)

    def encode(wav, ogg, slow):
        f = ["-af", f"atempo={SLOW}"] if slow else []
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", wav, *f, "-ac", "1", "-c:a", "libopus", "-b:a", "32k", ogg], check=True)
        os.remove(wav)

    # group by voice + language, shortest first, so each batch has similar lengths
    jobs.sort(key=lambda j: (j[0], j[1], len(j[3]["text"])))
    done, start, i = 0, time.time(), 0
    while i < total:
        v, lang, spk, r0 = jobs[i]
        n = batch_size(len(r0["text"]))
        batch = [j for j in jobs[i : i + n] if j[0] == v and j[1] == lang]
        texts = [say(j[3]) for j in batch]
        for attempt in (1, 2):
            try:
                wavs, sr = m.generate_custom_voice(text=texts, language=[LANG[lang]] * len(texts), speaker=spk, max_new_tokens=cap(max(map(len, texts))))
                break
            except torch.cuda.OutOfMemoryError:
                torch.cuda.empty_cache()
                if attempt == 2:
                    raise
                batch, texts = batch[: len(batch) // 2], texts[: len(texts) // 2]
        for (v, lang, spk, r), w in zip(batch, wavs):
            secs = len(w) / sr
            if not plausible(secs, say(r)):
                # up to 4 retries on its own (very short lines ramble about 1 time in 6), every other one
                # with a full stop added; if it's still off, log it for a human ear
                for k in range(4):
                    t = say(r) + ("" if k % 2 or say(r)[-1] in "。.?!？！" else "。" if lang == "ja" else ".")
                    w2, _ = m.generate_custom_voice(text=t, language=LANG[lang], speaker=spk, max_new_tokens=cap(len(say(r))))
                    w = w2[0]
                    secs = len(w) / sr
                    if plausible(secs, say(r)):
                        break
                else:
                    failed.write(f"{v}\t{lang}\t{r['hash']}\t{secs:.1f}\t{r['text']}\n")
                    failed.flush()
            wav = f"{tmp}/{v}-{lang}-{r['hash']}.wav"
            sf.write(wav, w, sr)
            pool.submit(encode, wav, f"{a.out}/{v}/{lang}/{r['hash']}.ogg", r["slow"] == "1")
        i += len(batch)
        done += len(batch)
        rate = done / (time.time() - start)
        print(f"{done}/{total}  {rate:.2f} clips/s  about {(total - done) / rate / 3600:.1f} h left  [{v} {lang}]", flush=True)
    pool.shutdown(wait=True)
    print("finished", flush=True)


if __name__ == "__main__":
    main()
