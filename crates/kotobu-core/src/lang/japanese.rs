//! Japanese helpers: kana -> romaji, furigana alignment, ruby markup.
//! Card text may hold `<ruby>漢字<rt>かんじ</rt></ruby>` markup; nothing else is kept.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

const KANJI_CLASS: &str = r"\x{3400}-\x{4DBF}\x{4E00}-\x{9FFF}\x{F900}-\x{FAFF}々〆ヶ";

pub fn is_kanji(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '々' | '〆' | 'ヶ')
}
pub fn has_kanji(s: &str) -> bool {
    s.chars().any(is_kanji)
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// Katakana -> hiragana (ァ..ヶ).
pub fn to_hira(s: &str) -> String {
    s.chars().map(|c| if ('ァ'..='ヶ').contains(&c) { char::from_u32(c as u32 - 0x60).unwrap() } else { c }).collect()
}

/// Kanji runs and non-kanji runs, in order.
fn runs(s: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut last: Option<bool> = None;
    for c in s.chars() {
        let k = is_kanji(c);
        if last == Some(k) {
            out.last_mut().unwrap().push(c);
        } else {
            out.push(c.to_string());
        }
        last = Some(k);
    }
    out
}

static RUBY_SIMPLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[^<&\r\x00]|</?(?:ruby|rt|rp|rb)>)*$").unwrap());
static RUBY_TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<(/?)(ruby|rt|rp|rb)>|[^<]+").unwrap());
static RUBY_TAG_ANY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<(/?)(ruby|rt|rp|rb)\b[^>]*>").unwrap());
static ANY_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());

#[derive(Debug, PartialEq)]
enum Tok {
    Text(String),
    Tag { name: String, close: bool },
}

/// Tokens of simple, well-nested ruby markup, or None for anything unusual.
fn ruby_tokens(html: &str) -> Option<Vec<Tok>> {
    if !RUBY_SIMPLE.is_match(html) {
        return None;
    }
    let (mut out, mut stack): (Vec<Tok>, Vec<String>) = (vec![], vec![]);
    for m in RUBY_TOKEN.captures_iter(html) {
        let Some(tag) = m.get(2) else {
            out.push(Tok::Text(m[0].to_string()));
            continue;
        };
        let tag = tag.as_str().to_string();
        let close = !m[1].is_empty();
        if close {
            if stack.pop().as_deref() != Some(tag.as_str()) {
                return None;
            }
        } else {
            // nested ruby, rt outside ruby, rt inside rt: leave these to the slow path
            let ok = if tag == "ruby" { stack.is_empty() } else { stack.last().map(String::as_str) == Some("ruby") };
            if !ok {
                return None;
            }
            stack.push(tag.clone());
        }
        out.push(Tok::Tag { name: tag, close });
    }
    stack.is_empty().then_some(out)
}

/// Keeps only `<ruby>`, `<rt>`, `<rp>`, `<rb>`; anything else becomes plain,
/// escaped text, so markup like `<img onerror=...>` can never run.
pub fn sanitize_ruby(html: &str) -> String {
    if html.is_empty() {
        return String::new();
    }
    if let Some(toks) = ruby_tokens(html) {
        let s: String = toks
            .iter()
            .map(|t| match t {
                Tok::Text(x) => escape_html(x),
                Tok::Tag { name, close } => format!("<{}{}>", if *close { "/" } else { "" }, name),
            })
            .collect();
        return s.trim().to_string();
    }
    // unusual markup: drop every tag except ruby ones, then escape the text between them
    let kept = RUBY_TAG_ANY.replace_all(html, |c: &regex::Captures| format!("\u{0}{}{}\u{1}", &c[1], c[2].to_lowercase()));
    let kept = ANY_TAG.replace_all(&kept, "");
    let s: String =
        kept.split(['\u{0}', '\u{1}']).enumerate().map(|(i, p)| if i % 2 == 1 { format!("<{p}>") } else { escape_html(p) }).collect();
    s.trim().to_string()
}

