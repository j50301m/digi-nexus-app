//! What the engine knows about a card's TEXT.
//!
//! §A7 asks "does this card have [X] in its text", and Q6379 / Q5822 answer it across a card's
//! name, traits, effect, inherited box, (Rule) clause and security text — everything printed on it.
//! The engine has no card-text field, so every token a card pool actually references gets a
//! predicate here: a name-contains check (the cards that print their own name), UNION a
//! hand-maintained list of the card NUMBERS whose text names the token without carrying it in the
//! name.
//!
//! Residence rule — mechanical, so nobody has to remember a judgement call:
//!
//! > A predicate that carries a card-number allowlist lives here.
//! > Has a `printed_number_is_any` allowlist → here. Has not → not here.
//!
//! That is why `prints_save` / `name_is` / `name_contains` stay in `card_def`: they read a real
//! field. The Save family reads the printed keyword flag through the same
//! field read through the field top that [`top_has`] owns.
//!
//! Unlike a level or a name, whether a card has a given text is the SAME answer in every zone —
//! nothing a reveal, a board state or a modifier does changes what is printed on it. So these read
//! any [`CardFacts`] carrier and never need the reveal-aware reader.
//!
//! The allowlists stay hand-written even though `storage/cards.jsonl` holds the very text that
//! would generate them; ADR-0003 in docs/architecture.md records why. What keeps them honest is the audit in this
//! file's tests: a card whose printed text contains the token MUST be accepted by its family's
//! predicate. Ten cards across implemented sets were silently absent the first time it ran.

use crate::card_def::RawCardFacts as _;
use crate::*;

