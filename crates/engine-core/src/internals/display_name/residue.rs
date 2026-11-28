//! The display cells the corpus cannot derive — hand-written, one row per key.
//!
//! Three shapes end up here. A NAME FRAGMENT that no card is named (「チェスモン」 is the tail of six
//! card names, never a card), so there is no row to copy four names off. A TRAIT the four
//! `digi_types` lists never pair (a form-cell word, or a 「特徴に「X」を含む」 fragment that is a
//! substring of many traits and the whole of none). And a key whose printings disagree, where the
//! majority vote has nothing to pick between.
//!
//! Every cell is quoted from an official face of that language, named in the comment above the row
//! — `cards::guard` re-reads `storage/cards.jsonl` and fails the row that is nobody's wording, and
//! fails a row no card compares (a dead row is a translation nobody asked for).
//! Cells are `[en, ja, zh-Hant, zh-Hans]`, same as [`super::generated`]. One shape is this table's
//! own: the en cell of a 「特徴に「X」を含む」 fragment is the family the English face ENUMERATES,
//! `/`-joined ("Aqua/Sea Animal"), and `label_wording::trait_fragment` spells it out as the face
//! does — the guard holds each `/`-piece to a face.
//!
//! [`UNPRINTED_SITES`] is the second hand-written list: the referencing sites whose own face
//! prints NO official spelling of the key in that language, so the label falls back to the
//! pool's cell. Each names why, and the guard fails a site that is not here yet prints nothing,
//! and one that is here yet now prints the cell.

pub(super) static RESIDUE: &[(&str, [&str; 4])] = &[
    // BT26-080 special evolution and Succession name on all four official faces.
    (
        "バッカスモン",
        ["Bacchusmon", "バッカスモン", "巴克科斯獸", "巴克科斯兽"],
    ),
    // BT26-086 ordinary evolution circles, read from the retained official images.
    ("神", ["God", "神", "神", "神"]),
    // P-223 special digivolution: the exact name fragment on each official face.
    (
        "巫女モード",
        ["Maid Mode", "巫女モード", "巫女型態", "巫女形态"],
    ),
    // EX13-076's special digivolution line names this attribute as a trait.
    ("フリー", ["Free", "フリー", "自由種", "自由"]),
    // BT26-060's four-language special evolution line names this fragment.
    (
        "クロノモン",
        ["Chronomon", "クロノモン", "柯羅諾獸", "时空兽"],
    ),
    // Official evolution circles: retained four-language card-image evidence.
    ("並", ["Stnd.", "並", "並", "普"]),
    ("超", ["Sup.", "超", "超", "超"]),
    ("極", ["Ult.", "極", "極", "极"]),
    // §2-3-1-3 name fragments: each cell is the corresponding slice of a card that IS named with
    // it.
    // BT13-035 ポーンチェスモン / 兵棋獸 / 兵棋兽 — the tail the six チェスモン share.
    ("チェスモン", ["Chessmon", "チェスモン", "棋獸", "棋兽"]),
    // BT12-030 インペリアルドラモン：ドラゴンモード, head and tail read off the same card.
    (
        "インペリアルドラモン",
        [
            "Imperialdramon",
            "インペリアルドラモン",
            "帝皇龍甲獸",
            "帝皇龙甲兽",
        ],
    ),
    (
        "ドラゴンモード",
        ["Dragon Mode", "ドラゴンモード", "龍型態", "龙形态"],
    ),
    // BT23-059 ジャスティモン：ブリッツアーム / 裁決獸：閃電臂 / 正义兽：电击武装.
    (
        "ジャスティモン",
        ["Justimon", "ジャスティモン", "裁決獸", "正义兽"],
    ),
    // BT13-091 ベルフェモン：レイジモード / 貝爾菲獸：憤怒型態 / 贝尔菲兽：愤怒形态.
    (
        "ベルフェモン",
        ["Belphemon", "ベルフェモン", "貝爾菲獸", "贝尔菲兽"],
    ),
    // Two printings, no majority. The zh-Hant cell is the one that writes the same word the
    // zh-Hans faces all write: BT19-033 多魯路獸 (魯 ↔ 鲁) over BT10-034 多路路獸.
    (
        "ドルルモン",
        ["Dorulumon", "ドルルモン", "多魯路獸", "多鲁路兽"],
    ),
    // Same split, same reading: BT19-047 弩炮獸 (弩炮 ↔ 弩炮兽) over BT10-049 弩機獸.
    (
        "バリスタモン",
        ["Ballistamon", "バリスタモン", "弩炮獸", "弩炮兽"],
    ),
    // Here the two Chinese faces disagree across printings too (BT7-036 風神獸/风神兽 vs BT18-049
    // 和風獸/和风兽), so the cell is what the cards holding this string print in their own effect
    // text: BT18-048 and BT18-054 both write 和風獸 / 和风兽.
    (
        "シューツモン",
        ["Zephyrmon", "シューツモン", "和風獸", "和风兽"],
    ),
    // A FORM-cell word, not a type: `digi_types` never lists it, so the cells come from the
    // requirement line BT18-026 prints — 特徴に「ハイブリッド体」 / [Hybrid] / 擁有「混合體」特徵 /
    // 拥有“混合体”特征.
    (
        "ハイブリッド体",
        ["Hybrid", "ハイブリッド体", "混合體", "混合体"],
    ),
    // 「特徴に「竜」を含む」 (EX3-014, Q3377): a fragment of 竜型, 角竜型, 恐竜型 …, the whole of
    // none. The zh faces write the same one character — 「龍」 / “龙”; the English face
    // enumerates the family, "[Dragon], [saur], or [Ceratopsian]".
    ("竜", ["Dragon/saur/Ceratopsian", "竜", "龍", "龙"]),
    // 「特徴に「水棲」を含む」 (BT24-059 / BT24-074's digivolution line): a fragment of 水棲型,
    // 水棲哺乳類型, 水棲獣人型 … The zh faces write 「水棲」 / “水栖”; the English face reads
    // "[Aqua] or [Sea Animal] in any trait".
    ("水棲", ["Aqua/Sea Animal", "水棲", "水棲", "水栖"]),
    // Seven zh-Hant faces each way (夜之爪 / 夜之鴉). 夜之爪 is what the zh-Hans faces write on all
    // fourteen, and what the English trait says.
    (
        "ナイトクロウ",
        ["Night Claw", "ナイトクロウ", "夜之爪", "夜之爪"],
    ),
    // 「特徴に「鳥」を含む」 (BT13-094, BT21-033 …): a fragment of 鳥型, 鳥人型, ヒナ鳥型 … The zh
    // faces write 「鳥」 / “鸟”; the English face enumerates "[Avian] or [Bird]".
    ("鳥", ["Avian/Bird", "鳥", "鳥", "鸟"]),
    // 「特徴に「獣」を含む」 (BT13-048, BT24-043 …): a fragment of 獣型, 獣人型, 聖獣型, 魔獣型 …
    // The zh faces write 「獸」 / “兽”; the English face enumerates "[Beast], [Animal] or
    // [Sovereign]" and then EXCLUDES "[Sea Animal]" in words — an English-only clause the cell
    // cannot carry (水棲型 holds no 獣, so the Japanese read never needed it).
    ("獣", ["Beast/Animal/Sovereign", "獣", "獸", "兽"]),
    // 「特徴に「鳥」/「妖精」を含む」 (BT18-054): a fragment of 妖精型 and 妖精人型, the whole of
    // neither. The zh faces write 「妖精」 / “妖精”; the English face reads "[Fairy]".
    ("妖精", ["Fairy", "妖精", "妖精", "妖精"]),
];

