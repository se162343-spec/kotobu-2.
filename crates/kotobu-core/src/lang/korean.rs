//! Korean helpers: split a syllable into its letters, build syllables, and
//! romanize Korean the way it is said (Revised Romanization with the usual
//! sound changes: linking, nasal and liquid assimilation, aspiration,
//! palatalization). 감사합니다 -> gamsahamnida.

pub const INITIALS: [char; 19] =
    ['ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'];
pub const VOWELS: [char; 21] =
    ['ㅏ', 'ㅐ', 'ㅑ', 'ㅒ', 'ㅓ', 'ㅔ', 'ㅕ', 'ㅖ', 'ㅗ', 'ㅘ', 'ㅙ', 'ㅚ', 'ㅛ', 'ㅜ', 'ㅝ', 'ㅞ', 'ㅟ', 'ㅠ', 'ㅡ', 'ㅢ', 'ㅣ'];
/// '\0' = no final
pub const FINALS: [char; 28] = [
    '\0', 'ㄱ', 'ㄲ', 'ㄳ', 'ㄴ', 'ㄵ', 'ㄶ', 'ㄷ', 'ㄹ', 'ㄺ', 'ㄻ', 'ㄼ', 'ㄽ', 'ㄾ', 'ㄿ', 'ㅀ', 'ㅁ', 'ㅂ', 'ㅄ', 'ㅅ', 'ㅆ', 'ㅇ',
    'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];
const NONE: char = '\0';

pub fn is_syllable(c: char) -> bool {
    ('가'..='힣').contains(&c)
}

/// 한 -> (ㅎ, ㅏ, ㄴ). `c` must be a Hangul syllable.
pub fn split(c: char) -> (char, char, char) {
    let n = c as usize - 0xAC00;
    (INITIALS[n / 588], VOWELS[n % 588 / 28], FINALS[n % 28])
}

/// (ㅎ, ㅏ, ㄴ) -> 한; None if a letter is in the wrong place.
pub fn join(i: char, v: char, f: char) -> Option<char> {
    let a = INITIALS.iter().position(|&x| x == i)?;
    let b = VOWELS.iter().position(|&x| x == v)?;
    let c = FINALS.iter().position(|&x| x == f)?;
    char::from_u32(0xAC00 + (a * 588 + b * 28 + c) as u32)
}

#[rustfmt::skip]
fn ri(c: char) -> &'static str {
    match c {
        'ㄱ' => "g", 'ㄲ' => "kk", 'ㄴ' => "n", 'ㄷ' => "d", 'ㄸ' => "tt", 'ㄹ' => "r", 'ㅁ' => "m", 'ㅂ' => "b", 'ㅃ' => "pp", 'ㅅ' => "s",
        'ㅆ' => "ss", 'ㅈ' => "j", 'ㅉ' => "jj", 'ㅊ' => "ch", 'ㅋ' => "k", 'ㅌ' => "t", 'ㅍ' => "p", 'ㅎ' => "h", _ => "",
    }
}
#[rustfmt::skip]
fn rv(c: char) -> &'static str {
    match c {
        'ㅏ' => "a", 'ㅐ' => "ae", 'ㅑ' => "ya", 'ㅒ' => "yae", 'ㅓ' => "eo", 'ㅔ' => "e", 'ㅕ' => "yeo", 'ㅖ' => "ye", 'ㅗ' => "o", 'ㅘ' => "wa",
        'ㅙ' => "wae", 'ㅚ' => "oe", 'ㅛ' => "yo", 'ㅜ' => "u", 'ㅝ' => "wo", 'ㅞ' => "we", 'ㅟ' => "wi", 'ㅠ' => "yu", 'ㅡ' => "eu", 'ㅢ' => "ui",
        'ㅣ' => "i", _ => "",
    }
}
#[rustfmt::skip]
fn rf(c: char) -> &'static str {
    match c { 'ㄱ' => "k", 'ㄴ' => "n", 'ㄷ' => "t", 'ㄹ' => "l", 'ㅁ' => "m", 'ㅂ' => "p", 'ㅇ' => "ng", _ => "" }
}
/// a compound final splits in two before a vowel (값이 -> 갑시)
#[rustfmt::skip]
fn split_final(c: char) -> Option<(char, char)> {
    Some(match c {
        'ㄳ' => ('ㄱ', 'ㅅ'), 'ㄵ' => ('ㄴ', 'ㅈ'), 'ㄶ' => ('ㄴ', 'ㅎ'), 'ㄺ' => ('ㄹ', 'ㄱ'), 'ㄻ' => ('ㄹ', 'ㅁ'), 'ㄼ' => ('ㄹ', 'ㅂ'),
        'ㄽ' => ('ㄹ', 'ㅅ'), 'ㄾ' => ('ㄹ', 'ㅌ'), 'ㄿ' => ('ㄹ', 'ㅍ'), 'ㅀ' => ('ㄹ', 'ㅎ'), 'ㅄ' => ('ㅂ', 'ㅅ'),
        _ => return None,
    })
}
/// the sound a final makes before a consonant or at the end
#[rustfmt::skip]
fn neut(c: char) -> char {
    match c {
        'ㄲ' | 'ㅋ' | 'ㄳ' | 'ㄺ' => 'ㄱ',
        'ㅅ' | 'ㅆ' | 'ㅈ' | 'ㅊ' | 'ㅌ' | 'ㅎ' => 'ㄷ',
        'ㅍ' | 'ㅄ' | 'ㄿ' => 'ㅂ',
        'ㄵ' | 'ㄶ' => 'ㄴ',
        'ㄻ' => 'ㅁ',
        'ㄼ' | 'ㄽ' | 'ㄾ' | 'ㅀ' => 'ㄹ',
        x => x,
    }
}
#[rustfmt::skip]
fn asp(c: char) -> Option<char> {
    match c { 'ㄱ' => Some('ㅋ'), 'ㄷ' => Some('ㅌ'), 'ㅂ' => Some('ㅍ'), 'ㅈ' => Some('ㅊ'), _ => None }
}