// Each query declares the tokens audited against the official card text.
macro_rules! text_families {
    (
        requirements { $( [$token:literal => $variant:ident] $(#[$meta:meta])* pub fn $name:ident($def:ident: &impl CardFacts) -> bool $body:block )* }
        queries {

 $( [$($other_token:literal),+ => $other_variant:ident] $(#[$other_meta:meta])* pub fn $other:ident($other_def:ident: &impl CardFacts) -> bool $other_body:block )* }
        keywords { $( [$icon:literal => $keyword:ident] pub fn $keyword_fn:ident($keyword_def:ident: &impl CardFacts) -> bool $keyword_body:block )* }
    ) => {
        $($(#[$meta])* pub(in crate::internals) fn $name($def: &impl CardFacts) -> bool $body)*
        $($(#[$other_meta])* pub(in crate::internals) fn $other($other_def: &impl CardFacts) -> bool $other_body)*

        $(pub(in crate::internals) fn $keyword_fn($keyword_def: &impl CardFacts) -> bool $keyword_body)*

        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        pub enum TextFamily {
            $($variant,)*
            $($other_variant,)*
            $($keyword,)*
        }

        impl TextFamily {
            pub(in crate::internals) const ALL: &'static [Self] = &[$(Self::$variant,)* $(Self::$other_variant,)* $(Self::$keyword,)*];

            pub(in crate::internals) const fn tokens(self) -> &'static [&'static str] {
                match self {
                    $(Self::$variant => &[$token],)*
                    $(Self::$other_variant => &[$($other_token),+],)*
                    $(Self::$keyword => &[$icon],)*
                }
            }

            pub(in crate::internals) fn matches(self, card: &impl CardFacts) -> bool {
                match self {
                    $(Self::$variant => $name(card),)*
                    $(Self::$other_variant => $other(card),)*
                    $(Self::$keyword => $keyword_fn(card),)*
                }
            }
        }

        #[cfg(test)]
        pub(crate) const FAMILIES: &[Family] = &[
            $((stringify!($name), &[$token], $name),)*
            $((stringify!($other), &[$($other_token),+], $other),)*
        ];


        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum TextToken {
            $($variant),*
        }

        impl TextToken {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $token),* }
            }

            pub(in crate::internals) fn matches(self, def: &impl CardFacts) -> bool {
                match self { $(Self::$variant => $name(def)),* }
            }
        }

        pub(in crate::internals) fn has_in_text(token: TextToken, def: &impl CardFacts) -> bool {
            token.matches(def)
        }

    };
}

text_families! {
requirements {
["ウィッチェルニー" => Witchelny]
pub fn has_witchelny_in_text(def: &impl CardFacts) -> bool {
    if def.has_base_trait("ウィッチェルニー") {
        return true; // carries the [Witchelny] trait — the trait line prints the token
    }
    def.printed_number_is_any(&[
        "EX13-004",
        "EX13-025",
        "EX13-029",
        "EX13-033",
        "EX13-034",
        "EX13-037",
        "BT18-030", // Candlemon (effect + inherited reference [Witchelny])
        "BT18-098", // Dragon's Roar
        "BT19-029", // Tapirmon (inherited)
        "BT23-035", // Dynasmon
        "AD1-017",  // Dynasmon
    ])
}
["ハックモン" => Huckmon]
pub fn has_huckmon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("ハックモン") || def.printed_number_is_any(&[
        "BT10-085",
        "BT13-009",
        "BT13-013",
        "BT20-008",
        "BT20-057",
        "BT20-059",
        "BT23-006",
        "BT23-013",
        "BT23-057",
        "BT23-076",
        "BT23-099",
        "BT24-071",
        "BT25-070",
        "BT6-009",
        "BT6-082",
        "BT6-084",
        "BT6-093",
        "BT7-082",
        "BT7-083",
        "EX13-009",
        "EX13-011",
        "EX13-012",
        "EX13-014",
        "EX13-061",
        "EX13-065",
        "EX13-066",
        "EX13-075",
        "ST12-04",
        "ST12-06",
        "ST12-11",
        "ST12-12",
        "ST12-13",
        "ST12-14",
        "ST12-15",
        "ST12-16",
    ])
}
["クロノモン" => Chronomon]
pub fn has_chronomon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("クロノモン") || def.printed_number_is_any(&[
        "BT26-001", "BT26-009", "BT26-011", "BT26-015", "BT26-016", "BT26-060",
        "BT26-073", "BT26-078", "BT26-085", "BT26-096",
    ])
}
["パルスモン" => Pulsemon]
/// THE shared "[Pulsemon] in its text" predicate (BT16 Pulsemon line). The engine has no
/// card-text field, so the family whose printed text references [Pulsemon] is enumerated by card
/// NUMBER, UNION the actual Pulsemon cards (name-contains — they print their own name in text). A
/// card having [Pulsemon] in its text is the same fact in every zone, so this reads any `CardFacts`.
pub fn has_pulsemon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("パルスモン") {
        return true;
    }
    // BT16 Pulsemon-line cards whose PRINTED text references [Pulsemon] but whose NAME does not
    // (so name-contains alone would whiff): the sec-count Digimon line + the two non-Digimon members
    // (086 Hacker Judge / 100 Thunderflame Crusher) that also read "[Pulsemon] in its text".
    def.printed_number_is_any(&[
        "P-087",
        "LM-024",
        "P-116",
        "P-147",
        "P-150",
        "BT16-023", // Divemon
        "BT16-034", // Tempomon
        "BT16-043", // Runnermon
        "BT16-044", // Pistmon
        "BT16-047", // Achillesmon
        "BT16-055", // Namakemon
        "BT16-059", // Shootmon
        "BT16-074", // Climbmon
        "BT16-080", // Shroudmon
        "BT16-086", // Hacker Judge
        "BT16-100", // Thunderflame Crusher
        // BT17: the Pulsemon-line members whose PRINTED text references [Pulsemon] but
        // whose NAME does not (BT17-030 Pulsemon is caught by name-contains above).
        "BT17-034", // Bulkmon
        "BT17-036", // Boutmon
        "BT17-040", // Kazuchimon
        "BT17-069", // Fenriloogamon
        "BT17-086", // Leon Alexander
        "BT17-098", // Hacker Pride
        "BT17-101", // Fenriloogamon: Takemikazuchi
        // BT20: the Pulsemon-line members whose PRINTED text references [Pulsemon] but
        // whose NAME does not (BT20-029 Pulsemon is caught by name-contains above). EXCLUDES
        // BT20-080 Fenriloogamon (prints only [SEEKERS]/[SoC], never [Pulsemon] — the [SEEKERS]
        // trait is a separate `base_traits` family, NOT this text predicate).
        "BT20-003", // Bibimon (inherited: "Tamers with [Pulsemon] in its text …")
        "BT20-032", // Bulkmon ("[Digivolve] [Pulsemon] or …")
        "BT20-034", // Boutmon ("Lv.4 w/[Pulsemon] in text …")
        "BT20-035", // Kazuchimon ("Lv.5 w/[Pulsemon] in text …")
        "BT20-081", // Fenriloogamon: Takemikazuchi ACE ("yellow Lv.6 w/[Pulsemon] in text")
        "BT20-089", // Code Cracker Fang & Hacker Judge ("Digimon with [Pulsemon] in its text …")
        // Found by this file's audit, absent since BT10 was built.
        "BT10-100", // Impulse Memory Boost! ("play 1 [Pulsemon] from your hand …")
        "BT10-101", // Lónkhē Adistakto ("While you have a [Pulsemon] or a Digimon with …")
    ])
}
["ガンマモン" => Gammamon]
pub fn has_gammamon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ガンマモン") {
        return true; // Gammamon / BetelGammamon / GulusGammamon (and any aliased member)
    }
    def.printed_number_is_any(&[
        "P-240",
        "P-062",
        "P-088",
        "LM-001",
        "LM-017",
        "LM-019",
        "P-116",
        "BT8-086",  // Hiro Amanokawa
        "BT10-011", // Canoweissmon
        "BT10-094", // Breaclaw
        "BT15-039", // Bombermon
        "BT16-062", // Zanmetsumon
        "BT21-002", // Gurimon (inherited: "if this has [Gammamon] in its text or [Hero]")
        "BT21-022", // Canoweissmon
        "BT21-028", // Siriusmon
        "BT21-077", // Regulusmon
        "BT21-080", // Hiro Amanokawa
        "BT21-090", // The Strongest of Brothers
        "EX10-053", // Regulusmon (audit: missed when EX10 was built)
        "EX12-014", // Canoweissmon
        "EX12-018", // Siriusmon
        "EX12-066", // Hiro Amanokawa
        "EX12-077", // Proximamon
        "AD1-007",  // Siriusmon (special-digivolve line "w/[Gammamon] in text")
    ])
}
["ジェリーモン" => Jellymon]
/// (EX12) THE shared "[Jellymon] in its text" predicate — name-contains "Jellymon"
/// (Jellymon / TeslaJellymon) UNION the text-only members (verified by scanning
/// `storage/cards.jsonl` across implemented sets). Reads any `CardFacts` (the same fact in
/// every zone). Mirror of [`has_gammamon_in_text`].
pub fn has_jellymon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ジェリーモン") {
        return true;
    }
    def.printed_number_is_any(&[
        "P-064",
        "P-089",
        "LM-004",
        "LM-005",
        "BT9-086",  // Kiyoshiro Higashimitarai
        "BT9-096",  // Startling Thunder
        "BT13-028", // Thetismon
        "EX12-030", // Thetismon
        "EX12-033", // Amphimon
        "EX12-067", // Kiyoshiro Higashimitarai
    ])
}
["アンゴラモン" => Angoramon]
/// (EX12) THE shared "[Angoramon] in its text" predicate — name-contains "Angoramon"
/// (Angoramon / SymbareAngoramon) UNION the text-only members (verified by scanning
/// `storage/cards.jsonl` across implemented sets). Mirror of [`has_gammamon_in_text`].
pub fn has_angoramon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("アンゴラモン") {
        return true;
    }
    def.printed_number_is_any(&[
        "P-063",
        "P-090",
        "LM-009",
        "LM-012",
        "LM-013",
        "BT10-091", // Ruli Tsukiyono
        "BT10-102", // Pyon Dump
        "BT13-055", // Lamortmon
        "EX12-051", // Lamortmon
        "EX12-052", // Diarbbitmon
        "EX12-068", // Ruli Tsukiyono
    ])
}
["ゴクウモン" => Gokuumon]
/// (EX12) THE shared "[Gokuumon] in its text" predicate — name-contains "Gokuumon"
/// (Gokuumon BT12-039/EX6-023/EX12-015 + SeitenGokuumon EX12-048) UNION the text-only members
/// (verified by scanning `storage/cards.jsonl` across implemented sets — the EX6 Journey-West
/// crew reference [Gokuumon] in their DigiXros/effect text WITHOUT the [SW] trait, which is why
/// the NEW-10 `XrosMaterialSpec.is` OR-shape can't be reduced to `any_traits: ["SW"]`). Mirror
/// of [`has_gammamon_in_text`]. (EX12-071 Saneiketsu Invitation does NOT reference [Gokuumon].)
pub fn has_gokuumon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ゴクウモン") {
        return true;
    }
    def.printed_number_is_any(&[
        "EX6-024",  // Sagomon
        "EX6-025",  // Sanzomon
        "EX6-026",  // Cho-Hakkaimon
        "EX6-031",  // Shakamon
        "EX12-029", // Sagomon
        "EX12-045", // Sanzomon
        "EX12-056", // Cho-Hakkaimon
    ])
}
["マキナモン" => Maquinamon]
/// Printed mentions outside the name are enumerated (§4-23-1).
pub fn has_maquinamon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("マキナモン") {
        return true; // EX11-027 Maquinamon / EX11-073 ExMaquinamon (and any aliased member)
    }
    def.printed_number_is_any(&[
        "P-237",
        "EX11-006", // Flickmon (inherited: "linked with [Maquinamon] … [Maquinamon] in its text")
        "EX11-029", // Turbomon ([Maquinamon] link / digivolve)
        "EX11-033", // Maneuvermon ("[Maquinamon] in text" digivolve + play [Maquinamon])
        "EX11-036", // Dalphomon ("[Maquinamon] in its text" digivolve + Assembly)
        "EX11-040", // Mulemon (link [Maquinamon])
        "EX11-042", // MockingBirdmon ("[Maquinamon] in text" digivolve + play [Maquinamon])
        "EX11-045", // Metatromon ("[Maquinamon] in text" digivolve + Assembly)
        "EX11-070", // Unchained ("[Maquinamon] in its text" inherited / Mind Link)
    ])
}
["オメガモン" => Omnimon]
pub fn has_omnimon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("オメガモン") {
        return true; // Omnimon / Zwart / Alter-S / Merciful Mode … (and any aliased member)
    }
    def.printed_number_is_any(&[
        "P-072",
        "P-073",
        "BT5-001",  // Koromon
        "BT5-002",  // Tsunomon
        "BT5-007",  // Agumon
        "BT5-010",  // Greymon
        "BT5-015",  // MetalGreymon: Alterous Mode
        "BT5-020",  // Gabumon
        "BT5-024",  // Garurumon
        "BT5-029",  // WereGarurumon: Sagittarius Mode
        "BT5-092",  // Nokia Shiramine
        "BT5-093",  // Tai Kamiya & Matt Ishida
        "BT5-095",  // Transcendent Sword
        "BT5-096",  // Supreme Cannon
        "BT5-110",  // All Delete
        "BT9-008",  // Agumon (X Antibody)
        "BT9-012",  // Greymon (X Antibody)
        "BT9-020",  // Gabumon (X Antibody)
        "BT9-024",  // Garurumon (X Antibody)
        "BT11-062", // Agumon (X Antibody)
        "BT11-064", // Greymon (X Antibody)
        "BT11-069", // MetalGreymon (X Antibody)
        "BT12-059", // Agumon
        "BT12-062", // Greymon
        "BT12-068", // MetalGreymon
        "BT12-095", // Tai Kamiya
        "BT13-019", // Gankoomon
        "BT14-007", // Agumon
        "BT14-012", // Greymon
        "BT15-060", // Omekamon
        "BT17-007", // Agumon
        "BT17-015", // WarGreymon
        "BT17-027", // MetalGarurumon
        "BT17-081", // Tai Kamiya & Matt Ishida
        "BT17-095", // Miraculous Mega Knight
        "BT20-083", // Omekamon
        "BT20-100", // The Last Guardian
        "BT22-008", // Agumon
        "BT22-013", // WarGreymon
        "BT22-017", // Gabumon
        "BT22-026", // MetalGarurumon
        "BT22-084", // Nokia Shiramine
        "EX4-038",  // Agumon
        "EX4-039",  // Gabumon
        "EX4-049",  // CresGarurumon
        "EX4-051",  // BlitzGreymon
        "EX5-015",  // Gabumon (X Antibody)
        "EX5-018",  // Garurumon (X Antibody)
        "EX5-023",  // WereGarurumon (X Antibody)
        "EX9-013",  // BlitzGreymon ACE
        "EX9-020",  // CresGarurumon ACE
        "EX9-066",  // Tai Kamiya & Matt Ishida
        "EX11-053", // Omekamon
        "EX11-071", // Cool Boy
        "EX12-017", // WarGreymon
        "AD1-001",  // Greymon
        "AD1-004",  // WarGreymon
        "AD1-009",  // BlitzGreymon
        "AD1-010",  // Garurumon
        "AD1-012",  // CresGarurumon
        "AD1-014",  // MetalGarurumon
    ])
}
["ナイトモン" => Knightmon]
pub fn has_knightmon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ナイトモン") {
        return true; // Knightmon / DarkKnightmon / LordKnightmon … (and any aliased member)
    }
    def.printed_number_is_any(&[
        "P-154",
        "EX13-048",
        "EX13-052",
        "EX13-074",
        "BT7-057",  // Monitamon
        "BT7-059",  // DeadlyAxemon
        "BT10-058", // Monitamon
        "BT10-092", // Nene Amano
        "BT10-104", // Immortal Ruler
        "BT12-111", // DarknessBagramon
        "BT18-058", // Kotemon
        "BT18-062", // Gladimon
        "BT18-099", // Fist of Athena
        "BT19-055", // Monitamon
        "BT22-090", // Rie Kishibe
        "EX4-021",  // GreyKnightsmon (DNA line references [Knightmon])
        "EX4-042",  // DarkMaildramon
        "EX10-027", // DeadlyAxemon
        "EX10-059", // DarknessBagramon
    ])
}
["三銃士" => ThreeMusketeers]
/// Printed mentions outside the base trait are enumerated (§4-23-1).
pub fn has_three_musketeers_in_text(def: &impl CardFacts) -> bool {
    if def.has_base_trait("三銃士") {
        return true; // carries the [Three Musketeers] trait — the trait line prints the token
    }
    def.printed_number_is_any(&[
        "P-212",
        "P-180",
        "BT6-060",  // Deputymon
        "BT6-068",  // Impmon
        "BT6-095",  // Happy Bullet Showering
        "BT6-105",  // Gewalt Schwärmer
        "BT6-109",  // Fly Bullet
        "BT7-015",  // AvengeKidmon
        "BT18-093", // Violet Inboots
        "BT21-054", // Shotmon
        "BT21-071", // Scopemon
        "BT21-074", // Satellamon
        "BT24-088", // Asuna Shiroki
        "BT25-005", // Pagumon (its inherited box prints the token)
        "BT25-078", // Gazimon
        "BT25-082", // BlackGatomon
        "BT25-083", // LadyDevimon
        "BT25-092", // Asuna Shiroki
        // EX7 non-carriers that reference [Three Musketeers] in text (carriers
        // EX7-013/048/059/066/070/071/073 ride the trait check above).
        "EX7-005", // Kapurimon (inherited box references [Three Musketeers] — a Lv.2 in-text source)
        "EX7-008", // ToyAgumon (red)
        "EX7-010", // Deputymon
        "EX7-011", // Megadramon
        "EX7-040", // ToyAgumon (black)
        "EX7-043", // Tankmon
        "EX7-044", // Gigadramon
        "EX7-051", // Sparrowmon
    ])
}
["ダークマスターズ" => DarkMasters]
/// Printed mentions outside the name are enumerated (§4-23-1).
pub fn has_dark_masters_in_text(def: &impl CardFacts) -> bool {
    if def.has_base_trait("ダークマスターズ") {
        return true;
    }
    def.printed_number_is_any(&[
        "P-216",
        "BT15-027", // Scorpiomon
        "BT15-050", // Cherrymon
        "BT15-062", // Gigadramon
        "BT15-072", // Vilemon
        "BT15-077", // LadyDevimon
        "BT15-102", // Spiral Mountain
        "BT17-068", // Mephistomon
        "BT17-070", // Gulfmon
        "EX10-061", // Apocalymon
    ])
}
["ヴァンデモン" => Myotismon]
/// Printed mentions outside the name are enumerated (§4-23-1).
pub fn has_myotismon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("ヴァンデモン")
        || def.printed_number_is_any(&[
            "P-239",
            "BT16-089", // Arukenimon & Mummymon
            "BT8-093",  // Yukio Oikawa
            "EX10-065", // Yukio Oikawa
            // Found by the audit the moment the family stopped hiding behind a Tamer gate.
            // Its old list only had to cover Tamers, so every Digimon and Option that names
            // [Myotismon] was absent — invisible while the only caller filtered them out
            // anyway, and wrong the instant a second caller asked the same question.
            "BT3-086",  // Arukenimon
            "BT3-087",  // Mummymon
            "BT15-070", // DemiDevimon
            "BT15-098", // Mist Barrier
            "BT15-099", // Venom Infusion
            "BT16-072", // Arukenimon
            "BT16-073", // Mummymon
            "EX1-056",  // DemiDevimon
            "EX1-070",  // Fight for Your Pride!
            "EX8-064",  // Boltboutamon
            "EX10-047", // Arukenimon
            "EX10-051", // Mummymon
        ])
}
}
queries {
["マメモン" => Mamemon]
pub fn has_mamemon_in_text(def:&impl CardFacts)->bool{def.name_contains("マメモン")||def.printed_number_is_any(&["BT13-074","BT8-061","BT8-065","BT8-068","BT8-106","EX12-041","EX9-018","P-141","EX13-046","EX13-053","EX13-059","EX13-063","P-246"])}
["ドゥフトモン" => Leopardmon]
pub fn has_leopardmon_in_text(def:&impl CardFacts)->bool{def.name_contains("ドゥフトモン")||def.printed_number_is_any(&["BT13-058","BT13-107","EX5-043","EX13-038","EX13-043"])}
["デュナスモン" => Dynasmon]
pub fn has_dynasmon_in_text(def:&impl CardFacts)->bool{def.name_contains("デュナスモン")||def.printed_number_is_any(&["BT19-042","EX13-025","EX13-029"])}
["エグザモン" => Examon]
pub fn has_examon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("エグザモン") || def.printed_number_is_any(&[
        "BT20-002",
        "BT20-007",
        "BT20-023",
        "BT20-025",
        "BT20-027",
        "BT20-040",
        "BT20-042",
        "BT20-044",
        "BT20-093",
        "BT21-052",
        "EX3-001",
        "EX3-018",
        "EX3-020",
        "EX3-024",
        "EX3-037",
        "EX3-039",
        "EX3-041",
        "EX3-044",
        "EX3-070",
        "EX13-005",
        "EX13-008",
        "EX13-018",
        "EX13-021",
        "EX13-024",
        "EX13-039",
        "EX13-041",
        "EX13-044",
        "EX13-045",
    ])
}
["ギルモン" => Guilmon]
pub fn has_guilmon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("ギルモン") || def.printed_number_is_any(&[
        "AD1-003",
        "BT12-089",
        "BT17-080",
        "BT17-096",
        "BT21-064",
        "BT21-068",
        "BT21-079",
        "BT21-089",
        "BT21-100",
        "BT9-009",
        "EX2-001",
        "EX2-012",
        "EX2-045",
        "EX3-057",
        "EX3-062",
        "EX3-072",
        "EX4-008",
        "EX8-009",
        "EX8-012",
        "LM-026",
        "EX13-013",
        "EX13-015",
        "EX13-068",
    ])
}
["シスタモン" => Sistermon]
pub fn has_sistermon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("シスタモン") || def.printed_number_is_any(&[
        "BT10-016",
        "BT10-068",
        "BT13-009",
        "BT13-013",
        "BT13-016",
        "BT13-017",
        "BT13-019",
        "BT20-008",
        "BT20-013",
        "BT20-019",
        "BT20-057",
        "BT20-059",
        "BT20-084",
        "BT23-006",
        "BT23-013",
        "BT23-057",
        "BT23-077",
        "BT23-099",
        "BT6-009",
        "BT6-011",
        "BT6-015",
        "BT6-016",
        "BT6-082",
        "BT6-093",
        "BT7-009",
        "BT7-082",
        "BT7-083",
        "EX13-009",
        "EX13-065",
        "EX13-066",
        "ST12-04",
        "ST12-08",
        "ST12-10",
        "ST12-11",
        "ST12-13",
        "ST12-15",
        "ST12-16",
    ])
}
["シードラモン" => Seadramon]
pub fn has_seadramon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("シードラモン") || def.printed_number_is_any(&[
        "BT11-098", "EX3-026", "EX8-029", "P-214",
    ])
}
["ベルフェモン" => Belphemon]
pub fn has_belphemon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("ベルフェモン") || def.printed_number_is_any(&[
        "BT13-084", "BT13-103", "BT13-109", "BT23-097", "EX10-066", "P-201",
    ])
}
["ギズモン" => Gizmon]
pub fn has_gizmon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("ギズモン") || def.printed_number_is_any(&["BT13-103", "P-201"])
}
["リリスモン" => Lilithmon]
/// (EX7, EX7-052 Tsukaimon) THE shared "[Lilithmon] in its text" predicate. The engine has
/// no card-text field, so the family whose printed text references [Lilithmon] is enumerated by card
/// NUMBER, UNION a name-contains check (the actual "Lilithmon"-named cards print their own name in
/// text, including "Lilithmon (X Antibody)" — name-contains "Lilithmon"). Allowlist generated
/// 2026-07-09 by scanning `storage/cards.jsonl` for the literal "[Lilithmon]" across the EN
/// effect / inherited / security fields: only EX6-070 (Phantom Pain) and EX7-052 (Tsukaimon itself)
/// reference [Lilithmon] in text WITHOUT carrying the name (the named cards BT3-091 / BT11-087 /
/// EX6-057 / EX10-058 / EX7-061 are caught by name-contains). A card having [Lilithmon] in its text
/// is the same fact in every zone, so this reads any `CardFacts`. Mirror of [`has_pulsemon_in_text`].
pub fn has_lilithmon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("リリスモン") {
        return true; // BT3-091 / BT11-087 / EX6-057 / EX10-058 Lilithmon, EX7-061 Lilithmon (X Antibody)
    }
    def.printed_number_is_any(&[
        "EX6-070", // Phantom Pain (its [Main] references digivolving into [Lilithmon (X Antibody)])
        "EX7-052", // Tsukaimon (its own [On Play] references "[Lilithmon] in its text")
        // Review: the 2026-07-09 scan matched the exact bracket "[Lilithmon]", so it
        // missed this the same way it would have missed EX6-070 had that not been found by
        // hand — both reference [Lilithmon (X Antibody)], which CONTAINS the token (Q6051).
        "EX7-072", // Seventh Fascination ("digivolve into [Lilithmon (X Antibody)]")
    ])
}
["ドラコモン", "エグザモン" => DracomonExamon]
/// Any printed mention of either token qualifies (Q7345/Q7346).
pub fn has_dracomon_examon_in_text(def: &impl CardFacts) -> bool {
    has_examon_in_text(def) || def.name_contains("ドラコモン")
}
["ベムモン" => Vemmon]
/// Printed mentions outside the name are enumerated (§4-23-1).
pub fn has_vemmon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ベムモン") {
        return true; // BT21-056 Vemmon (and any aliased member)
    }
    def.printed_number_is_any(&[
        "P-244",
        "P-094",
        "BT11-065", // Snatchmon
        "BT11-070", // Destromon
        "BT11-105", // Fusionize
        "BT11-111", // Galacticmon
        "BT18-065", // Snatchmon
        "BT18-092", // Zenith
        "BT21-006", // Tsumemon (inherited DP from 4+ [Vemmon] under)
        "BT21-058", // Snatchmon
        "BT21-060", // Destromon
        "BT21-062", // Galacticmon
        "BT21-087", // Zenith
        "BT21-098", // Ragnarok Cannon
        // (EX11): members whose PRINTED text references [Vemmon] (name/effect/Assembly)
        // but whose NAME does not (verified against the official EN text).
        "EX11-046", // Galacticmon ("4 or more [Vemmon] in its digivolution cards" + Assembly)
        "EX11-066", // Xeno ("[Vemmon] in its text" trash cost / "[Vemmon] in their texts" reactor)
    ])
}
["ルーチェモン" => Lucemon]
pub fn has_lucemon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ルーチェモン") {
        return true;
    }
    def.printed_number_is_any(&[
        "BT7-109",  // Dead or Alive
        "BT13-087", // Dynasmon
        "BT13-090", // LordKnightmon
        "BT18-100", // Gospel of the Fallen Angel
        "BT19-094", // Seventh Divine Cruz
        "EX10-004", // Cupimon
        "EX10-071", // Paradise Lost
        "EX11-067", // Dokuson Aruba
        "AD1-017",  // Dynasmon (effect references [Lucemon])
        "AD1-018",  // LordKnightmon (effect references [Lucemon])
    ])
}

