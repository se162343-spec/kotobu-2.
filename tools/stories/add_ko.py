# Adds hand-written Korean stories to the content: stories/ko.json, path/spine.json, i18n es/pt and voices/lines.tsv.
# Usage: python3 tools/stories/add_ko.py tools/stories/ko/*.txt   (run from the repo root; safe to re-run, it replaces stories by id)
#
# Story source format (one or more stories per file):
#   @ k1-91 K1.2.4 Food swipe                    id, home lesson, arc, mode (swipe | scroll | text)
#   # 빵집 | The Bakery | La panadería | A padaria  Korean title | English | Spanish | Portuguese
#   ? Question | Pregunta | Pergunta              quiz question; answers follow, the right one first
#   - Answer | Respuesta | Resposta
#   g 0 1 eun                                     grammar note on page 0, line 1
#   = neunde | 는데 | English note | Spanish | Portuguese   a new grammar note (id | title | explanation)
#   + 빵집 | bakery | noun | panadería | padaria    a new word for the story word list ("+ 이사! |..." adds a second sense)
#   p bread                                       a new page with its picture
#   빵집|에 가요=가다:polite. | English | Spanish | Portuguese
# Korean markup: spaces are real spaces; "|" splits a word from its particles or endings; "=lemma" points a
# conjugated word at its dictionary form; ":form" names the form (short names in FORMS); a leading "@" marks a name.
import csv, hashlib, json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / "content"
PUNCT = '.,?!"…~·\''
# short names for the forms; anything else is written out with "_" for spaces
FORMS = {
    "pol": "polite", "pp": "polite past", "cas": "casual", "casp": "casual past", "req": "polite request",
    "desc": "describing form (now)", "descp": "describing form (past)", "fut": "future modifier",
    "go": "고 form (and)", "aseo": "아서 form (and so, then)", "jiman": "지만 form (but)", "pjiman": "past 지만 form (but)",
    "aux": "아/어 form (joins a helper verb)", "ado": "아도 form (even if)", "ji": "지 form", "ge": "게 form (-ly)",
    "shall": "shall we?", "lets": "let's", "will": "I'll (promise)", "hon": "honorific", "honp": "honorific past",
    "formal": "formal", "formalp": "formal past", "if": "if, when", "bc": "because, so", "must": "아야 form (must)",
    "while": "while", "want": "want to", "noun": "noun form", "inorder": "in order to", "quote": "they say (quoting)",
}


def load(p):
    return json.loads((ROOT / p).read_text(encoding="utf-8"))