/// One word of Hangul syllables -> how it is said, as (initial, vowel, final) letters.
pub fn said(word: &str) -> Vec<[char; 3]> {
    let mut s: Vec<[char; 3]> = word
        .chars()
        .map(|c| {
            let (i, v, f) = split(c);
            [i, v, f]
        })
        .collect();
    for k in 0..s.len() {
        let mut f = s[k][2];
        if k + 1 == s.len() {
            s[k][2] = neut(f);
            break;
        }
        let mut i = s[k + 1][0];
        let hieut = matches!(f, 'ㅎ' | 'ㄶ' | 'ㅀ');
        let keep_of = |f: char| if f == 'ㅎ' { NONE } else { split_final(f).unwrap().0 };
        if i == 'ㅇ' {
            // linking: the final moves over to the next vowel
            if f == 'ㅇ' || f == NONE {
                continue;
            }
            if f == 'ㅎ' {
                s[k][2] = NONE;
                continue;
            }
            let (keep, mut mv) = match split_final(f) {
                Some((a, b)) => (a, if b == 'ㅎ' { NONE } else { b }),
                None => (NONE, f),
            };
            if mv != NONE && s[k + 1][1] == 'ㅣ' && (mv == 'ㄷ' || mv == 'ㅌ') {
                mv = if mv == 'ㄷ' { 'ㅈ' } else { 'ㅊ' };
            }
            s[k][2] = keep;
            if mv != NONE {
                s[k + 1][0] = mv;
            }
            continue;
        }
        // aspiration: ㅎ meets ㄱ ㄷ ㅂ ㅈ, from either side
        if hieut {
            if let Some(a) = asp(i) {
                s[k + 1][0] = a;
                s[k][2] = keep_of(f);
                continue;
            }
            if i == 'ㅅ' {
                s[k + 1][0] = 'ㅆ';
                s[k][2] = keep_of(f);
                continue;
            }
        }
        if f == 'ㅎ' && i == 'ㄴ' {
            s[k][2] = 'ㄴ';
            continue;
        }
        let nf = neut(f);
        if i == 'ㅎ' && f != 'ㄹ' {
            if let Some(a) = asp(nf) {
                s[k + 1][0] = a;
                s[k][2] = NONE;
                continue;
            }
        }
        f = nf;
        // ㄹ after anything but ㄹ is said ㄴ (종로 -> 종노, 국립 -> 국닙)
        if i == 'ㄹ' && f != NONE && f != 'ㄹ' && f != 'ㄴ' {
            i = 'ㄴ';
        }
        // liquid: ㄴ and ㄹ side by side become ㄹㄹ (신라, 설날)
        if (f == 'ㄴ' && i == 'ㄹ') || (f == 'ㄹ' && i == 'ㄴ') {
            f = 'ㄹ';
            i = 'ㄹ';
        }
        // nasal: ㄱ ㄷ ㅂ before ㄴ ㅁ become ㅇ ㄴ ㅁ
        if i == 'ㄴ' || i == 'ㅁ' {
            f = match f {
                'ㄱ' => 'ㅇ',
                'ㄷ' => 'ㄴ',
                'ㅂ' => 'ㅁ',
                x => x,
            };
        }
        s[k][2] = f;
        s[k + 1][0] = i;
    }
    s
}

pub fn romanize_word(word: &str) -> String {
    let s = said(word);
    let mut out = String::new();
    for (k, [i, v, f]) in s.iter().enumerate() {
        let prev_f = if k > 0 { s[k - 1][2] } else { NONE };
        out += if *i == 'ㄹ' {
            if prev_f == 'ㄹ' {
                "l"
            } else {
                "r"
            }
        } else {
            ri(*i)
        };
        out += rv(*v);
        out += rf(*f);
    }
    out
}

/// Romanize any text: Hangul runs are romanized word by word, everything else stays.
pub fn romanize(text: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for c in text.chars().chain(std::iter::once('\0')) {
        if is_syllable(c) {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            out += &romanize_word(&word);
            word.clear();
        }
        match c {
            '\0' => {}
            '。' => out.push('.'),
            '、' => out.push(','),
            _ => out.push(c),
        }
    }
    out
}

/// A lone letter (ㄱ, ㅏ) by its sound, for the Hangul lessons.
#[rustfmt::skip]
pub fn letter_sound(c: char) -> &'static str {
    match c {
        'ㄱ' => "g/k", 'ㄷ' => "d/t", 'ㄹ' => "r/l", 'ㅂ' => "b/p", 'ㅇ' => "ng",
        c if INITIALS.contains(&c) => ri(c),
        c => rv(c),
    }
}