#[rustfmt::skip]
fn romaji_base(c: char) -> Option<&'static str> {
    Some(match c {
        'あ' => "a", 'い' => "i", 'う' => "u", 'え' => "e", 'お' => "o",
        'か' => "ka", 'き' => "ki", 'く' => "ku", 'け' => "ke", 'こ' => "ko",
        'さ' => "sa", 'し' => "shi", 'す' => "su", 'せ' => "se", 'そ' => "so",
        'た' => "ta", 'ち' => "chi", 'つ' => "tsu", 'て' => "te", 'と' => "to",
        'な' => "na", 'に' => "ni", 'ぬ' => "nu", 'ね' => "ne", 'の' => "no",
        'は' => "ha", 'ひ' => "hi", 'ふ' => "fu", 'へ' => "he", 'ほ' => "ho",
        'ま' => "ma", 'み' => "mi", 'む' => "mu", 'め' => "me", 'も' => "mo",
        'や' => "ya", 'ゆ' => "yu", 'よ' => "yo",
        'ら' => "ra", 'り' => "ri", 'る' => "ru", 'れ' => "re", 'ろ' => "ro",
        'わ' => "wa", 'を' => "o", 'ん' => "§",
        'が' => "ga", 'ぎ' => "gi", 'ぐ' => "gu", 'げ' => "ge", 'ご' => "go",
        'ざ' => "za", 'じ' => "ji", 'ず' => "zu", 'ぜ' => "ze", 'ぞ' => "zo",
        'だ' => "da", 'ぢ' => "ji", 'づ' => "zu", 'で' => "de", 'ど' => "do",
        'ば' => "ba", 'び' => "bi", 'ぶ' => "bu", 'べ' => "be", 'ぼ' => "bo",
        'ぱ' => "pa", 'ぴ' => "pi", 'ぷ' => "pu", 'ぺ' => "pe", 'ぽ' => "po",
        'ぁ' => "a", 'ぃ' => "i", 'ぅ' => "u", 'ぇ' => "e", 'ぉ' => "o", 'ゔ' => "vu",
        _ => return None,
    })
}
#[rustfmt::skip]
fn small_y(c: char) -> Option<&'static str> {
    match c { 'ゃ' => Some("a"), 'ゅ' => Some("u"), 'ょ' => Some("o"), _ => None }
}
#[rustfmt::skip]
fn punct(c: char) -> Option<&'static str> {
    Some(match c {
        '、' | '，' => ", ", '。' => ". ", '？' => "? ", '！' => "! ", '　' | '・' => " ", '〜' => "~", '「' | '」' => "\"",
        _ => return None,
    })
}

static GOZAIMASU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\w)(gozaimasu|kudasai)").unwrap());

/// Hepburn romaji, long o written "ou", with a space between words. Empty if the text has kanji.
pub fn kana_to_romaji(text: &str) -> String {
    // fixed greetings where は is read "wa"
    let orig: Vec<char> = text.replace("こんにちは", "こんにちわ").replace("こんばんは", "こんばんわ").chars().collect();
    if orig.iter().any(|c| is_kanji(*c)) {
        return String::new();
    }
    let mut out = String::new();
    let mut run: Vec<char> = Vec::new();
    let flush = |run: &mut Vec<char>, out: &mut String, kata: bool| {
        if run.is_empty() {
            return;
        }
        if !out.is_empty() && !out.ends_with(' ') && !out.ends_with('"') {
            out.push(' ');
        }
        // a katakana run is one loanword
        out.push_str(&if kata { syllables(run) } else { words(run).join(" ") });
        run.clear();
    };
    // a change between hiragana and katakana is a word break too (パン を -> pan o)
    let mut kata = false;
    for &o in &orig {
        let c = to_hira(&o.to_string()).chars().next().unwrap_or(o);
        if romaji_base(c).is_some() || small_y(c).is_some() || c == 'っ' || c == 'ー' {
            let k = ('ァ'..='ヶ').contains(&o) || (o == 'ー' && kata);
            if k != kata && !run.is_empty() {
                flush(&mut run, &mut out, kata);
            }
            kata = k;
            run.push(c);
        } else {
            flush(&mut run, &mut out, kata);
            match punct(c) {
                Some(p) => out.push_str(p),
                None => out.push(c),
            }
        }
    }
    flush(&mut run, &mut out, kata);
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let fixed = GOZAIMASU.replace_all(&out, "$1 $2");
    let mut cs = fixed.chars();
    match cs.next() {
        Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
        None => String::new(),
    }
}

