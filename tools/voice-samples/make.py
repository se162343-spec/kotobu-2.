# Makes a few Qwen3-TTS sample clips so David can pick voices by ear. Runs on GitHub (CPU).
import json, subprocess, sys, time, torch, soundfile as sf
from qwen_tts import Qwen3TTSModel

LINES = {
    "Japanese": ["おはようございます", "すみません、ちょっと待ってください。", "来週の旅行が楽しみです。"],
    "Korean": ["몇 살이에요?", "아, 고마워요.", "두 번째 방은 훨씬 넓고 밝았어요. 창문도 컸어요."],
}
model_id = sys.argv[1]
torch.set_num_threads(4)
m = Qwen3TTSModel.from_pretrained(model_id, dtype=torch.float32, device_map="cpu")
speakers = m.get_supported_speakers()
print("speakers:", speakers, "languages:", m.model.get_supported_languages(), flush=True)
out = []
for spk in speakers:
    for lang, texts in LINES.items():
        t = time.time()
        wavs, sr = m.generate_custom_voice(text=texts, language=[lang] * len(texts), speaker=spk)
        for i, w in enumerate(wavs):
            name = f"{spk}-{lang[:2].lower()}-{i}"
            sf.write(f"out/{name}.wav", w, sr)
            subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", f"out/{name}.wav", "-c:a", "libmp3lame", "-b:a", "64k", f"out/{name}.mp3"], check=True)
            out.append({"speaker": spk, "lang": lang, "text": texts[i], "file": f"{name}.mp3"})
        print(spk, lang, f"{time.time() - t:.0f}s", flush=True)
        json.dump(out, open("out/samples.json", "w"), ensure_ascii=False, indent=1)
