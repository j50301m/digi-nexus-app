//! The fixed wording of the labels the engine BUILDS — the §8-1-2-1 requirement lines and the
//! DigiXros headings.
//!
//! A card-authored prompt is quoted from the card's own faces; an engine-built label has no
//! single card to quote, so every phrase here is quoted from the official faces of that language
//! the way a requirement line prints it (「特徴に「水棲」を含むLv.4」, 「登場消耗值13以下」,
//! "[Aqua] or [Sea Animal] in any trait"). `cards::guard` re-reads the corpus and holds each
//! phrase, instantiated with a key some face carries, to a face — a template nobody prints is a
//! translation the player cannot find on any card.
//!
//! `language` is indexed en / ja / zh-Hant / zh-Hans everywhere; an index past the four reads
//! the English cell, as every other four-language table in the engine does. `referrer` is the
//! card whose line prints the key: a split spelling follows that card's own face
//! (`display_name_for`).
//!
//! Where the English faces print one Japanese phrase two ways, the sentence here is the form the
//! §8-1-2-1 requirement lines print: "[X] in text" (AD1-001 "Lv.3 w/[Omnimon] in text") rather
//! than the effect-box "with [X] in its text", "[Aqua] or [Sea Animal] in any trait" (BT24-059)
//! rather than EX3-014's "in one of their traits". A per-card choice would need the face at run
//! time; the display table only carries the names.

use crate::card_def::{CardType, PlayCostBound, save_keyword};
use crate::display_name::display_name_for;