/// `(card, key, language, why)`: a site whose face prints no official spelling of the key in
/// that language. Three shapes: the face omits the line the engine reads (a DigiXros or
/// digivolution line missing from that language's text), the face writes the name with other
/// punctuation than the card is named with, or the face writes a rendering no card is named with.
/// Read only by the guard: the label itself falls back to the row without consulting this.
#[cfg(test)]
pub(super) static UNPRINTED_SITES: &[(&str, &str, &str, &str)] = &[
    (
        "BT12-025",
        "ラーナモン",
        "zh-Hant",
        "the face writes 「娜娜獸」, a rendering no card is named with (ラーナモン is 拉娜獸)",
    ),
    (
        "BT12-031",
        "インペリアルドラモン：ドラゴンモード",
        "ja",
        "the face writes the colon half-width (「インペリアルドラモン:ドラゴンモード」); the card \
         is named with the full-width one",
    ),
    (
        "BT12-038",
        "恐竜型",
        "zh-Hant",
        "the face keeps the Japanese glyph (「恐竜型」) where the zh-Hant type cell writes 恐龍型",
    ),
    (
        "BT15-060",
        "アグモン",
        "zh-Hant",
        "the zh-Hant text omits the DigiXros line",
    ),
    (
        "BT15-060",
        "ガブモン",
        "zh-Hant",
        "the zh-Hant text omits the DigiXros line",
    ),
    (
        "BT19-064",
        "ジャスティモン：クリティカルアーム",
        "zh-Hant",
        "the face writes 「裁決獸：臨界臂」, a rendering no card is named with (BT23-059 writes \
         裁決獸：致命臂)",
    ),
    (
        "BT22-080",
        "イーター（原種形態）",
        "zh-Hans",
        "the face writes full-width parentheses (“侵食者（原种型态）”); the card is named with \
         half-width ones",
    ),
    (
        "BT23-059",
        "ジャスティモン：クリティカルアーム",
        "zh-Hant",
        "the face writes the colon full-width (「裁決獸：致命臂」); the card is named with the \
         half-width one",
    ),
    (
        "BT11-102",
        "昆虫型",
        "en",
        "the face writes 「[Insect]」 for the 特徴に「昆虫型」を含む read, a fragment of the type \
         cell Insectoid and the whole of no cell",
    ),
    (
        "BT25-039",
        "TS",
        "zh-Hans",
        "the zh-Hans text omits the digivolution requirement line",
    ),
    (
        "EX7-050",
        "ヤーモン",
        "ja",
        "the face writes 「ヤ―モン」 with a horizontal bar (U+2015) for the long vowel mark",
    ),
    (
        "ST19-10",
        "パペット型",
        "zh-Hans",
        "the zh-Hans text omits the DigiXros line",
    ),
];