/// Kana words (and, marked ~, verb and adjective stems) from the course: see tools/romaji/words.py.
/// (common words, rare words, stems).
type Lexicon = (HashSet<&'static str>, HashSet<&'static str>, HashSet<&'static str>);
static LEXICON: LazyLock<Lexicon> = LazyLock::new(|| {
    let (mut w, mut rare, mut st) = (HashSet::new(), HashSet::new(), HashSet::new());
    for l in include_str!("ja_words.txt").lines() {
        if let Some(x) = l.strip_prefix('~') {
            st.insert(x);
        } else if let Some(x) = l.strip_prefix('+') {
            rare.insert(x);
        } else {
            w.insert(l);
        }
    }
    (w, rare, st)
});
const PARTICLES: [&str; 20] =
    ["は", "が", "を", "に", "で", "と", "も", "へ", "の", "か", "ね", "よ", "から", "まで", "より", "や", "けど", "ので", "のに", "って"];
/// Endings that stay joined to a stem: tabe+mashita, ka+ite+imasu, taka+katta.
const ENDINGS: [&str; 27] = [
    "ます", "ました", "ません", "ませんでした", "ましょう", "たい", "たくない", "たかった", "ない", "なかった", "なくて", "て", "た", "で",
    "だ", "います", "いました", "いません", "いる", "いた", "くない", "かった", "くて", "くなかった", "る", "う", "く",
];

/// A run of kana cut into words, each in romaji. The cut with the fewest pieces wins; words from the course
/// beat particles, and a stem only counts with an ending after it. Kana it does not know stay joined.
fn words(run: &[char]) -> Vec<String> {
    let (lex, rare, stems) = &*LEXICON;
    let n = run.len();
    let piece = |i: usize, j: usize| run[i..j].iter().collect::<String>();
    // never cut before a small kana or ー, or right after っ
    let small = |j: usize| j < n && (small_y(run[j]).is_some() || "ぁぃぅぇぉー".contains(run[j]));
    let ok_cut = |j: usize| j == n || (!small(j) && run[j - 1] != 'っ');
    // state 0: after a word; 1: after an ending (another may follow); 2: after a stem (an ending must follow);
    // 3: after a particle (two particles in a row are rare, so a second one costs more)
    #[derive(Clone, Copy, PartialEq)]
    enum K { Word, Particle, Stem, Ending, Unknown }
    let mut best = vec![[f64::INFINITY; 4]; n + 1];
    let mut from = vec![[(0usize, 0usize, K::Word); 4]; n + 1];
    best[0][0] = 0.0;
    for i in 0..n {
        for st in 0..4 {
            let c0 = best[i][st];
            if c0.is_infinite() {
                continue;
            }
            let mut go = |j: usize, k: K, cost: f64, ns: usize| {
                if c0 + cost < best[j][ns] {
                    best[j][ns] = c0 + cost;
                    from[j][ns] = (i, st, k);
                }
            };
            for j in (i + 1..=n.min(i + 10)).filter(|&j| !small(j)) {
                let w = piece(i, j);
                let w = w.as_str();
                // only a stem may end on っ (it-te, mat-te)
                if !ok_cut(j) {
                    if st != 2 && stems.contains(w) {
                        go(j, K::Stem, 1.1, 2);
                    }
                    continue;
                }
                if (st == 1 || st == 2) && ENDINGS.contains(&w) {
                    go(j, K::Ending, 0.05, 1);
                }
                if st == 2 {
                    continue;
                }
                if lex.contains(w) {
                    go(j, K::Word, 1.0, 0);
                } else if rare.contains(w) {
                    go(j, K::Word, if j - i == 2 { 1.4 } else { 1.25 }, 0);
                }
                if PARTICLES.contains(&w) {
                    go(j, K::Particle, if st == 3 { 1.3 } else { 1.05 }, 3);
                }
                if stems.contains(w) {
                    go(j, K::Stem, if j - i == 1 { 1.3 } else { 1.1 }, 2);
                }
            }
            if st != 2 {
                if let Some(j) = (i + 1..=n).find(|&j| ok_cut(j)) {
                    go(j, K::Unknown, 2.5 * (j - i) as f64, 0);
                }
            }
        }
    }
    let mut st = [0, 1, 3].into_iter().min_by(|a, b| best[n][*a].total_cmp(&best[n][*b])).unwrap_or(0);
    let mut cuts = Vec::new();
    let mut j = n;
    while j > 0 {
        let (i, ps, k) = from[j][st];
        cuts.push((i, j, k));
        j = i;
        st = ps;
    }
    cuts.reverse();
    // endings join their stem, unknown kana join each other; each joined piece is read as a whole
    let mut parts: Vec<(usize, usize, K)> = Vec::new();
    for (i, j, k) in cuts {
        match parts.last_mut() {
            Some(last) if k == K::Ending || (k == K::Unknown && last.2 == K::Unknown) => {
                last.1 = j;
                if k == K::Ending {
                    last.2 = K::Stem;
                }
            }
            _ => parts.push((i, j, k)),
        }
    }
    let out: Vec<String> = parts
        .into_iter()
        .map(|(i, j, k)| match (k, piece(i, j).as_str()) {
            (K::Particle, "は") => "wa".to_string(),
            (K::Particle, "へ") => "e".to_string(),
            (K::Particle, "を") => "o".to_string(),
            _ => syllables(&run[i..j]),
        })
        .collect();
    out
}

/// Kana to Hepburn, letter by letter (no spaces added).
fn syllables(s: &[char]) -> String {
    let mut out = String::new();
    let mut geminate = false;
    let mut i = 0;
    while i < s.len() {
        let ch = s[i];
        if ch == 'っ' {
            geminate = true;
            i += 1;
            continue;
        }
        if ch == 'ー' {
            if let Some(v) = out.chars().last().filter(|c| "aiueo".contains(*c)) {
                out.push(v);
            }
            i += 1;
            continue;
        }
        let Some(base) = romaji_base(ch) else {
            match punct(ch) {
                Some(p) => out.push_str(p),
                None => out.push(ch),
            }
            geminate = false;
            i += 1;
            continue;
        };
        let mut syl = base.to_string();
        let nx = s.get(i + 1).copied();
        if let Some(y) = nx.and_then(small_y).filter(|_| syl.ends_with('i')) {
            let stem = &syl[..syl.len() - 1];
            syl = if matches!(stem, "sh" | "ch" | "j") { format!("{stem}{y}") } else { format!("{stem}y{y}") };
            i += 1;
        } else if let Some(n) = nx.filter(|n| "ぁぃぅぇぉ".contains(*n) && syl != "§") {
            let head = if ch == 'う' { "w".to_string() } else { syl[..syl.len() - 1].to_string() };
            syl = head + romaji_base(n).unwrap();
            i += 1;
        }
        if geminate && syl != "§" {
            let first = if syl.starts_with("ch") { 't' } else { syl.chars().next().unwrap() };
            syl.insert(0, first);
        }
        geminate = false;
        out.push_str(&syl);
        i += 1;
    }
    // ん: n' before a vowel or y, otherwise n
    let chars: Vec<char> = out.chars().collect();
    let mut fixed = String::new();
    for (k, &c) in chars.iter().enumerate() {
        if c == '§' {
            fixed.push_str(if chars.get(k + 1).is_some_and(|n| "aiueoy".contains(*n)) { "n'" } else { "n" });
        } else {
            fixed.push(c);
        }
    }
    fixed
}

/// 食べる + たべる -> 食(た)べる ; お願い + おねがい -> お願(ねが)い.
/// Falls back to the whole word if the reading can't be lined up.
pub fn build_furigana(word: &str, reading: &str) -> String {
    if word.is_empty() || reading.is_empty() || !has_kanji(word) {
        return String::new();
    }
    let whole = format!("{word}({reading})");
    let runs = runs(word);
    let rd: Vec<char> = to_hira(reading).chars().collect();
    let find = |needle: &[char], from: usize| (from..=rd.len().saturating_sub(needle.len())).find(|&p| rd[p..].starts_with(needle));
    let (mut pos, mut out) = (0usize, String::new());
    for (i, run) in runs.iter().enumerate() {
        if is_kanji(run.chars().next().unwrap()) {
            let end = if i == runs.len() - 1 {
                rd.len()
            } else {
                let next: Vec<char> = to_hira(&runs[i + 1]).chars().collect();
                match find(&next, pos + 1) {
                    Some(e) => e,
                    None => return whole,
                }
            };
            if end <= pos {
                return whole;
            }
            out += &format!("{run}({})", rd[pos..end].iter().collect::<String>());
            pos = end;
        } else {
            let k: Vec<char> = to_hira(run).chars().collect();
            if !rd[pos.min(rd.len())..].starts_with(&k) {
                return whole;
            }
            out += run;
            pos += k.len();
        }
    }
    if pos == rd.len() {
        out
    } else {
        whole
    }
}

static KANJI_RUBY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"([{KANJI_CLASS}\x{{3041}}-\x{{3096}}\x{{30A1}}-\x{{30FC}}\x{{FF66}}-\x{{FF9F}}]+)\(([^()<>]+)\)")).unwrap()
});