fn pick(table: &[&'static str; 4], language: usize) -> &'static str {
    table.get(language).copied().unwrap_or(table[0])
}

/// The bracket a language puts around a quoted name or trait in a sentence: `[X]`, 「X」, 「X」,
/// “X”.
pub(crate) fn quote(text: &str, language: usize) -> String {
    match language {
        1 | 2 => format!("「{text}」"),
        3 => format!("“{text}”"),
        _ => format!("[{text}]"),
    }
}

/// The keys as that language quotes them, an OR-list joined with `/` the way every face joins
/// one (「アグモン」/「グレイモン」, “亚古兽”/“暴龙兽”, "[Agumon]/[Greymon]").
fn quoted_list(referrer: &str, keys: &[&'static str], language: usize) -> String {
    keys.iter()
        .map(|key| quote(display_name_for(referrer, key, language), language))
        .collect::<Vec<_>>()
        .join("/")
}

/// 「名称に「X」を含む」 (§2-3-1-3) as each face writes it, an OR-list joined with `/` inside the
/// sentence the way 「名称に「アグモン」/「グレイモン」を含む」 prints it. English: "[X] in name"
/// (AD1-025 "Lv.6 w/[Garurumon] in name", BT14-066 "w/[Numemon]/[Monzaemon] in name").
pub(crate) fn name_contains_any(referrer: &str, keys: &[&'static str], language: usize) -> String {
    let list = quoted_list(referrer, keys, language);
    match language {
        1 => format!("名称に{list}を含む"),
        2 => format!("名稱包含{list}"),
        3 => format!("名称中包含{list}"),
        _ => format!("{list} in name"),
    }
}

/// [`name_contains_any`] for the one name a `DigivolveReq::name` holds.
pub(crate) fn name_contains(referrer: &str, key: &'static str, language: usize) -> String {
    name_contains_any(referrer, &[key], language)
}

/// A name the card must BE (§2-3-1-2): the bare quoted name, an OR-list `/`-joined the way
/// BT15-060 prints 「アグモン」/「グレイモン」 and "[Agumon]/[Greymon]".
pub(crate) fn name_exact_any(referrer: &str, keys: &[&'static str], language: usize) -> String {
    quoted_list(referrer, keys, language)
}

/// [`name_exact_any`] for one name.
pub(crate) fn name_exact(referrer: &str, key: &'static str, language: usize) -> String {
    name_exact_any(referrer, &[key], language)
}

/// The English face enumerates the family one Japanese fragment covers — BT24-059 "[Aqua] or
/// [Sea Animal]", EX3-014 "[Dragon], [saur], or [Ceratopsian]" — so the en display cell of a
/// fragment is that list `/`-joined, and this spells it out the way the face does.
fn enumerate_en(cells: &[&str]) -> String {
    let pieces: Vec<String> = cells
        .iter()
        .flat_map(|cell| cell.split('/'))
        .map(|piece| format!("[{piece}]"))
        .collect();
    match pieces.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} or {b}"),
        [init @ .., last] => format!("{}, or {last}", init.join(", ")),
    }
}

/// 「特徴に「X」を含む」 (Q3377, a SUBSTRING of a trait) as each face writes it: ja
/// 「特徴に「水棲」を含む」, zh-Hant 「含有「水棲」特徵」, zh-Hans 「特征中包含“水栖”」, en
/// "[Aqua] or [Sea Animal] in any trait" (all four on BT24-059).
pub(crate) fn trait_fragment_any(referrer: &str, keys: &[&'static str], language: usize) -> String {
    let cells: Vec<&str> = keys
        .iter()
        .map(|key| display_name_for(referrer, key, language))
        .collect();
    match language {
        1..=3 => {
            let list = cells
                .iter()
                .map(|cell| quote(cell, language))
                .collect::<Vec<_>>()
                .join("/");
            match language {
                1 => format!("特徴に{list}を含む"),
                2 => format!("含有{list}特徵"),
                _ => format!("特征中包含{list}"),
            }
        }
        _ => format!("{} in any trait", enumerate_en(&cells)),
    }
}

/// [`trait_fragment_any`] for one fragment.
pub(crate) fn trait_fragment(referrer: &str, key: &'static str, language: usize) -> String {
    trait_fragment_any(referrer, &[key], language)
}

/// 「特徴に「X」を持つ」 (a WHOLE trait) as each face writes it: ja 「特徴に「サイボーグ型」/「SoC」を
/// 持つ」, zh-Hant 「擁有「生化型」/「SoC」特徵」, zh-Hans 「拥有“改造型”/“SoC”特征」 (BT17-057), en
/// "[ADVENTURE] trait" (ST20-02 "w/[ADVENTURE] trait") and "[Cyborg] or [SoC] trait" for a list.
pub(crate) fn trait_any(referrer: &str, keys: &[&'static str], language: usize) -> String {
    match language {
        1 => format!("特徴に{}を持つ", quoted_list(referrer, keys, language)),
        2 => format!("擁有{}特徵", quoted_list(referrer, keys, language)),
        3 => format!("拥有{}特征", quoted_list(referrer, keys, language)),
        _ => {
            let cells: Vec<&str> = keys
                .iter()
                .map(|key| display_name_for(referrer, key, language))
                .collect();
            format!("{} trait", enumerate_en(&cells))
        }
    }
}

/// [`trait_any`] for one trait.
pub(crate) fn trait_word(referrer: &str, key: &'static str, language: usize) -> String {
    trait_any(referrer, &[key], language)
}

/// 「「X」の記述がある」 (Q5846, anywhere on the printed card) around an already-quoted token: ja
/// 「「オメガモン」の記述がある」, zh-Hant 「有記載「奧米加獸」」, zh-Hans 「记述有“奥米加兽”」 (AD1-001),
/// en "[Omnimon] in text" (AD1-001 "Lv.3 w/[Omnimon] in text").
fn in_text_phrase(quoted: &str, language: usize) -> String {
    match language {
        1 => format!("{quoted}の記述がある"),
        2 => format!("有記載{quoted}"),
        3 => format!("记述有{quoted}"),
        _ => format!("{quoted} in text"),
    }
}

/// [`in_text_phrase`] for a name or trait token the display table carries.
pub(crate) fn in_text(referrer: &str, key: &'static str, language: usize) -> String {
    in_text_phrase(
        &quote(display_name_for(referrer, key, language), language),
        language,
    )
}

/// [`in_text_phrase`] for the ＜Save＞ icon, whose brackets are part of the keyword: BT12-048
/// 「≪セーブ≫の記述があるデジモンカード」 / "Digimon card w/＜Save＞ in text".
pub(crate) fn save_in_text(language: usize) -> String {
    in_text_phrase(save_keyword(language), language)
}

/// 「登場コスト13以下」 / 「登場コスト10以上」 as the requirement line writes it (BT16-048,
/// BT20-101): ja and zh-Hant put the bound after the number, zh-Hans writes 「不高于13」 /
/// 「为10或更高」, en "play cost 13 or less" / "play cost 10 or higher".
pub(crate) fn play_cost_bound(bound: PlayCostBound, language: usize) -> String {
    match (bound, language) {
        (PlayCostBound::Exactly(n), 1) => format!("登場コスト{n}"),
        (PlayCostBound::Exactly(n), 2) => format!("登場消耗值{n}"),
        (PlayCostBound::Exactly(n), 3) => format!("登场费用{n}"),
        (PlayCostBound::Exactly(n), _) => format!("play cost {n}"),
        (PlayCostBound::AtMost(n), 1) => format!("登場コスト{n}以下"),
        (PlayCostBound::AtMost(n), 2) => format!("登場消耗值{n}以下"),
        (PlayCostBound::AtMost(n), 3) => format!("登场费用不高于{n}"),
        (PlayCostBound::AtMost(n), _) => format!("play cost {n} or less"),
        (PlayCostBound::AtLeast(n), 1) => format!("登場コスト{n}以上"),
        (PlayCostBound::AtLeast(n), 2) => format!("登場消耗值{n}以上"),
        (PlayCostBound::AtLeast(n), 3) => format!("登场费用为{n}或更高"),
        (PlayCostBound::AtLeast(n), _) => format!("play cost {n} or higher"),
    }
}

/// The price a line ends with, as the line prints it: "Cost 3" / 「コスト3」 / 「消耗值3」 /
/// 「费用3」.
pub(crate) fn cost(amount: i32, language: usize) -> String {
    match language {
        1 => format!("コスト{amount}"),
        2 => format!("消耗值{amount}"),
        3 => format!("费用{amount}"),
        _ => format!("Cost {amount}"),
    }
}

/// A level as every face writes it: "Lv.5".
pub(crate) fn level(level: u8) -> String {
    format!("Lv.{level}")
}

/// An under-card requirement as the faces write it: ja 「進化元に「オウリュウモン」がある」
/// (BT9-111), zh-Hant 「進化元中有「銀鏡獸」」 (BT18-071; 94 faces, against 7 for BT9-111's own
/// 「進化元有「王龍獸」」), zh-Hans 「进化源中存在“王龙兽”」 (BT9-111), en "[Mercurymon] in
/// digivolution cards" (BT18-071 "w/[Mercurymon] in digivolution cards").
pub(crate) fn under_name(referrer: &str, key: &'static str, language: usize) -> String {
    let quoted = quote(display_name_for(referrer, key, language), language);
    match language {
        1 => format!("進化元に{quoted}がある"),
        2 => format!("進化元中有{quoted}"),
        3 => format!("进化源中存在{quoted}"),
        _ => format!("{quoted} in digivolution cards"),
    }
}

/// A card type as the faces name it — 「デジモンカード」, 「行動卡」 (the zh-Hant Option card,
/// docs/official-terms.md).
pub(crate) fn card_type_word(card_type: CardType, language: usize) -> &'static str {
    let words = match card_type {
        CardType::Digimon => [
            "Digimon card",
            "デジモンカード",
            "數碼寶貝卡",
            "数码宝贝卡牌",
        ],
        CardType::Tamer => ["Tamer card", "テイマーカード", "馴獸師卡", "驯兽师卡牌"],
        CardType::Option => ["Option card", "オプションカード", "行動卡", "选项卡牌"],
        CardType::DigiEgg => ["Digi-Egg card", "デジタマカード", "數碼蛋卡", "数码蛋卡牌"],
    };
    pick(&words, language)
}

/// [`card_type_word`] counted: the English face pluralises the head ("5 Digimon cards"), the
/// other three keep the noun and add a counter (「デジモンカード5枚」, 「5張…數碼寶貝卡」,
/// 「5张…数码宝贝卡牌」) — see [`counted`].
pub(crate) fn card_type_words(card_type: CardType, language: usize) -> String {
    let word = card_type_word(card_type, language);
    if language == 0 {
        format!("{word}s")
    } else {
        word.to_string()
    }
}

/// A multi-card slot counted the way its face counts it (EX3-014): ja 「…デジモンカード5枚」,
/// zh-Hant 「5張…數碼寶貝卡」, zh-Hans 「5张…数码宝贝卡牌」, en "5 Digimon cards …" — the English
/// noun is already plural in `text` (see [`card_type_words`]). An unbounded slot (`u8::MAX`) is
/// counted 「∞枚」 / 「∞張」 / 「∞张」 / "∞ …" the way BT12-112 and BT21-030 print it.
pub(crate) fn counted(text: &str, count: u8, language: usize) -> String {
    let count = if count == u8::MAX {
        "∞".to_string()
    } else {
        count.to_string()
    };
    match language {
        1 => format!("{text}{count}枚"),
        2 => format!("{count}張{text}"),
        3 => format!("{count}张{text}"),
        _ => format!("{count} {text}"),
    }
}

/// The cross-material constraint a DigiXros line prints (EX3-014 「名称の異なるデジモンカード
/// 5枚」): "w/different names" / 「名称の異なる」 / 「名稱不同」 / 「名称不同」.
pub(crate) fn distinct_names(language: usize) -> &'static str {
    pick(
        &["w/different names", "名称の異なる", "名稱不同", "名称不同"],
        language,
    )
}

/// The number-keyed sibling of [`distinct_names`] (BT19-065 「カードナンバーの異なる特徴に
/// 「サイボーグ型」/「合成型」を持つLv.5以下のデジモンカード5枚」): "w/different card numbers" /
/// 「カードナンバーの異なる」 / 「卡片編號不同」 / 「卡牌编号不同」.
pub(crate) fn distinct_numbers(language: usize) -> &'static str {
    pick(
        &[
            "w/different card numbers",
            "カードナンバーの異なる",
            "卡片編號不同",
            "卡牌编号不同",
        ],
        language,
    )
}

/// Test-only: every phrase this module can print, instantiated with keys real faces carry, as
/// `(what, language, text)` — the population `cards::guard` holds to the corpus. A phrase that
/// reaches the player is in this list or it is not guarded; the list is what makes "quoted from
/// a face" a checked claim rather than a comment. Every builder above has a row here, the
/// `/`-joined list forms included; the composed DigiXros heading is held to its faces by
/// `sim::xros_link`'s own tests.
#[cfg(test)]
pub(crate) fn samples() -> Vec<(&'static str, usize, String)> {
    use crate::card_def::{Color, color_word, color_word_short};
    let mut out = Vec::new();
    let mut four = |what: &'static str, texts: [String; 4]| {
        for (language, text) in texts.into_iter().enumerate() {
            out.push((what, language, text));
        }
    };
    let per_language = |f: &dyn Fn(usize) -> String| [f(0), f(1), f(2), f(3)];
    // AD1-025: 「名称に「ガルルモン」を含むLv.6」 / "Lv.6 w/[Garurumon] in name".
    four(
        "name_contains",
        per_language(&|l| name_contains("AD1-025", "ガルルモン", l)),
    );
    // BT14-066: 「名称に「ヌメモン」/「もんざえモン」を含むLv.5」 / "w/[Numemon]/[Monzaemon] in name".
    four(
        "name_contains_any",
        per_language(&|l| name_contains_any("BT14-066", &["ヌメモン", "もんざえモン"], l)),
    );
    // BT10-013: 「シャウトモン」 / "[Shoutmon]".
    four(
        "name_exact",
        per_language(&|l| name_exact("BT10-013", "シャウトモン", l)),
    );
    // BT15-060: 「アグモン」/「グレイモン」 / "[Agumon]/[Greymon]"; its zh-Hant face has no DigiXros
    // line, so that cell is AD1-001's 「暴龍獸」/「加魯魯獸」.
    four(
        "name_exact_any",
        [
            name_exact_any("BT15-060", &["アグモン", "グレイモン"], 0),
            name_exact_any("BT15-060", &["アグモン", "グレイモン"], 1),
            name_exact_any("AD1-001", &["グレイモン", "ガルルモン"], 2),
            name_exact_any("BT15-060", &["アグモン", "グレイモン"], 3),
        ],
    );
    // BT24-059: 「特徴に「水棲」を含むLv.4」 / "[Aqua] or [Sea Animal] in any trait".
    four(
        "trait_fragment",
        per_language(&|l| trait_fragment("BT24-059", "水棲", l)),
    );
    // BT15-007: 「特徴に「鳥」/「獣」を含む」 — the two-fragment list form.
    four(
        "trait_fragment_any",
        per_language(&|l| trait_fragment_any("BT15-007", &["鳥", "獣"], l)),
    );
    // ST20-02: 「特徴に「アドベンチャー」を持つ」 / "w/[ADVENTURE] trait".
    four(
        "trait_word",
        per_language(&|l| trait_word("ST20-02", "アドベンチャー", l)),
    );
    // BT17-057: 「特徴に「サイボーグ型」/「SoC」を持つ」 / "[Cyborg] or [SoC] trait".
    four(
        "trait_any",
        per_language(&|l| trait_any("BT17-057", &["サイボーグ型", "SoC"], l)),
    );
    // AD1-001: 「「オメガモン」の記述がある」 / "w/[Omnimon] in text".
    four(
        "in_text",
        per_language(&|l| in_text("AD1-001", "オメガモン", l)),
    );
    // BT12-048: 「≪セーブ≫の記述があるデジモンカード」 / "Digimon card w/＜Save＞ in text".
    four("save_in_text", per_language(&|l| save_in_text(l)));
    four(
        "play_cost_bound",
        per_language(&|l| play_cost_bound(PlayCostBound::Exactly(12), l)),
    );
    // BT16-048 / BT20-101.
    four(
        "play_cost_bound",
        per_language(&|l| play_cost_bound(PlayCostBound::AtMost(13), l)),
    );
    four(
        "play_cost_bound",
        per_language(&|l| play_cost_bound(PlayCostBound::AtLeast(10), l)),
    );
    four("cost", per_language(&|l| cost(3, l)));
    four("level", per_language(&|_| level(5)));
    // BT18-071 en / zh-Hant, BT9-111 ja / zh-Hans: the under-card sentence of each language.
    four(
        "under_name",
        [
            under_name("BT18-071", "メルキューレモン", 0),
            under_name("BT9-111", "オウリュウモン", 1),
            under_name("BT18-071", "メルキューレモン", 2),
            under_name("BT9-111", "オウリュウモン", 3),
        ],
    );
    for card_type in [
        CardType::Digimon,
        CardType::Tamer,
        CardType::Option,
        CardType::DigiEgg,
    ] {
        four(
            "card_type_word",
            per_language(&|l| card_type_word(card_type, l).to_string()),
        );
    }
    // EX3-014: "5 Digimon cards" / 「デジモンカード5枚」 / 「5張…數碼寶貝卡」 — the counter and the
    // plural are held to the face together with the noun they count.
    four(
        "counted",
        [
            counted(&card_type_words(CardType::Digimon, 0), 5, 0),
            counted(&card_type_words(CardType::Digimon, 1), 5, 1),
            counted("含有「龍」特徵名稱不同的數碼寶貝卡", 5, 2),
            counted("特征中包含“龙”且名称不同的数码宝贝卡牌", 5, 3),
        ],
    );
    // BT12-112 / BT21-030: 「デジモンカード∞枚」, "∞ Digimon cards"; the zh cells are the whole
    // BT21-030 slot, which puts the counter in front.
    four(
        "counted",
        [
            counted(&card_type_words(CardType::Digimon, 0), u8::MAX, 0),
            counted(&card_type_words(CardType::Digimon, 1), u8::MAX, 1),
            counted(
                "卡片編號不同擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡",
                u8::MAX,
                2,
            ),
            counted(
                "卡牌编号不同且拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌",
                u8::MAX,
                3,
            ),
        ],
    );
    four(
        "distinct_names",
        per_language(&|l| distinct_names(l).to_string()),
    );
    four(
        "distinct_numbers",
        per_language(&|l| distinct_numbers(l).to_string()),
    );
    for color in [
        Color::Red,
        Color::Blue,
        Color::Yellow,
        Color::Green,
        Color::Black,
        Color::Purple,
        Color::White,
    ] {
        four(
            "color_word",
            per_language(&|l| color_word(color, l).to_string()),
        );
        four(
            "color_word_short",
            per_language(&|l| color_word_short(color, l).to_string()),
        );
    }
    // EX3-014: the three-piece English enumeration, "[Dragon], [saur], or [Ceratopsian]".
    out.push((
        "enumerate_en",
        0,
        enumerate_en(&[display_name_for("EX3-014", "竜", 0)]),
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BT10-013's face writes 「多路路獸」 where the pool's row writes 多魯路獸: the sentence
    /// follows the referring card.
    #[test]
    fn a_split_spelling_follows_the_referring_card() {
        assert_eq!(
            name_contains("BT10-013", "ドルルモン", 2),
            "名稱包含「多路路獸」"
        );
        assert_eq!(
            name_contains("BT19-033", "ドルルモン", 2),
            "名稱包含「多魯路獸」"
        );
        assert_eq!(name_exact("BT10-013", "ドルルモン", 2), "「多路路獸」");
    }

    #[test]
    fn the_english_enumeration_is_written_the_way_the_face_writes_it() {
        assert_eq!(enumerate_en(&["Aqua/Sea Animal"]), "[Aqua] or [Sea Animal]");
        assert_eq!(
            enumerate_en(&["Dragon/saur/Ceratopsian"]),
            "[Dragon], [saur], or [Ceratopsian]"
        );
        assert_eq!(enumerate_en(&["Bird"]), "[Bird]");
        assert_eq!(
            enumerate_en(&["Aqua/Sea Animal", "Bird"]),
            "[Aqua], [Sea Animal], or [Bird]"
        );
    }

    #[test]
    fn a_fragment_sentence_carries_its_own_language() {
        assert_eq!(
            trait_fragment("BT24-059", "水棲", 0),
            "[Aqua] or [Sea Animal] in any trait"
        );
        assert_eq!(
            trait_fragment("BT24-059", "水棲", 1),
            "特徴に「水棲」を含む"
        );
        assert_eq!(trait_fragment("BT24-059", "水棲", 2), "含有「水棲」特徵");
        assert_eq!(trait_fragment("BT24-059", "水棲", 3), "特征中包含“水栖”");
        assert_eq!(
            name_contains("AD1-025", "ガルルモン", 3),
            "名称中包含“加鲁鲁兽”"
        );
        assert_eq!(
            name_contains("AD1-025", "ガルルモン", 0),
            "[Garurumon] in name"
        );
    }

    /// The whole-trait, in-text and under-card sentences are each language's own, not a heading
    /// with a bracket after it.
    #[test]
    fn a_trait_an_in_text_token_and_an_under_card_are_sentences() {
        assert_eq!(
            trait_any("BT17-057", &["サイボーグ型", "SoC"], 0),
            "[Cyborg] or [SoC] trait"
        );
        assert_eq!(
            trait_any("BT17-057", &["サイボーグ型", "SoC"], 1),
            "特徴に「サイボーグ型」/「SoC」を持つ"
        );
        assert_eq!(
            trait_any("BT17-057", &["サイボーグ型", "SoC"], 2),
            "擁有「生化型」/「SoC」特徵"
        );
        assert_eq!(
            trait_any("BT17-057", &["サイボーグ型", "SoC"], 3),
            "拥有“改造型”/“SoC”特征"
        );
        assert_eq!(in_text("AD1-001", "オメガモン", 0), "[Omnimon] in text");
        assert_eq!(
            in_text("AD1-001", "オメガモン", 1),
            "「オメガモン」の記述がある"
        );
        assert_eq!(in_text("AD1-001", "オメガモン", 2), "有記載「奧米加獸」");
        assert_eq!(in_text("AD1-001", "オメガモン", 3), "记述有“奥米加兽”");
        assert_eq!(save_in_text(1), "≪セーブ≫の記述がある");
        assert_eq!(save_in_text(0), "＜Save＞ in text");
        assert_eq!(
            under_name("BT9-111", "オウリュウモン", 1),
            "進化元に「オウリュウモン」がある"
        );
        assert_eq!(
            under_name("BT9-111", "オウリュウモン", 2),
            "進化元中有「王龍獸」"
        );
        assert_eq!(
            under_name("BT9-111", "オウリュウモン", 3),
            "进化源中存在“王龙兽”"
        );
        assert_eq!(
            under_name("BT9-111", "オウリュウモン", 0),
            "[Ouryumon] in digivolution cards"
        );
    }

    #[test]
    fn a_counted_slot_puts_the_counter_where_its_language_does() {
        assert_eq!(
            counted(&card_type_words(CardType::Digimon, 0), 5, 0),
            "5 Digimon cards"
        );
        assert_eq!(
            counted(&card_type_words(CardType::Digimon, 1), 5, 1),
            "デジモンカード5枚"
        );
        assert_eq!(counted("數碼寶貝卡", 5, 2), "5張數碼寶貝卡");
        assert_eq!(counted("数码宝贝卡牌", 5, 3), "5张数码宝贝卡牌");
        // BT12-112's ∞ slot is authored as `u8::MAX`; the face prints ∞, not 255.
        assert_eq!(
            counted(&card_type_words(CardType::Digimon, 1), u8::MAX, 1),
            "デジモンカード∞枚"
        );
        assert_eq!(
            counted(&card_type_words(CardType::Digimon, 0), u8::MAX, 0),
            "∞ Digimon cards"
        );
    }

    #[test]
    fn exact_play_cost_wording_names_only_the_required_number_in_each_language() {
        assert_eq!(
            [0, 1, 2, 3].map(|language| play_cost_bound(PlayCostBound::Exactly(12), language)),
            ["play cost 12", "登場コスト12", "登場消耗值12", "登场费用12"].map(str::to_string)
        );
    }

    #[test]
    fn a_play_cost_bound_prints_the_face_form_of_each_language() {
        assert_eq!(
            play_cost_bound(PlayCostBound::AtMost(13), 3),
            "登场费用不高于13"
        );
        assert_eq!(
            play_cost_bound(PlayCostBound::AtLeast(10), 2),
            "登場消耗值10以上"
        );
        assert_eq!(
            play_cost_bound(PlayCostBound::AtLeast(10), 0),
            "play cost 10 or higher"
        );
        assert_eq!(cost(0, 1), "コスト0");
    }
}
