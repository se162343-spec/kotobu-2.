# Packs the voice clips into bucket files for the app (Android can't hold 70,000 loose files in one APK).
# Usage: python pack.py <clips folder> <out folder>
#   in:  clips/<f|m>/<ja|ko>/<12-hex id>.ogg
#   out: out/<f|m>-<ja|ko>/<first 2 hex of the id>.kv
# A bucket is: "KV1", the clip count (u32, little-endian), then per clip its 6-byte id and its length (u32),
# then the clips one after another in the same order. shell/src/lib.rs reads this.
import os, struct, sys
from collections import defaultdict


def pack(src, out):
    total = 0
    for voice in ("f", "m"):
        for lang in ("ja", "ko"):
            folder = os.path.join(src, voice, lang)
            if not os.path.isdir(folder):
                continue
            buckets = defaultdict(list)
            for name in sorted(os.listdir(folder)):
                stem, ext = os.path.splitext(name)
                if ext == ".ogg" and len(stem) == 12:
                    buckets[stem[:2]].append(stem)
            os.makedirs(os.path.join(out, f"{voice}-{lang}"), exist_ok=True)
            for prefix, ids in buckets.items():
                clips = [open(os.path.join(folder, i + ".ogg"), "rb").read() for i in ids]
                with open(os.path.join(out, f"{voice}-{lang}", prefix + ".kv"), "wb") as f:
                    f.write(b"KV1" + struct.pack("<I", len(ids)))
                    for i, c in zip(ids, clips):
                        f.write(bytes.fromhex(i) + struct.pack("<I", len(c)))
                    for c in clips:
                        f.write(c)
                total += len(ids)
    return total


if __name__ == "__main__":
    print(pack(sys.argv[1], sys.argv[2]), "clips packed")