fn ruby_for(base: &str, reading: &str) -> String {
    let reading = reading.trim();
    if !has_kanji(base) {
        return base.to_string();
    }
    // line kanji runs up against the reading, so only kanji get furigana
    let parts = runs(base);
    let pattern: String = parts.iter().map(|p| if has_kanji(p) { "(.+?)".to_string() } else { regex::escape(p) }).collect();
    if let Some(am) = Regex::new(&format!("^{pattern}$"))
        .ok()
        .and_then(|r| r.captures(reading).map(|c| c.iter().skip(1).map(|m| m.unwrap().as_str().to_string()).collect::<Vec<_>>()))
    {
        let mut gi = am.iter();
        return parts
            .iter()
            .map(|p| if has_kanji(p) { format!("<ruby>{p}<rt>{}</rt></ruby>", gi.next().unwrap()) } else { p.clone() })
            .collect();
    }
    // the reading covers the kanji only: keep leading kana outside the ruby
    let lead: String = base.chars().take_while(|c| !is_kanji(*c)).collect();
    if !lead.is_empty() && !reading.starts_with(&lead) {
        return format!("{lead}<ruby>{}<rt>{reading}</rt></ruby>", &base[lead.len()..]);
    }
    // the same trailing hiragana on both sides: split it out (食べ(たべ) -> 食(た)べ)
    let trail = |s: &str| {
        s.chars().rev().take_while(|c| ('\u{3041}'..='\u{3096}').contains(c)).collect::<Vec<_>>().into_iter().rev().collect::<String>()
    };
    let (bt, rt) = (trail(base), trail(reading));
    if !bt.is_empty() && bt == rt {
        return format!("<ruby>{}<rt>{}</rt></ruby>{bt}", &base[..base.len() - bt.len()], &reading[..reading.len() - rt.len()]);
    }
    format!("<ruby>{base}<rt>{reading}</rt></ruby>")
}