["ローヤルベース" => RoyalBase]
/// Printed mentions outside the name are enumerated (§4-23-1).
pub fn has_royal_base_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ローヤルベース") || def.has_base_trait("ローヤルベース") {
        return true; // P-181 "Royal Base" (when implemented) / any aliased member
    }
    def.printed_number_is_any(&[
        "P-230",
        "BT18-004", // Puroromon (inherited references [Royal Base])
        "BT18-044", // FunBeemon
        "BT18-046", // Waspmon
        "BT18-052", // CannonBeemon
        "BT18-056", // TigerVespamon
        "BT19-045", // FunBeemon
        "BT19-048", // ForgeBeemon
        "BT19-052", // Vespamon
        "BT19-053", // QueenBeemon
        "BT19-084", // Winr
        "BT19-096", // Hornet Eraser
        "BT23-038", // FunBeemon
        "BT23-042", // Waspmon
        "BT23-043", // CannonBeemon
        "BT23-045", // TigerVespamon ACE
        "BT23-083", // Fei
        // (EX11): the [Royal Base] members — 003/025/030/031/034 carry the [Royal Base]
        // trait (its trait line prints the token, Q5856); 063 Winr references [Royal Base] in its
        // effect text. Added as EX11 lands (the doc's "add per-set" convention).
        "EX11-003", // Puroromon
        "EX11-025", // FunBeemon
        "EX11-030", // ForgeBeemon
        "EX11-031", // Vespamon
        "EX11-034", // QueenBeemon
        "EX11-063", // Winr
    ])
}
["ネガーモン" => Negamon]
/// (BT25-076 Ghoulmon) THE shared "[Negamon] in its text" predicate (Q6714: "text" =
/// name / traits / effects / inherited / security / (Rule) / digivolve-family requirements).
/// Enumerated by card NUMBER, UNION a name-contains check (EX9-005 is literally NAMED "Negamon").
/// Allowlist generated 2026-07-06 by scanning `storage/cards.jsonl` for the literal "Negamon" across
/// the EN name / traits / effect / inherited / security / digivolve-condition fields. EX9-005 is
/// literally NAMED "Negamon" (caught by the name-contains). The other EX9 members reference
/// "[Negamon]" in their effect text, so they too "have [Negamon] in their text" (Q6714). Reads any
/// `CardFacts` (the same fact in every zone). Mirror of [`has_pulsemon_in_text`].
pub fn has_negamon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ネガーモン") {
        return true; // EX9-005 Negamon / any aliased member
    }
    def.printed_number_is_any(&[
        "BT25-076", // Ghoulmon (its own alt-cost names [Negamon])
        "EX9-046",  // Soundbirdmon
        "EX9-047",  // Eyesmon
        "EX9-048",  // Eyesmon: Scatter Mode
        "EX9-054",  // RareRaremon
        "EX9-055",  // Abbadomon
        "EX9-057",  // Abbadomon Core
    ])
}
["ディアボロモン" => Diaboromon]
/// Q4906: "[Diaboromon] in its text" — the Keramon/Kurisarimon/Infermon/Armageddemon line plus the
/// Tamers and Options that name it. This lived in three card files as three identical copies, which
/// is how the residence guard found it.
pub fn has_diaboromon_in_text(def: &impl CardFacts) -> bool {
    if def.name_contains("ディアボロモン") {
        return true;
    }
    def.printed_number_is_any(&[
        "BT2-062",  // Infermon
        "BT5-067",  // Infermon
        "BT5-085",  // Armageddemon
        "BT5-090",  // Arata Sanada
        "BT5-104",  // Catastrophe Cannon
        "BT17-053", // Keramon
        "BT17-055", // Infermon
        "BT17-060", // Armageddemon
        "BT17-100", // Doomsday Clock
        "BT22-053", // Keramon
        "BT22-057", // Kurisarimon
        "BT22-059", // Infermon
        "BT24-052", // Keramon (X Antibody)
        "EX6-036",  // Keramon
        "EX6-039",  // Kurisarimon
        "EX6-041",  // Infermon
    ])
}
["ブイドラモン" => Veedramon]
/// Printed mentions outside the name are enumerated (§4-23-1).
pub fn has_veedramon_in_text(def: &impl CardFacts) -> bool {
    def.name_contains("ブイドラモン")
        || def.printed_number_is_any(&[
        "EX13-002",
        "EX13-017",
        "EX13-019",
        "EX13-022",
        "EX13-023",
        "EX13-069",
            "P-248",
            "BT11-023", // Veemon
            "BT11-112", // Davis Motomiya
            "ST8-04",   // Veemon
            "BT22-019", // Veemon
            "BT22-085", // Davis Motomiya & Veemon
            "P-012",
        ])
}
}
keywords {
["≪セーブ≫" => Save]
pub fn has_save_in_text(def: &impl CardFacts) -> bool {
    def.prints_save()
}
}
}