def dump(p, v):
    (ROOT / p).write_text(json.dumps(v, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


def parse(path):
    stories, cur, words, notes = [], None, [], []
    for n, raw in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("//"):
            continue
        tag, rest = line[0], line[1:].strip()
        if line.startswith("@ "):
            sid, home, *arc_mode = rest.split()
            cur = {"id": sid, "home": home, "arc": " ".join(arc_mode[:-1]), "mode": arc_mode[-1], "pages": [], "q": [], "g": [], "title": None}
            stories.append(cur)
        elif line.startswith("+ "):
            words.append([x.strip() for x in rest.split("|")])
        elif line.startswith("= "):
            notes.append([x.strip() for x in rest.split("|")])
        elif cur is None:
            raise SystemExit(f"{path}:{n}: text before the first @ story line")
        elif line.startswith("# "):
            cur["title"] = [x.strip() for x in rest.split("|")]
        elif line.startswith("? "):
            cur["q"].append({"q": [x.strip() for x in rest.split("|")], "a": []})
        elif line.startswith("- "):
            cur["q"][-1]["a"].append([x.strip() for x in rest.split("|")])
        elif tag == "g" and re.fullmatch(r"g \d+ \d+ [\w-]+", line):
            a, b, gid = rest.split()
            cur["g"].append([int(a), int(b), gid])
        elif tag == "p" and re.fullmatch(r"p [\w-]+", line):
            cur["pages"].append({"pic": rest, "lines": []})
        else:
            parts = [x.strip() for x in line.split("|")]
            # the Korean itself contains "|" markers, so the three translations are the last three fields
            if len(parts) < 4:
                raise SystemExit(f"{path}:{n}: a story line needs Korean | English | Spanish | Portuguese")
            cur["pages"][-1]["lines"].append({"ko": "|".join(parts[:-3]), "tr": parts[-3:], "at": f"{path}:{n}"})
    return stories, words, notes


MISSING = {}  # words used but not in the word list, reported all at once


def tokens(ko, index, at):
    out = []
    chunks = ko.split(" ")
    for ci, chunk in enumerate(chunks):
        if ci:
            out.append([" ", "", 0, -1, 0, 2])
        lead = ""
        while chunk and chunk[0] in PUNCT:
            lead, chunk = lead + chunk[0], chunk[1:]
        trail = ""
        while chunk and chunk[-1] in PUNCT:
            trail, chunk = chunk[-1] + trail, chunk[:-1]
        if lead:
            out.append([lead, "", 0, -1, 0, 2])
        for pi, part in enumerate(chunk.split("|") if chunk else []):
            name = part.startswith("@")
            part = part.lstrip("@")
            m = re.fullmatch(r"([^=:]+)(?:=([^:]+))?(?::(.+))?", part)
            if not m:
                raise SystemExit(f"{at}: can't read {part!r}")
            surface, lemma, form = m.group(1), m.group(2) or m.group(1), m.group(3)
            form = FORMS.get(form, form.replace("_", " ")) if form else 0
            if surface.isdigit() and lemma == surface:
                out.append([surface, "", 0, -1, 0, 2])  # a number written in digits is read, not looked up
                continue
            if lemma not in index:
                MISSING.setdefault(lemma, at)
                continue
            # a chunk-initial 이 is "this", never the subject marker that follows a word
            # shortcut: 이 meaning "two" must be written as a digit (2|년); upgrade if that gets awkward
            at_index = index["이 (this)"] if lemma == "이" and not pi and index[lemma] == index["이 (subject)"] else index[lemma]
            out.append([surface, "", 0, at_index, form, 3 if name else 1 if pi else 0])
        if trail:
            out.append([trail, "", 0, -1, 0, 2])
    return out


def main():
    st, spine, voices_path = load("stories/ko.json"), load("path/spine.json"), ROOT / "voices/lines.tsv"
    es, pt = load("i18n/es.json"), load("i18n/pt.json")
    L = st["L"]
    index = {}
    for i, w in enumerate(L):
        index.setdefault(w[0], i)
    if not any(w[0] == "이" and w[2] == "this" for w in L):
        L.append(["이", "", "this", "determiner"])
    index["이 (subject)"] = index["이"]
    index["이 (this)"] = next(i for i, w in enumerate(L) if w[0] == "이" and w[2] == "this")
    es["M"].setdefault("this", "este, esta")
    pt["M"].setdefault("this", "este, esta")
    all_stories = []
    for f in sys.argv[1:]:
        s, words, notes = parse(f)
        for gid, title, en, g_es, g_pt in notes:
            st["G"][gid] = {"t": title, "e": en, "x": ""}
            es["M"][en], pt["M"][en] = g_es, g_pt
        for w in words:
            ko, en, pos, wes, wpt = w
            if ko.endswith("!"):  # "+ 이사! | moving house": a second sense of a word already in the list
                ko = ko[:-1]
                same = [i for i, x in enumerate(L) if x[0] == ko and x[2] == en]
                if not same:
                    L.append([ko, "", en, "" if pos == "-" else pos])
                index[ko] = same[0] if same else len(L) - 1
            elif ko not in index:
                index[ko] = len(L)
                L.append([ko, "", en, "" if pos == "-" else pos])
            if wes != en:
                es["M"].setdefault(en, wes)
            if wpt != en:
                pt["M"].setdefault(en, wpt)
        all_stories += s

    def tr(en, t_es, t_pt):
        if t_es != en:
            es["M"][en] = t_es
        if t_pt != en:
            pt["M"][en] = t_pt
        return en

    by_id = {x["id"]: i for i, x in enumerate(st["S"])}
    voice_rows = list(csv.reader(voices_path.open(encoding="utf-8"), delimiter="\t"))
    have = {(r[0], r[1]) for r in voice_rows[1:]}
    new_voice = []
    for s in all_stories:
        tj, te, tes, tpt = s["title"]
        story = {"id": s["id"], "lv": s["id"].split("-")[0].upper(), "tj": tj, "te": tr(te, tes, tpt), "arc": s["arc"], "mode": s["mode"], "pages": []}
        for p in s["pages"]:
            lines = []
            for ln in p["lines"]:
                lines.append({"en": tr(*ln["tr"]), "t": tokens(ln["ko"], index, ln["at"])})
                text = re.sub(r'["“”]', "", "".join(t[0] for t in lines[-1]["t"])).strip()
                h = hashlib.sha1(f"ko|{text}".encode()).hexdigest()[:12]
                if ("ko", h) not in have:
                    have.add(("ko", h))
                    new_voice.append(["ko", h, "0", text, text])
            story["pages"].append({"pic": p["pic"], "lines": lines})
        story["q"] = [{"q": tr(*q["q"]), "a": [tr(*a) for a in q["a"]]} for q in s["q"]]
        bad = [g[2] for g in s["g"] if g[2] not in st["G"]]
        if bad:
            raise SystemExit(f"{s['id']}: no grammar note called {', '.join(bad)}")
        story["g"] = s["g"]
        if s["id"] in by_id:
            st["S"][by_id[s["id"]]] = story
        else:
            by_id[s["id"]] = len(st["S"])
            st["S"].append(story)
        spine["ko"]["s"][s["id"]] = s["home"]
    if MISSING:
        raise SystemExit("Not in the word list yet; add them with + lines (nothing was written):\n" + "\n".join(f"  {w}  ({at})" for w, at in MISSING.items()))
    lv_order = {"K1": 0, "K2": 1, "K3": 2}
    st["S"].sort(key=lambda x: (lv_order[x["lv"]], int(x["id"].split("-")[1])))
    dump("stories/ko.json", st)
    dump("path/spine.json", spine)
    dump("i18n/es.json", es)
    dump("i18n/pt.json", pt)
    with voices_path.open("a", encoding="utf-8", newline="") as f:
        csv.writer(f, delimiter="\t", lineterminator="\n").writerows(new_voice)
    print(f"{len(all_stories)} stories, {len(new_voice)} new voice lines, {len(L)} words")


if __name__ == "__main__":
    main()