static RUBY_PAIR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<ruby>([^<]*)<rt>([^<]*)</rt></ruby>").unwrap());

/// Furigana only over kanji (Beta 14): `<ruby>お願いします<rt>おねがいします</rt></ruby>` becomes
/// お`<ruby>願<rt>ねが</rt></ruby>`いします, and a ruby over kana alone is dropped. Expects sanitized markup.
pub fn kanji_only_ruby(html: &str) -> String {
    RUBY_PAIR
        .replace_all(html, |c: &regex::Captures| {
            let (base, reading) = (&c[1], &c[2]);
            if base.chars().all(is_kanji) {
                c[0].to_string()
            } else {
                ruby_for(base, reading)
            }
        })
        .into_owned()
}

/// A word and its reading as ruby markup, furigana only over its kanji (escaped, safe to show).
pub fn word_ruby(word: &str, reading: &str) -> String {
    if reading.is_empty() || reading == word || !has_kanji(word) {
        return escape_html(word);
    }
    kanji_only_ruby(&format!("<ruby>{}<rt>{}</rt></ruby>", escape_html(word), escape_html(reading)))
}

/// Drops the furigana over kanji the learner already knows well (the "only new kanji" setting).
pub fn hide_known_ruby(html: &str, known: &dyn Fn(char) -> bool) -> String {
    RUBY_PAIR
        .replace_all(html, |c: &regex::Captures| {
            let base = &c[1];
            if base.chars().filter(|ch| is_kanji(*ch)).all(known) {
                base.to_string()
            } else {
                c[0].to_string()
            }
        })
        .into_owned()
}

