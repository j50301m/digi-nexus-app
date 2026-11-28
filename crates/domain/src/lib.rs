//! Language-neutral and localized card types shared across the parity backend.
//!
//! A card is modeled in two layers:
//! - language-neutral attributes (one per physical card): [`CardCore`]
//! - per-language localized text: [`CardLocalization`]
//!
//! The crawler produces a [`ParsedCard`] (core + a single language's
//! localization), which the sync layer splits into the `cards` and
//! `card_localizations` tables.

use serde::{Deserialize, Serialize};

pub mod card_text_notes;

/// BCP-47 language codes for the sources we support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    /// English — `en` (world.digimoncard.com)
    En,
    /// Japanese — `ja` (digimoncard.com) —
    Ja,
    /// Traditional Chinese — `zh-Hant` (hk.digimoncard.com) —
    ZhHant,
    /// Simplified Chinese — `zh-Hans` (digimoncard.cn JSON API) —
    ZhHans,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Ja => "ja",
            Language::ZhHant => "zh-Hant",
            Language::ZhHans => "zh-Hans",
        }
    }
}

/// The seven card colors. `all` on the source expands into every color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Red,
    Blue,
    Yellow,
    Green,
    Black,
    Purple,
    White,
}

impl Color {
    pub const ALL: [Color; 7] = [
        Color::Red,
        Color::Blue,
        Color::Yellow,
        Color::Green,
        Color::Black,
        Color::Purple,
        Color::White,
    ];

    /// Parse the source's `cardColor_<x>` suffix (e.g. `red`).
    pub fn from_suffix(s: &str) -> Option<Color> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "red" => Color::Red,
            "blue" => Color::Blue,
            "yellow" => Color::Yellow,
            "green" => Color::Green,
            "black" => Color::Black,
            "purple" => Color::Purple,
            "white" => Color::White,
            _ => return None,
        })
    }

    /// Parse a Chinese color name (e.g. `红`), as used by the zh-Hans API.
    pub fn from_zh(s: &str) -> Option<Color> {
        Some(match s.trim() {
            "红" | "紅" => Color::Red,
            "蓝" | "藍" => Color::Blue,
            "黄" | "黃" => Color::Yellow,
            "绿" | "綠" => Color::Green,
            "黑" => Color::Black,
            "紫" => Color::Purple,
            "白" => Color::White,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Color::Red => "red",
            Color::Blue => "blue",
            Color::Yellow => "yellow",
            Color::Green => "green",
            Color::Black => "black",
            Color::Purple => "purple",
            Color::White => "white",
        }
    }
}

/// Top-level card category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardType {
    Digimon,
    Option,
    Tamer,
    DigiEgg,
}

impl CardType {
    /// Map the source's `cardType` text across languages (e.g. "Digi-Egg",
    /// "デジタマ", "數碼蛋"). Composite types like "デジモン/オプション" take the
    /// first segment.
    pub fn from_source(s: &str) -> Option<CardType> {
        let first = s.split('/').next().unwrap_or(s).trim();
        // English (case/space/hyphen-insensitive).
        let ascii = first.to_ascii_lowercase().replace(['-', ' '], "");
        let by_ascii = match ascii.as_str() {
            "digimon" => Some(CardType::Digimon),
            "option" => Some(CardType::Option),
            "tamer" => Some(CardType::Tamer),
            "digiegg" => Some(CardType::DigiEgg),
            _ => None,
        };
        by_ascii.or_else(|| {
            // Japanese / Traditional Chinese / Simplified Chinese.
            Some(match first {
                "デジモン" | "數碼寶貝" | "数码宝贝" => CardType::Digimon,
                "オプション" | "行動" | "选项" => CardType::Option,
                "テイマー" | "馴獸師" | "驯兽师" => CardType::Tamer,
                "デジタマ" | "數碼蛋" | "数码蛋" => CardType::DigiEgg,
                _ => return None,
            })
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CardType::Digimon => "digimon",
            CardType::Option => "option",
            CardType::Tamer => "tamer",
            CardType::DigiEgg => "digi-egg",
        }
    }
}

/// One digivolution requirement line (e.g. "Lv.3 from a Red card for 3").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigivolveRequirement {
    pub colors: Vec<Color>,
    pub level: Option<i32>,
    /// `None` means the cell carried no readable number. Zero is a legal digivolve cost, so a
    /// missing number must not collapse into one: a blank cost cell on `ST20-11_P1` read as `0`
    /// looked like an ordinary free digivolution and four specs diagnosed the symptom wrongly
    /// because of it.
    pub cost: Option<i32>,
}