/// §2-3-3-4: printed processing-keyword possession excludes processing conditions.
/// Q1289 includes unconditional [When Digivolving] ＜Blitz＞, unlike §4-23 text mentions.
/// Conditional activation, grants to others, state checks and card names do not qualify.
pub fn has_blitz_effect(def: &impl CardFacts) -> bool {
    if def.printed_properties().contains(&Property::Blitz) {
        return true; // a constant printed ＜Blitz＞ (none in the current pool)
    }
    def.printed_number_is_any(&[
        "BT5-017",  // ZeigGreymon
        "BT5-019",  // Shoutmon DX (Q1289: "it also has ＜Blitz＞")
        "BT5-086",  // Omnimon
        "BT6-014",  // Asuramon
        "BT7-016",  // EmperorGreymon
        "BT8-013",  // BetelGammamon
        "BT9-013",  // OmniShoutmon (X Antibody)
        "BT10-014", // PileVolcamon
        "BT10-112", // Jesmon GX ("… Then, ＜Blitz＞")
        "BT11-017", // Marsmon
        "BT14-017", // Dinorexmon
        "BT16-015", // Phoenixmon (X Antibody)
        "BT18-016", // Volcanomon
        "EX1-009",  // WarGreymon
        "EX3-063",  // Imperialdramon: Dragon Mode ("… Then, ＜Blitz＞")
        "EX5-014",  // Apollomon
        "LM-039",   // Valkyrimon
        "ST12-10",  // Jesmon
        "ST13-06",  // RagnaLoardmon
    ])
}