/// 漢字(かんじ) -> `<ruby>漢字<rt>かんじ</rt></ruby>`; full-width brackets work too.
pub fn convert_furigana_to_ruby(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let t = escape_html(&text.replace('（', "(").replace('）', ")"));
    let t = KANJI_RUBY.replace_all(&t, |c: &regex::Captures| ruby_for(&c[1], &c[2]));
    sanitize_ruby(&t)
}

/// Plain text and full kana reading of ruby markup:
/// `<ruby>今日<rt>きょう</rt></ruby>` -> ("今日", "きょう").
pub fn extract_kanji_kana(html: &str) -> (String, String) {
    if html.is_empty() {
        return (String::new(), String::new());
    }
    let toks = ruby_tokens(html)
        .or_else(|| {
            let clean = sanitize_ruby(html)
                .replace("&amp;", "&")
                .replace("&lt;", "＜")
                .replace("&gt;", "＞")
                .replace("&quot;", "\"")
                .replace("&#39;", "'");
            ruby_tokens(&clean)
        })
        .unwrap_or_default();
    // kanji: all text outside <rt>; kana: each ruby becomes its first <rt> (or its own text)
    let (mut kanji, mut kana, mut ruby_text, mut rt_text) = (String::new(), String::new(), String::new(), String::new());
    let (mut in_ruby, mut in_rt, mut rts) = (false, false, 0);
    for t in &toks {
        match t {
            Tok::Tag { name, close } if name == "ruby" => {
                if *close {
                    kana += if rts > 0 { &rt_text } else { &ruby_text };
                }
                in_ruby = !close;
                ruby_text.clear();
                rt_text.clear();
                rts = 0;
            }
            Tok::Tag { name, close } if name == "rt" => {
                in_rt = !close;
                if in_rt {
                    rts += 1;
                }
            }
            Tok::Tag { .. } => {}
            Tok::Text(x) => {
                if !in_rt {
                    kanji += x;
                }
                if !in_ruby {
                    kana += x;
                } else {
                    ruby_text += x;
                    if in_rt && rts == 1 {
                        rt_text += x;
                    }
                }
            }
        }
    }
    let (kanji, kana) = (kanji.trim().to_string(), kana.trim().to_string());
    let kana = if kana.is_empty() { kanji.clone() } else { kana };
    (kanji, kana)
}

#[cfg(test)]
mod beta14_tests {
    use super::*;

    #[test]
    fn furigana_sits_only_over_kanji() {
        assert_eq!(word_ruby("お願いします", "おねがいします"), "お<ruby>願<rt>ねが</rt></ruby>いします");
        assert_eq!(
            word_ruby("どうぞよろしくお願いします", "どうぞよろしくおねがいします"),
            "どうぞよろしくお<ruby>願<rt>ねが</rt></ruby>いします"
        );
        assert_eq!(word_ruby("食べ物", "たべもの"), "<ruby>食<rt>た</rt></ruby>べ<ruby>物<rt>もの</rt></ruby>");
        assert_eq!(word_ruby("ありがとう", "ありがとう"), "ありがとう");
        assert_eq!(kanji_only_ruby("<ruby>新しい<rt>あたらしい</rt></ruby>本"), "<ruby>新<rt>あたら</rt></ruby>しい本");
        assert_eq!(kanji_only_ruby("<ruby>今日<rt>きょう</rt></ruby>は"), "<ruby>今日<rt>きょう</rt></ruby>は");
        assert_eq!(kanji_only_ruby("<ruby>すし<rt>すし</rt></ruby>"), "すし");
    }

    #[test]
    fn known_kanji_lose_their_furigana() {
        let html = "<ruby>今日<rt>きょう</rt></ruby>は<ruby>雨<rt>あめ</rt></ruby>";
        assert_eq!(hide_known_ruby(html, &|c| c == '雨'), "<ruby>今日<rt>きょう</rt></ruby>は雨");
        assert_eq!(hide_known_ruby(html, &|c| c == '今'), html);
    }
}