/// Language-neutral attributes of a card. Identity is `card_number`; the same
/// values hold across every language and every alt-art print.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardCore {
    /// Printed number, e.g. `BT18-001`.
    pub card_number: String,
    pub colors: Vec<Color>,
    pub card_type: CardType,
    pub level: Option<i32>,
    pub dp: Option<i32>,
    pub play_cost: Option<i32>,
    pub attribute: Option<String>,
    pub form: Option<String>,
    pub digivolve_requirements: Vec<DigivolveRequirement>,
}

/// Per-language, per-art localized text for a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardLocalization {
    pub language: String,
    /// Alt-art index **within this language**; `0` for the base print.
    pub parallel_id: i32,
    pub name: String,
    pub effect: Option<String>,
    pub inherited_effect: Option<String>,
    pub security_effect: Option<String>,
    /// Creature traits / types (e.g. "Flame"), localized.
    pub digi_types: Vec<String>,
    /// Rarity is per-print (alt-arts can differ), not language-specific.
    pub rarity: Option<String>,
    /// Local relative path of the downloaded image, filled by the sync layer.
    pub image_path: Option<String>,
    /// Source page URL this card was parsed from (for auditing / re-fetch).
    pub source_url: Option<String>,
}

/// Which printed face of a card number a crawled page shows.
///
/// The official site publishes several faces per number and tags the later ones (`Alternative
/// Art` / `パラレル` / 異圖卡) with a `_Pn` suffix on the element id. Reading that suffix has
/// THREE outcomes, and [`Unknown`](Self::Unknown) must stay distinct from
/// [`Unmarked`](Self::Unmarked): folding "I could not tell" into "this is the unmarked face"
/// hands every face write access the day the site changes its markup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrintIdentity {
    /// The attribute carrying the suffix was absent or blank — the face is unidentifiable.
    Unknown,
    /// The attribute was present and carried no `_Pn` — the face the site does not tag.
    Unmarked,
    /// The site tags this face; `n` is the printed suffix number.
    Tagged(i32),
}

impl PrintIdentity {
    /// May this face write the card's language-neutral columns? Only the unmarked one may;
    /// an unidentifiable face counts as tagged.
    pub fn defines_the_card(self) -> bool {
        matches!(self, PrintIdentity::Unmarked)
    }

    /// Index for the `(card_number, language, parallel_id)` localization key. That key answers
    /// "which artwork", NOT "may this face define the card" — conflating the two is the defect
    /// this enum exists to undo, so an unidentifiable face still keys as `0`.
    pub fn parallel_index(self) -> i32 {
        match self {
            PrintIdentity::Tagged(n) => n,
            PrintIdentity::Unknown | PrintIdentity::Unmarked => 0,
        }
    }

    /// Short label for the disagreement report and crawl logs.
    pub fn label(self) -> String {
        match self {
            PrintIdentity::Unknown => "unidentifiable face".to_string(),
            PrintIdentity::Unmarked => "unmarked face".to_string(),
            PrintIdentity::Tagged(n) => format!("tagged face _P{n}"),
        }
    }
}

/// What the crawler emits per print: neutral core + one language's text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedCard {
    pub core: CardCore,
    pub localization: CardLocalization,
    /// Which face of `core.card_number` this is — the write gate for the neutral columns.
    pub print: PrintIdentity,
    /// The site's own `Errata Card` link in THIS face's `Notes` cell.
    ///
    /// Crawl-time only: it never reaches a column or the dump. It exists to annotate the
    /// disagreement report, where it answers the one question the report cannot otherwise
    /// settle — whether the faces differ because the newer printing carries a correction the
    /// older page never got, which is the only cause that makes the tagged face the right one.
    pub errata_marked: bool,
    /// Original `img src` (relative), resolved to an absolute URL by the fetcher.
    pub image_src: Option<String>,
}
