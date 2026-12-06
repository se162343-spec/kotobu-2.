use kotobu_core::lang::japanese::*;
use kotobu_core::lang::korean::*;

#[test]
fn kana_to_romaji_hepburn_with_long_o_as_ou() {
    assert_eq!(kana_to_romaji("たべる"), "Taberu");
    assert_eq!(kana_to_romaji("がっこう"), "Gakkou");
    assert_eq!(kana_to_romaji("きょう"), "Kyou");
    assert_eq!(kana_to_romaji("こんにちは"), "Konnichiwa");
    assert_eq!(kana_to_romaji("コーヒー"), "Koohii");
    assert_eq!(kana_to_romaji("きんえん"), "Kin'en");
    assert_eq!(kana_to_romaji("おはようございます"), "Ohayou gozaimasu");
    assert_eq!(kana_to_romaji("まっちゃ"), "Matcha");
    assert_eq!(kana_to_romaji("食べる"), "", "kanji cannot be read");
    // Beta 16d: a space between words, particles read the way they are said
    assert_eq!(kana_to_romaji("どうぞよろしくおねがいします"), "Douzo yoroshiku onegai shimasu");
    assert_eq!(kana_to_romaji("あさです。"), "Asa desu.");
    assert_eq!(kana_to_romaji("きょうはなんようびですか"), "Kyou wa nan'youbi desu ka");
    assert_eq!(kana_to_romaji("みぎにまがってください"), "Migi ni magatte kudasai");
    assert_eq!(kana_to_romaji("メニューをおねがいします"), "Menyuu o onegai shimasu");
}

#[test]
fn furigana_lines_up_with_okurigana() {
    assert_eq!(build_furigana("食べる", "たべる"), "食(た)べる");
    assert_eq!(convert_furigana_to_ruby("食(た)べる"), "<ruby>食<rt>た</rt></ruby>べる");
    assert_eq!(convert_furigana_to_ruby(&build_furigana("お願い", "おねがい")), "お<ruby>願<rt>ねが</rt></ruby>い");
    assert_eq!(convert_furigana_to_ruby("お願いします(おねがいします)"), "お<ruby>願<rt>ねが</rt></ruby>いします");
    assert_eq!(build_furigana("大丈夫", "だいじょうぶ"), "大丈夫(だいじょうぶ)");
    assert_eq!(to_hira("カタカナ"), "かたかな");
}

#[test]
fn sanitize_ruby_keeps_ruby_and_nothing_else() {
    assert_eq!(sanitize_ruby("<ruby>漢<rt>かん</rt></ruby>"), "<ruby>漢<rt>かん</rt></ruby>");
    let dirty = sanitize_ruby(r#"<img src=x onerror=alert(1)><ruby class="a">字<rt>じ</rt></ruby><script>x</script>"#);
    assert!(!dirty.contains("<img") && !dirty.contains("<script") && !dirty.contains("onerror=alert(1)>"), "{dirty}");
    assert!(dirty.contains("<ruby>字<rt>じ</rt></ruby>"));
    assert_eq!(sanitize_ruby("a < b"), "a &lt; b");
}

#[test]
fn extract_kanji_kana_gives_the_plain_text_and_the_reading() {
    assert_eq!(extract_kanji_kana("<ruby>今日<rt>きょう</rt></ruby>は"), ("今日は".into(), "きょうは".into()));
    assert_eq!(extract_kanji_kana(""), (String::new(), String::new()));
}

#[test]
fn korean_romanization_follows_the_sound_changes() {
    assert_eq!(romanize("감사합니다"), "gamsahamnida");
    assert_eq!(romanize("신라"), "silla");
    assert_eq!(romanize("국립"), "gungnip");
    assert_eq!(romanize("같이"), "gachi");
    assert_eq!(romanize("좋다"), "jota");
    assert_eq!(romanize("안녕하세요. 네!"), "annyeonghaseyo. ne!");
    assert_eq!(letter_sound('ㄱ'), "g/k");
    assert_eq!(letter_sound('ㅏ'), "a");
}

#[test]
fn hangul_split_and_join_round_trip() {
    for ch in "한국어값닭".chars() {
        let (i, v, f) = split(ch);
        assert_eq!(join(i, v, f), Some(ch));
    }
}