#[cfg(test)]
pub(crate) type Family = (&'static str, &'static [&'static str], fn(&CardDef) -> bool);

#[cfg(test)]
pub(crate) fn without_keyword_annotations(ja: &str) -> String {
    let mut out = String::with_capacity(ja.len());
    let mut rest = ja;
    while let Some(at) = rest.find('≪') {
        let Some(close) = rest.get(at..).and_then(|r| r.find('≫')) else {
            break;
        };
        let end = at + close + '≫'.len_utf8();
        out.push_str(rest.get(..end).unwrap_or_default());
        rest = rest.get(end..).unwrap_or_default();
        // The parenthetical right after a marker is the keyword's annotation, not the card's
        // own text — and anything quoted inside it goes with it. BOTH widths: the oracle folds
        // U+FF08/FF09 to ASCII, the corpus prints them fullwidth.
        for (open, close) in [('（', '）'), ('(', ')')] {
            if let Some(annotation) = rest.strip_prefix(open) {
                if let Some(cl) = annotation.find(close) {
                    rest = annotation.get(cl + close.len_utf8()..).unwrap_or_default();
                }
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The official card dump — committed on purpose (`.gitignore` re-includes it) as the authoring
    /// oracle, and now as this audit's input.
    const DUMP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../storage/cards.jsonl");

    /// An allowlist may hold MORE than a text scan would find — a trait-carrier has the token in its
    /// text without printing it (Q6051/Q6379), and one member is excluded on purpose for printing a
    /// neighbouring token. It may never hold LESS: a card that prints `[X]` and is absent makes the
    /// engine refuse a legal target, silently. That is the direction this checks.
    ///
    /// It calls the REAL predicates. Re-deriving the rule here would reproduce the bug it guards
    /// against — while this spec was being planned, a parallel implementation of the same logic
    /// reported twenty-one gaps where there were ten, having missed two trait clauses.
    #[test]
    fn no_family_is_missing_a_card_that_prints_its_token() {
        let dump = crate::card_source_test_support::printed_corpus_at(std::path::Path::new(DUMP));
        let mut missing: Vec<String> = Vec::new();
        let mut wrongly_listed: Vec<String> = Vec::new();
        let mut examined = 0usize;
        for line in dump.lines() {
            let card: serde_json::Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let Some(number) = card["card_number"].as_str() else {
                continue;
            };
            // Only cards the engine actually has: the dump runs ahead of the implemented sets.
            let Some(def) = crate::cards::card(number) else {
                continue;
            };
            // The Japanese face: a token is the Japanese string the face prints (ADR-0015).
            let ja = &card["localizations"]["ja"];
            let name = ja["name"].as_str().unwrap_or("");
            let text: String = ["effect", "inherited_effect", "security_effect"]
                .iter()
                .filter_map(|f| ja[f].as_str())
                .collect::<Vec<_>>()
                .join(" ");
            // Everything printed on the card that §4-23-1 counts as its text. Traits are joined in
            // because a trait-carrier HAS the token in its text without printing it (Q6051).
            let traits: String = ja["digi_types"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|t| t.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            if !text.is_empty() {
                examined += 1;
            }
            for (fn_name, tokens, pred) in FAMILIES {
                // The bare token, NOT `[token]`: §4-23-1 is a printed-SUBSTRING test, which is why
                // [DarkKnightmon] carries [Knightmon] (Q6051) and a card naming
                // [Lilithmon (X Antibody)] carries [Lilithmon]. Matching the exact bracket read
                // narrower than the rule and hid EX7-072 from this audit entirely.
                let in_text = tokens.iter().any(|t| text.contains(*t));
                let anywhere = in_text
                    || tokens
                        .iter()
                        .any(|t| name.contains(*t) || traits.contains(*t));
                if in_text && !pred(def) {
                    missing.push(format!("  {fn_name}: {number} {name}"));
                }
                // The other direction. An allowlist may legitimately hold more than a text scan
                // finds — but only via one of the three printed routes above. A number accepted
                // while the token appears in NONE of them is a typo or a mis-filed card.
                if pred(def) && !anywhere {
                    wrongly_listed.push(format!("  {fn_name}: {number} {name}"));
                }
            }
        }
        // Without this, every `continue` above is a silent pass: a moved dump, a renamed JSON field
        // or a shape change would examine nothing and report success in 0.00s, which is exactly the
        // "looks load-bearing, is not" failure this whole file exists to prevent.
        assert!(
            examined > 1000,
            "the audit only examined {examined} cards with text — the dump is missing, empty, or \
             its JSON shape changed, so a green result here would mean nothing"
        );
        assert!(
            missing.is_empty(),
            "these cards print their family's token but the allowlist does not accept them \
             — paste the numbers into the matching `matches!` arm:\n{}",
            missing.join("\n")
        );
        assert!(
            wrongly_listed.is_empty(),
            "these cards are accepted by a family whose token appears nowhere in their printed \
             name, traits or text:\n{}",
            wrongly_listed.join("\n")
        );
    }

    /// ＜Blitz＞ possession is narrower than the printed substring (BT5-014 prints the icon
    /// inside a state check and must NOT count), so the FAMILIES audit above cannot watch
    /// [`has_blitz_effect`]. This can: every implemented card whose EN text mentions "Blitz"
    /// must be classified — accepted by the predicate (its own keyword gain) or sitting in the
    /// mention-only list. A new Blitz printing lands unclassified → this fails → a human reads
    /// the box. The reverse direction guards the allowlist against typos and mis-filed numbers.
    #[test]
    fn every_blitz_mention_is_classified() {
        // Text mentions that are NOT possession: state checks, BT5-009's own search text,
        // grants to OTHER Digimon, and "Blitz" inside a referenced card NAME ([BlitzGreymon]).
        const MENTION_ONLY: &[&str] = &[
            "BT9-068",  // ＜Blitz＞ requires a red digivolution card (§2-3-3-4)
            "BT10-070", // ＜Blitz＞ requires 3 digivolution cards (§2-3-3-4)
            "BT5-009",  // its search text names the icon it looks for
            "BT5-014",  // inherited: "While this Digimon has ＜Blitz＞ …" (state check)
            "BT6-008",  // inherited: "If this Digimon has ＜Blitz＞ …" (state check)
            "BT9-102",  // Option — grants ＜Blitz＞ to Machine Digimon, has none itself
            "EX2-056",  // Tamer — grants "[When Digivolving] ＜Blitz＞", has none itself
            "EX4-060",  // "Blitz" only inside the card NAME [BlitzGreymon]
            "EX4-066",  // "Blitz" only inside the card NAME [BlitzGreymon]
            "P-179",    // "Blitz Arm" is a referenced name, not a gained keyword.
            "P-203",    // "Blitz Arm" is an evolution name, not a gained keyword.
        ];
        let dump = crate::card_source_test_support::printed_corpus_at(std::path::Path::new(DUMP));
        let mut unclassified = Vec::new();
        let mut misfiled = Vec::new();
        let mut mentions = 0usize;
        for line in dump.lines() {
            let card: serde_json::Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let Some(number) = card["card_number"].as_str() else {
                continue;
            };
            let Some(def) = crate::cards::card(number) else {
                continue;
            };
            let en = &card["localizations"]["en"];
            let text: String = ["effect", "inherited_effect", "security_effect"]
                .iter()
                .filter_map(|f| en[f].as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let mentioned = text.contains("Blitz");
            if mentioned {
                mentions += 1;
            }
            let listed = MENTION_ONLY.contains(&number);
            match (mentioned, has_blitz_effect(def), listed) {
                (true, false, false) => unclassified.push(number.to_string()),
                (true, true, true) => misfiled.push(format!("{number} (both lists)")),
                (false, true, _) => misfiled.push(format!("{number} (no Blitz in text)")),
                (false, _, true) => misfiled.push(format!("{number} (mention-only, no mention)")),
                _ => {}
            }
        }
        assert!(
            mentions >= 20,
            "only {mentions} Blitz mentions found — the dump moved or its shape changed, \
             so a green result would mean nothing"
        );
        assert!(
            unclassified.is_empty(),
            "these cards mention Blitz but are in neither list — read the box and classify \
             each as possession (has_blitz_effect) or mention-only:\n{unclassified:#?}"
        );
        assert!(misfiled.is_empty(), "misfiled entries:\n{misfiled:#?}");
    }

    /// The `properties` union branch of [`has_blitz_effect`] has no real carrier (0 in the
    /// pool), so no registry-driven test can reach it — a stub locks its behavior in before a
    /// constant-printed ＜Blitz＞ ever exists.
    #[test]
    fn a_constant_printed_blitz_rides_properties() {
        static CONSTANT: CardDef = CardDef {
            number: "T-CBLITZ",
            name: "ConstantBlitzmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            properties: &[Property::Blitz],
            ..CardDef::EMPTY
        };
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        assert!(has_blitz_effect(&CONSTANT));
        assert!(!has_blitz_effect(&PLAIN));
    }

    /// A supported text condition includes cards that print the token outside their name.
    #[test]
    fn a_text_token_matches_the_audited_family() {
        static ANY: CardDef = CardDef {
            number: "BT18-058", // in `has_knightmon_in_text` by number
            name: "ナイトモン", // …and by name, so nothing about this card is neutral
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        assert!(has_in_text(TextToken::Knightmon, &ANY));
    }
}
