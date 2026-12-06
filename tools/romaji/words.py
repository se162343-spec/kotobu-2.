"""Builds crates/kotobu-core/src/lang/ja_words.txt: the kana words romaji uses to put spaces between words.
Run from the repo root: python3 tools/romaji/words.py"""
import json, glob, re

def hira(s):
    return ''.join(chr(ord(c) - 0x60) if 'ァ' <= c <= 'ヶ' else c for c in s)

KANA = re.compile(r'^[ぁ-ゖ]+$')  # hiragana only: katakana words are cut off by the change of script
PHRASE = re.compile(r'(です|でした|ます|ました|ません|ください)')  # whole sentences: the app cuts these itself
words, rare = set(), set()
def add(r, common=True, force=False):
    r = r or ''
    if KANA.match(r) and 2 <= len(r) <= 9 and (force or not PHRASE.search(r[1:])):
        (words if common else rare).add(r)

U2I = dict(zip('うくぐすつぬぶむる', 'いきぎしちにびみり'))
U2A = dict(zip('うくぐすつぬぶむる', 'わかがさたなばまら'))
TE = {'う': 'っ', 'つ': 'っ', 'る': 'っ', 'く': 'い', 'ぐ': 'い', 'す': 'し', 'ぬ': 'ん', 'ぶ': 'ん', 'む': 'ん'}
stems = set()  # a verb or adjective without its ending; the app joins the ending on (ます, て, ない, かった...)
def stem(x):
    x = hira(x)
    if KANA.match(x): stems.add(x)
def verb(r):
    if r.endswith('する'):
        stem(r[:-2] + 'し'); return
    if r == 'くる':
        stem('き'); stem('こ'); return
    if r[-1] in U2I:
        stem(r[:-1] + U2I[r[-1]]); stem(r[:-1] + U2A[r[-1]]); stem('いっ' if r == 'いく' else r[:-1] + TE[r[-1]])
    if r.endswith('る') and len(r) >= 2:  # could also be ichidan
        stem(r[:-1])
for e in json.load(open('content/dictionary/ja.json')):
    kana, pos = e[1], e[3]
    if pos in ('expression', 'particle', 'ending'):
        continue
    add(kana, False)
    if pos == 'verb': verb(hira(kana))
    if pos == 'する verb': stem(hira(kana) + 'し')
    if pos == 'い-adj' and kana.endswith('い'): stem(hira(kana)[:-1])
for lvl in json.load(open('content/words/ja.json')).values():
    for w in lvl:
        if len(w[1] or w[0]) <= 6: add(w[1] or w[0])
for w in json.load(open('content/stories/ja.json'))['L']:
    add(w[1] or w[0])
for w in ['こんにちわ', 'こんばんわ', 'ございます', 'ございました', 'です', 'でした', 'でしょう', 'だった', 'じゃない', 'じゃありません', 'ではありません', 'ください', 'ありがとう', 'すみません', 'おねがい', 'どうぞ', 'よろしく', 'おはよう', 'さようなら', 'おやすみなさい', 'いただきます', 'ごちそうさま', 'なん', 'なんで', 'どう', 'そう', 'こう', 'ああ', 'ひがし', 'にし', 'みなみ', 'きた', 'おまたせ', 'しつれい', 'よやく', 'にもつ', 'ちかく', 'きをつけて']:
    add(w, force=True)
verb('する'); verb('くる')
open('crates/kotobu-core/src/lang/ja_words.txt', 'w').write('\n'.join(sorted(words) + ['+' + x for x in sorted(rare - words)] + ['~' + x for x in sorted(stems)]) + '\n')
print(len(words), len(rare - words), len(stems))
