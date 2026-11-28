//! The real-card registry. Per-card files live at `cards/<SET>/<CARD>.rs` and export
//! `pub static CARD: CardDef`; `build.rs` auto-discovers them and generates the module
//! declarations + `all_cards()` / `card()` into `$OUT_DIR/cards_registry.rs`. One file
//! = one card, zero central edits — parallel authoring never conflicts.

pub mod common;
pub mod prelude;

include!(concat!(env!("OUT_DIR"), "/cards_registry.rs"));

#[cfg(test)]
mod guard {
    use crate::card_source_test_support::{current_corpus_at, printed_corpus_at};

    #[test]
    fn printed_use_requirements_have_the_shared_declaration() {
        let oracle = printed_text_at(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/cards.jsonl"
        )));
        let mut count = 0;
        for def in super::all_cards() {
            let printed = oracle
                .get(def.number)
                .is_some_and(|faces| faces.iter().any(|text| text.contains("使用条件")));
            if printed {
                assert!(def.use_requirement.is_some(), "{}", def.number);
                count += 1;
            }
        }
        assert!(count >= 23);
    }

    #[test]
    fn option_use_main_is_explicitly_distinct_from_zone_activations() {
        for card in crate::cards::all_cards() {
            if card.card_type == crate::CardType::Option
                && card
                    .effects
                    .iter()
                    .any(|effect| effect.when == crate::When::Main)
            {
                assert_eq!(
                    card.effects
                        .iter()
                        .filter(|effect| effect.is_use_main())
                        .count(),
                    1,
                    "{}: Option must have exactly one use-time Main registration",
                    card.number
                );
            }
            if let Some(dual) = &card.dual {
                for effect in dual
                    .option_effect
                    .iter()
                    .filter(|effect| effect.when == crate::When::Main)
                {
                    assert!(
                        effect.is_use_main(),
                        "{}: Option-side Main has the wrong activation area",
                        card.number
                    );
                }
            }
        }
    }

    use std::collections::HashMap;
    use std::path::Path;

    /// The colour words a ＜Partition＞ ja face writes, and the `Color` each one means.
    const JA_COLOR_WORDS: [(&str, crate::Color); 7] = [
        ("赤", crate::Color::Red),
        ("青", crate::Color::Blue),
        ("黄", crate::Color::Yellow),
        ("緑", crate::Color::Green),
        ("黒", crate::Color::Black),
        ("紫", crate::Color::Purple),
        ("白", crate::Color::White),
    ];

    /// One §16-29 ＜Partition＞ slot as the ja face writes it.
    #[derive(Debug, PartialEq, Eq)]
    struct FaceSlot {
        colors: Vec<crate::Color>,
        level: Option<u8>,
        name: Option<String>,
    }

    /// The slots of the ≪パーティション《…＆…》≫ a ja face prints, in PRINTED ORDER. `None` when the
    /// face carries no such keyword or writes a slot this reader cannot place — either way the
    /// caller reports rather than skips.
    fn partition_face_slots(ja: &str) -> Option<Vec<FaceSlot>> {
        let at = ja.find("パーティション")? + "パーティション".len();
        let inside = ja.get(at..)?.strip_prefix('《')?;
        let inner = inside.get(..inside.find('》')?)?;
        let mut out = Vec::new();
        for part in inner.split(['＆', '&']) {
            let part = part.trim();
            if let Some(name) = part.strip_prefix('「').and_then(|s| s.strip_suffix('」')) {
                out.push(FaceSlot {
                    colors: Vec::new(),
                    level: None,
                    name: Some(name.to_string()),
                });
                continue;
            }
            let (colors, level) = match part.split_once("Lv.") {
                Some((c, lv)) => (c, Some(lv.trim().parse::<u8>().ok()?)),
                None => (part, None),
            };
            let mut cs = Vec::new();
            for word in colors.split('/').filter(|w| !w.is_empty()) {
                cs.push(
                    JA_COLOR_WORDS
                        .iter()
                        .find(|(w, _)| *w == word)
                        .map(|(_, c)| *c)?,
                );
            }
            out.push(FaceSlot {
                colors: cs,
                level,
                name: None,
            });
        }
        Some(out)
    }

    /// §16-29 asks one window per specified card IN THE ORDER the icon prints them, so a card
    /// file's `specs` order is what the player is walked through. The RESULT does not depend on it
    /// (the assignment search is exhaustive and the set is all-or-nothing), which is exactly why no
    /// behavioural test can see a transposed pair — this reads the ja face instead.
    #[test]
    fn a_partition_spec_list_is_in_the_order_its_face_prints() {
        // Fail-closed: the reader is proven to read a real face, in order, and to notice a swap —
        // a reader that returned `None` everywhere would leave the scan below silently empty.
        let printed = partition_face_slots("≪Sアタック+1≫≪パーティション《黄Lv.6＆緑/黒Lv.6》≫")
            .expect("the reader cannot read BT20-037's own face");
        assert_eq!(
            printed,
            vec![
                FaceSlot {
                    colors: vec![crate::Color::Yellow],
                    level: Some(6),
                    name: None
                },
                FaceSlot {
                    colors: vec![crate::Color::Green, crate::Color::Black],
                    level: Some(6),
                    name: None
                },
            ],
            "the reader must keep the face's order and each slot's colour order"
        );
        assert_ne!(
            partition_face_slots("≪パーティション《緑/黒Lv.6＆黄Lv.6》≫"),
            Some(printed),
            "a transposed face must not read the same as the printed one"
        );
        assert_eq!(
            partition_face_slots("≪パーティション《「エンジェウーモン」&「レディーデビモン」》≫"),
            Some(vec![
                FaceSlot {
                    colors: Vec::new(),
                    level: None,
                    name: Some("エンジェウーモン".to_string())
                },
                FaceSlot {
                    colors: Vec::new(),
                    level: None,
                    name: Some("レディーデビモン".to_string())
                },
            ]),
            "a name-slot face reads as names, not as colours"
        );

        let oracle = name_oracle();
        let mut checked = 0usize;
        let mut offenders: Vec<String> = Vec::new();
        for def in super::all_cards() {
            let sets: Vec<&'static [crate::PartitionSpec]> = def
                .properties
                .iter()
                .filter_map(|p| match p {
                    crate::Property::Partition { specs } => Some(*specs),
                    _ => None,
                })
                .collect();
            let Some(specs) = sets.first() else { continue };
            checked += 1;
            if sets.len() > 1 {
                offenders.push(format!(
                    "{}: {} printed ＜Partition＞ icons — this gate can only pair one with the face",
                    def.number,
                    sets.len()
                ));
                continue;
            }
            let Some(ja) = oracle.ja_text.get(def.number) else {
                offenders.push(format!("{}: no ja face in the dump", def.number));
                continue;
            };
            let Some(face) = partition_face_slots(ja) else {
                offenders.push(format!(
                    "{}: its ja face has no ≪パーティション《…》≫ this gate can read",
                    def.number
                ));
                continue;
            };
            let written: Vec<FaceSlot> = specs
                .iter()
                .map(|s| FaceSlot {
                    colors: s.colors.to_vec(),
                    level: s.level,
                    name: s.name.map(str::to_string),
                })
                .collect();
            if written != face {
                offenders.push(format!(
                    "{}: specs {written:?} but the face prints {face:?}",
                    def.number
                ));
            }
        }
        assert!(
            checked >= 12,
            "only {checked} card(s) carry a printed ＜Partition＞ icon — the scan has stopped \
             finding them, and the comparison below is vacuous"
        );
        assert!(
            offenders.is_empty(),
            "{} ＜Partition＞ spec list(s) do not match the order their ja face prints: {offenders:#?}",
            offenders.len()
        );
        println!("{checked} ＜Partition＞ card(s) pinned to their printed order");
    }

    // ---- : a card that prints the deck-copy rule declares its cap ------------------

    /// Which side of a [`DECK_COPY_RULE_NEEDLES`] match the printed count sits on.
    #[derive(Clone, Copy)]
    enum CapSide {
        /// `…up to 50 copies of cards with this card…` — the digits precede the needle.
        Before,
        /// `…カードナンバーのカードはデッキに50枚…` — the digits follow it.
        After,
    }

    /// The §2-3-4-6 deck-copy rule (`(Rule) A player can include up to X copies of cards with this
    /// card's card number in their deck.` — the deck-building copy limit BECOMES X) as the four
    /// official faces write it, plus where each one puts X.
    ///
    /// Each needle is the invariant middle of one language's sentence: the 2026-04-17 rewrite
    /// changed the wording around it ("You can include" → "A player can include"), and the two
    /// families of card — converted vs. printed-with-`(Rule)` — differ in the same place. What
    /// never moves is the clause naming the card number.
    const DECK_COPY_RULE_NEEDLES: [(&str, CapSide); 4] = [
        ("copies of cards with this card", CapSide::Before),
        ("カードナンバーのカードはデッキに", CapSide::After),
        ("卡片編號相同的卡片可加入卡組至多", CapSide::After),
        ("卡组中可以放入最多", CapSide::After),
    ];

    /// The six card numbers known to print the rule, from a full four-language sweep of
    /// `storage/cards.jsonl` (triage 3). This list is NOT the gate — it is the gate's
    /// anti-vacuity floor: if the scan below stops finding these, it has stopped finding anything,
    /// and a guard that silently matches nothing is worse than no guard.
    const DECK_COPY_RULE_CARDS: [&str; 6] = [
        "BT6-085", "BT11-061", "BT22-079", "EX2-046", "EX9-048", "EX11-027",
    ];

    /// The run of ASCII digits adjacent to `[start, end)` on `side`, as a number.
    fn digits_beside(hay: &str, start: usize, end: usize, side: CapSide) -> Option<u32> {
        let run: String = match side {
            CapSide::Before => {
                let mut d: Vec<char> = hay[..start]
                    .chars()
                    .rev()
                    .take_while(char::is_ascii_digit)
                    .collect();
                d.reverse();
                d.into_iter().collect()
            }
            CapSide::After => hay
                .get(end..)
                .unwrap_or_default()
                .chars()
                .take_while(char::is_ascii_digit)
                .collect(),
        };
        run.parse().ok()
    }

    /// Deck-copy limits printed in official card text.
    fn printed_deck_copy_caps(src: &str) -> Vec<u32> {
        let hay: String = src.chars().filter(|c| !c.is_whitespace()).collect();
        let mut caps = Vec::new();
        for (needle, side) in DECK_COPY_RULE_NEEDLES {
            let flat: String = needle.chars().filter(|c| !c.is_whitespace()).collect();
            let mut from = 0usize;
            while let Some(rel) = hay.get(from..).and_then(|h| h.find(&flat)) {
                let start = from + rel;
                let end = start + flat.len();
                if let Some(n) = digits_beside(&hay, start, end, side)
                    && !caps.contains(&n)
                {
                    caps.push(n);
                }
                from = end;
            }
        }
        caps.sort_unstable();
        caps
    }

    #[test]
    fn a_card_printing_the_deck_copy_rule_declares_its_cap() {
        let mut quoting: Vec<String> = Vec::new();
        let mut offenders: Vec<String> = Vec::new();
        let oracle = printed_text_at(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/cards.jsonl"
        )));
        for def in super::all_cards() {
            let number = def.number.to_owned();
            let Some(faces) = oracle.get(def.number) else {
                assert!(
                    def.token && def.deck_copy_limit.is_none(),
                    "{} missing from official data",
                    def.number
                );
                continue;
            };
            let printed = printed_deck_copy_caps(&faces.join("\n"));
            let declared: Vec<_> = def.deck_copy_limit.into_iter().collect();
            if !printed.is_empty() {
                quoting.push(number.clone());
            }
            if printed != declared {
                offenders.push(format!(
                    "{number}: prints {printed:?}, declares {declared:?}"
                ));
            }
        }
        assert!(
            offenders.is_empty(),
            "a card that prints the (Rule) deck-copy line (§2-3-4-6) must carry the same cap in \
             `deck_copy_limit: Some(N)`, and must not carry one it does not print — otherwise \
             `live_match::copy_limit` keeps the §1-4-1-2 default of 4 and a legal N-copy deck \
             cannot start a match: {offenders:?}"
        );
        quoting.sort();
        let mut expected: Vec<String> = DECK_COPY_RULE_CARDS.map(str::to_string).to_vec();
        expected.sort();
        assert!(
            expected.iter().all(|n| quoting.contains(n)),
            "the deck-copy-rule scan found {quoting:?}, which is missing part of the known pool \
             {expected:?} — the needles or the card walk have stopped matching, and this test is \
             now checking nothing. Fix the scan; do not shrink the list. (Growing it is fine: a \
             new card printing the rule just joins the pool.)"
        );
    }

    // ---- : a prompt names only what the card itself prints -------------------------

    /// The four `PromptText::new` arguments, in order, keyed the way `storage/cards.jsonl` keys
    /// its `localizations`.
    const PROMPT_LANGS: [&str; 4] = ["en", "ja", "zh-Hant", "zh-Hans"];

    /// The delimiter pairs a prompt uses to name something — a card, a trait, an attribute. The
    /// text INSIDE the pair is what is checked; the glyphs themselves are the prompt's own
    /// typography (a ja prompt may write `[X抗体]` where the card prints 「X抗体」). `【 】` is here
    /// too: it is the timing-marker pair, but prompts have used it around card names (`【Eosmon】`,
    /// `【貝爾澤布獸】`) and a name is a name whatever wraps it — and a timing marker a prompt names
    /// (`【消滅時】`) must be one this card prints as well, so no allowlist. `〔 〕` likewise
    /// (the digivolve-condition marker; a prompt once wrote `〔傳說武裝〕` for 「Legend-Arms」).
    const NAME_DELIMS: [(char, char); 8] = [
        ('[', ']'),
        ('［', '］'),
        ('「', '」'),
        ('『', '』'),
        ('"', '"'),
        ('“', '”'),
        ('【', '】'),
        ('〔', '〕'),
    ];

    /// The keyword pairs. These are checked WITH their glyphs: `≪連携≫` is what a ja card prints,
    /// `＜連携＞` is what an English-typed author wrote, and only the first is on the card the
    /// player is holding — official zh text never prints `＜ ＞` at all, official ja only as a
    /// `＜ルール＞` prefix. Nesting is paired at depth (`≪リカバリー+1《デッキ》≫`, `《復活+1《卡組》》`):
    /// the outer fragment with its glyphs must be a substring, and each inner one is checked too.
    /// Also why keyword pairs sit here at all: a card NAME hid inside them once (BT3-056
    /// `≪セレスモン≫` for 「ケレスモン」), and a keyword phrase the card prints is verbatim in its
    /// own text anyway, so the name criterion and the keyword criterion agree.
    const KEYWORD_DELIMS: [(char, char); 4] =
        [('＜', '＞'), ('≪', '≫'), ('《', '》'), ('〈', '〉')];

    /// One card's official text per language: `name` ∪ `effect` ∪ `inherited_effect` ∪
    /// `security_effect`, `null`s skipped — the oracle a prompt's names are held to. Keyed by
    /// card number.
    type PrintedText = std::collections::HashMap<String, [String; 4]>;

    /// Parse the dump. Malformed lines are skipped, not fatal: a card the parse lost is a card
    /// missing from the oracle, and a missing card fails closed below.
    fn printed_text_from(jsonl: &str) -> PrintedText {
        #[derive(serde::Deserialize)]
        struct Loc {
            name: Option<String>,
            effect: Option<String>,
            inherited_effect: Option<String>,
            security_effect: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Card {
            card_number: String,
            localizations: std::collections::HashMap<String, Loc>,
        }
        let mut out = PrintedText::new();
        for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(card) = serde_json::from_str::<Card>(line) else {
                continue;
            };
            let mut text: [String; 4] = Default::default();
            for (slot, lang) in text.iter_mut().zip(PROMPT_LANGS) {
                if let Some(loc) = card.localizations.get(lang) {
                    let parts = [
                        &loc.name,
                        &loc.effect,
                        &loc.inherited_effect,
                        &loc.security_effect,
                    ];
                    *slot = parts
                        .into_iter()
                        .flatten()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n");
                }
            }
            out.insert(card.card_number, text);
        }
        out
    }

    /// The disk oracle verifies reviewed corrections before the pure parser sees them.
    fn printed_text_at(path: &Path) -> PrintedText {
        printed_text_from(&current_corpus_at(path))
    }

    #[test]
    fn reviewed_face_corrections_replace_retired_wording_and_keep_false_names_rejected() {
        let path = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/cards.jsonl"
        ));
        let current = printed_text_at(path);
        let Some(face) = current.get("P-115") else {
            panic!("P-115 is missing from the current source");
        };
        assert!(face[0].contains("[Nene Amano]/[Yuu Amano]"));
        assert!(!face[0].contains("[Amano]"));
        let actual = vec![(
            "P-115".to_owned(),
            [
                "Choose [Nene Amano] or [Yuu Amano]".to_owned(),
                String::new(),
                String::new(),
                String::new(),
            ],
        )];
        let false_name = vec![(
            "P-115".to_owned(),
            [
                "Choose [Fake Amano]".to_owned(),
                String::new(),
                String::new(),
                String::new(),
            ],
        )];
        assert!(prompt_name_offenders(&actual, &current).1.is_empty());
        assert_eq!(prompt_name_offenders(&false_name, &current).1.len(), 1);
        let Some(face) = current.get("P-099") else {
            panic!("P-099 is missing from the current source");
        };
        assert!(face[3].contains("名称中包含“大便兽”"));
        let pure = printed_text_from(
            r#"{"card_number":"TEST","localizations":{"en":{"effect":"[Old Name]"}}}"#,
        );
        assert!(pure.get("TEST").is_some_and(|face| face[0] == "[Old Name]"));
    }

    /// The names a prompt string invokes: every fragment inside a [`NAME_DELIMS`] pair, trimmed,
    /// non-empty, WITHOUT its glyphs; plus every [`KEYWORD_DELIMS`] fragment WITH its glyphs,
    /// paired at depth. Name pairs are scanned per pair independently, so `「[X]」` yields both
    /// `[X]` and `X` — the inner one is what a name looks like and the outer one is what the
    /// player sees.
    fn named_fragments(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (open, close) in NAME_DELIMS {
            let mut rest = s;
            while let Some(a) = rest.find(open) {
                let after = &rest[a + open.len_utf8()..];
                let Some(b) = after.find(close) else {
                    break;
                };
                let frag = after[..b].trim();
                if !frag.is_empty() {
                    out.push(frag.to_string());
                }
                rest = &after[b + close.len_utf8()..];
            }
        }
        for (open, close) in KEYWORD_DELIMS {
            // A stack of open positions: a close pairs with the innermost open, so a nested
            // `《A《B》》` yields `《B》` and then the whole `《A《B》》`. A stray close is ignored.
            let mut opens: Vec<usize> = Vec::new();
            for (i, c) in s.char_indices() {
                if c == open {
                    opens.push(i);
                } else if c == close
                    && let Some(a) = opens.pop()
                {
                    let frag = &s[a..i + close.len_utf8()];
                    if frag.chars().count() > 2 {
                        out.push(frag.to_string());
                    }
                }
            }
        }
        out
    }

    /// Game NOTATION a ja / zh prompt may write in Latin letters even when this card's own text
    /// never happens to: `DP` (every DP figure) and `Lv` (every level figure). Nothing else — a
    /// name or a keyword written in Latin must be one the card itself prints, or it is the
    /// untranslated-name bug this rule exists for.
    const LATIN_NOTATION: [&str; 2] = ["DP", "Lv"];

    /// The Latin tokens of a ja / zh prompt: maximal runs of ASCII letters, two letters or more.
    /// Digits are separators on purpose — official ja / zh glue numbers to letters the other way
    /// round from English (`DP3000`, `Lv.4`), so `3000DP` must read as the notation `DP` and not
    /// as a token no card prints. Punctuation is a separator too: `MetalGarurumon:` is checked as
    /// `MetalGarurumon`, `Xros Heart` as `Xros` and `Heart`. Notation tokens are dropped here.
    fn latin_tokens(s: &str) -> Vec<String> {
        s.split(|c: char| !c.is_ascii_alphabetic())
            .filter(|t| t.len() >= 2 && !LATIN_NOTATION.contains(t))
            .map(str::to_string)
            .collect()
    }

    /// Kana or a CJK ideograph — what an EN prompt must not contain. Fullwidth punctuation
    /// (`＜ ＞`, `＋`) is not this: official EN text prints its keywords with those brackets.
    fn is_cjk(c: char) -> bool {
        matches!(c as u32,
            0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF66..=0xFF9F)
    }

    /// The gate proper, over any card list and any oracle. Returns `(prompts scanned, offenders)`.
    /// A card absent from the oracle fails EVERY fragment it names — the dump lagging the pool is
    /// exactly the window a wrong name slips through, and "not in the dump" is not "correct".
    ///
    /// Two rules per prompt, both against the SAME card's SAME-language official text:
    /// 1. every delimited name (`[`, `「`, `『`, `"`, `“`) is a verbatim substring;
    /// 2. in the ja / zh literals, every Latin token ([`latin_tokens`]) is a verbatim substring —
    ///    no delimiter needed, which is the point: `…進化成 Rhihimon` sat outside every bracket
    ///    and rule 1 could not see it. Loanwords the card itself prints in Latin (`SoC`, `Xros
    ///    Heart`, `SEEKERS`, `ACE`) pass by the same oracle. And the EN literal carries no kana
    ///    or ideograph.
    fn prompt_cells(text: &PromptText) -> [String; 4] {
        [&text.en, &text.ja, &text.zh_hant, &text.zh_hans].map(|s| s.to_string())
    }

    fn authored_prompts(shared: bool) -> Vec<(String, [String; 4])> {
        crate::prompt_declarations()
            .iter()
            .filter(|d| (d.owner == "shared") == shared)
            .map(|d| (d.owner.to_owned(), prompt_cells(&d.wording())))
            .collect()
    }

    fn token_prompt_faces(
        card: &crate::CardDef,
        bindings: &serde_json::Value,
        printed: &PrintedText,
    ) -> Option<[String; 4]> {
        if !card.token || printed.contains_key(card.number) {
            return None;
        }
        let effects = bindings.get(card.number)?.get("effects")?.as_array()?;
        if effects.is_empty() {
            return None;
        }
        let mut faces: [String; 4] = Default::default();
        for effect in effects {
            for (index, lang) in PROMPT_LANGS.iter().enumerate() {
                let donor = effect
                    .get("text")?
                    .get(*lang)?
                    .get("source_card")?
                    .as_str()?;
                let face = printed.get(donor)?.get(index)?;
                if face.trim().is_empty() {
                    return None;
                }
                faces[index].push_str(face);
                faces[index].push('\n');
            }
        }
        Some(faces)
    }

    #[test]
    fn token_prompts_require_a_printed_creator_and_reject_invented_names() {
        let token = crate::CardDef {
            number: "TOKEN",
            token: true,
            ..crate::CardDef::EMPTY
        };
        let real_card = crate::CardDef {
            number: "TOKEN",
            ..crate::CardDef::EMPTY
        };
        let printed = PrintedText::from([(
            "CREATOR".into(),
            ["Foo", "フー", "福", "福"].map(str::to_owned),
        )]);
        let mut binding = serde_json::json!({"TOKEN":{"effects":[{"text":{}}]}});
        for lang in PROMPT_LANGS {
            binding["TOKEN"]["effects"][0]["text"][lang] =
                serde_json::json!({"source_card":"CREATOR"});
        }
        let faces = token_prompt_faces(&token, &binding, &printed).unwrap();
        let oracle = PrintedText::from([("TOKEN".into(), faces)]);
        let good = ["[Foo]", "「フー」", "「福」", "“福”"].map(str::to_owned);
        assert!(
            prompt_name_offenders(&[("TOKEN".into(), good.clone())], &oracle)
                .1
                .is_empty()
        );
        let mut bad = good;
        bad[1] = "「別の名前」".into();
        assert_eq!(
            prompt_name_offenders(&[("TOKEN".into(), bad)], &oracle)
                .1
                .len(),
            1
        );
        assert!(token_prompt_faces(&real_card, &binding, &printed).is_none());
        assert!(token_prompt_faces(&token, &binding, &PrintedText::new()).is_none());
        binding["TOKEN"]["effects"][0]["text"]["ja"] = serde_json::json!({});
        assert!(token_prompt_faces(&token, &binding, &printed).is_none());
    }

    fn prompt_name_offenders(
        cards: &[(String, [String; 4])],
        printed: &PrintedText,
    ) -> (usize, Vec<String>) {
        let mut scanned = 0;
        let mut offenders = Vec::new();
        for (number, four) in cards {
            scanned += 1;
            if let Some(c) = four[0].chars().find(|c| is_cjk(*c)) {
                offenders.push(format!(
                    "{number} [en] contains a CJK character «{c}» — the EN prompt must be English"
                ));
            }
            for (i, (text, lang)) in four.iter().zip(PROMPT_LANGS).enumerate() {
                let mut needles: Vec<(String, &str)> =
                    named_fragments(text).into_iter().map(|f| (f, "")).collect();
                if lang != "en" {
                    needles.extend(
                        latin_tokens(text)
                            .into_iter()
                            .map(|t| (t, " (bare Latin token)")),
                    );
                }
                for (frag, kind) in needles {
                    match printed.get(number) {
                        None => offenders.push(format!("{number} [{lang}] «{frag}»{kind} (card absent from storage/cards.jsonl)")),
                        Some(printed) if !printed[i].contains(&frag) => offenders.push(format!("{number} [{lang}] «{frag}»{kind}")),
                        _ => {}
                    }
                }
            }
        }
        offenders.sort();
        offenders.dedup();
        (scanned, offenders)
    }

    /// Ways of saying 「X」の記述がある that NO official face uses. This is the half of the job the
    /// four-language rule below cannot do: that rule only speaks up once SOME language asks the
    /// question, so a block that paraphrases in all four at once would pass it. Every entry was
    /// checked against all four languages in `storage/cards.jsonl` first and occurs on zero faces;
    /// the ja 名称に…を含む shapes `を含むカード` (91 faces) and `を含むデジモン` (138 faces) ARE
    /// official and are deliberately absent, because banning them would ban the name-contains
    /// sentence. 繁 never prints 記述 and 简 never prints 记载, so each language bans the other's
    /// word. `(language index, substring)`, where the index is the `PromptText::new` argument
    /// order: 0 en, 1 ja, 2 zh-Hant, 3 zh-Hans. The space-after-the-marker rows are spelled out per
    /// connective rather than banning 「》 」 — 「》 【」 and 「》 《」 ARE official (a break between
    /// two printed boxes).
    const INVENTED_TEXT_PHRASES: [(usize, &str); 48] = [
        (0, "-text"),
        (1, "テキストに"),
        (1, "テキストの"),
        (1, "テキストを持つ"),
        (1, "記述に"),
        (1, "≪セーブ≫持ち"),
        (1, "≪セーブ≫を持つ"),
        (2, "記述"),
        (2, "记述"),
        (2, "记载"),
        (2, "文本"),
        (2, "效果文"),
        (2, "文字含"),
        (2, "文字中含"),
        (2, "文字帶"),
        (2, "文字带"),
        (2, "內文"),
        (2, "内文"),
        (2, "卡文包含"),
        (2, "文字數碼"),
        (2, "文字数码"),
        (2, "》 的"),
        (2, "》 且"),
        (2, "》 或"),
        (2, "》 、"),
        (2, "》 和"),
        (2, "》 與"),
        (2, "》 与"),
        (3, "記述"),
        (3, "记载"),
        (3, "文本"),
        (3, "效果文"),
        (3, "文字含"),
        (3, "文字中含"),
        (3, "文字帶"),
        (3, "文字带"),
        (3, "內文"),
        (3, "内文"),
        (3, "卡文包含"),
        (3, "文字數碼"),
        (3, "文字数码"),
        (3, "》 的"),
        (3, "》 且"),
        (3, "》 或"),
        (3, "》 、"),
        (3, "》 和"),
        (3, "》 與"),
        (3, "》 与"),
    ];

    /// How each language writes 「「X」の記述がある」 on an official face, counted over the 242 faces
    /// whose ja prints that sentence: en "with [X] in its text" (220), the digivolve-line short form
    /// "w/[X] in text" (108) and "in their texts" for a two-name family (37); ja 「の記述があ」(る/り);
    /// 繁 「有記載」 (241 of 242); 简 「记述有」 (242 of 242).
    const TEXT_QUESTION_WORDS: [(usize, &[&str]); 4] = [
        (0, &["in its text", "in their text", "in text"]),
        (1, &["の記述があ"]),
        (2, &["有記載"]),
        (3, &["记述有"]),
    ];

    /// A prompt is one sentence in four languages: if ANY of them asks the 「X」の記述がある question,
    /// all four have to ask it in the words their own cards use. A positive rule, so a paraphrase
    /// nobody thought of still fails — the denylist could only catch the ones already seen.
    #[test]
    fn a_prompt_asks_the_text_question_in_every_language() {
        let mut prompts = authored_prompts(false);
        prompts.extend(authored_prompts(true));
        let mut offenders = Vec::new();
        for (number, four) in &prompts {
            let says = |i: usize| {
                TEXT_QUESTION_WORDS[i]
                    .1
                    .iter()
                    .any(|word| four[i].contains(word))
            };
            if !(0..4).any(says) {
                continue;
            }
            for (i, _) in TEXT_QUESTION_WORDS {
                if !says(i) {
                    offenders.push(format!(
                        "{number} [{}] missing text question: {}",
                        PROMPT_LANGS[i], four[i]
                    ));
                }
            }
        }
        assert!(offenders.is_empty(), "{offenders:#?}");
    }

    /// One synthetic block per language half, each missing only that half's words.
    #[test]
    fn the_text_question_gate_names_the_language_that_drifted() {
        let good = [
            "Choose 1 card with [X] in its text",
            "「X」の記述があるカードを1枚選ぶ",
            "選擇 1 張有記載「X」的卡",
            "选择 1 张记述有「X」的卡",
        ];
        for missing in 0..4 {
            let mut parts = good;
            parts[missing] = "X";
            let found: Vec<_> = TEXT_QUESTION_WORDS
                .into_iter()
                .filter(|(i, words)| !words.iter().any(|w| parts[*i].contains(w)))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(found, vec![missing]);
        }
    }

    /// A prompt may only say 「X」の記述がある the way the cards say it. This is the backstop the
    /// ＜Save＞ / 記述 wording kept leaking past: three rounds of hand sweeps each left another
    /// language slot behind, because nothing was counting.
    #[test]
    fn a_prompt_never_invents_a_way_to_say_the_text_question() {
        let mut prompts = authored_prompts(false);
        prompts.extend(authored_prompts(true));
        let mut offenders = Vec::new();
        for (number, four) in prompts {
            for (lang, phrase) in INVENTED_TEXT_PHRASES {
                if four[lang].contains(phrase) {
                    offenders.push(format!("{number} [{}] {phrase}", PROMPT_LANGS[lang]));
                }
            }
        }
        assert!(offenders.is_empty(), "{offenders:#?}");
    }

    /// The backstop, on strings this test writes: one per language slot, and a legitimate
    /// 名称に…を含む sentence that must stay green.
    #[test]
    fn the_prompt_phrase_gate_catches_an_invented_phrase() {
        let bad = [
            "en",
            "テキストに[X]を持つカード",
            "文本含[X]的卡",
            "文本含[X]的卡",
        ];
        let found: Vec<_> = INVENTED_TEXT_PHRASES
            .into_iter()
            .filter(|(lang, phrase)| bad[*lang].contains(phrase))
            .collect();
        assert_eq!(found, vec![(1, "テキストに"), (2, "文本"), (3, "文本")]);
        let good = [
            "en",
            "名称に「X」を含むカードを1枚選ぶ",
            "選擇 1 張名稱含「X」的卡",
            "选择 1 张名称含「X」的卡",
        ];
        assert!(
            INVENTED_TEXT_PHRASES
                .into_iter()
                .all(|(lang, phrase)| !good[lang].contains(phrase))
        );
    }

    /// Every authored name must occur on its own printed face or verified token creator.
    #[test]
    fn a_prompt_names_only_what_the_card_itself_prints() {
        let dump = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/cards.jsonl"
        ));
        let printed = printed_text_at(dump);
        assert!(
            printed.len() > 1000,
            "storage/cards.jsonl parsed to only {} cards — the oracle has stopped looking like the dump",
            printed.len()
        );
        let bindings: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/data/effect-text-bindings.json"
            ))
            .unwrap(),
        )
        .unwrap();
        let additions: Vec<_> = super::all_cards()
            .into_iter()
            .filter_map(|card| {
                token_prompt_faces(card, &bindings, &printed)
                    .map(|faces| (card.number.to_owned(), faces))
            })
            .collect();
        let mut printed = printed;
        printed.extend(additions);
        let cards = authored_prompts(false);
        let (scanned, offenders) = prompt_name_offenders(&cards, &printed);
        // A MEASUREMENT, not a token "more than nothing": 7,186 prompts across
        // the card corpus today. The catalog supplies every usable authored prompt.
        assert!(
            scanned >= 6000,
            "only {scanned} authored prompts found in the compiled catalog most of it (7,186 when this floor was set)"
        );
        assert!(
            offenders.is_empty(),
            "{} prompt name(s) that the card's own official text in that language never prints. \
             Copy the name from that card's `storage/cards.jsonl` entry (same language, same \
             field the card itself uses): {offenders:#?}",
            offenders.len(),
        );
    }

    /// Shared production wording is checked against the official four-language corpus.
    #[test]
    fn a_shared_prompt_names_only_what_some_card_prints() {
        let printed = printed_text_at(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/cards.jsonl"
        )));
        let mut union: [String; 4] = Default::default();
        for four in printed.values() {
            for (out, text) in union.iter_mut().zip(four) {
                out.push_str(text);
                out.push('\n');
            }
        }
        let oracle = [("shared".to_owned(), union)].into_iter().collect();
        let (count, offenders) = prompt_name_offenders(&authored_prompts(true), &oracle);
        assert!(count > 90, "shared prompt catalog is empty or incomplete");
        assert!(offenders.is_empty(), "{offenders:#?}");
    }

    /// The missing-card half of the fail-closed contract, on a synthetic pool: a card the oracle
    /// does not know fails every fragment it names, and the same card is clean once the oracle
    /// knows it. There are no per-card exemptions.
    #[test]
    fn a_card_absent_from_the_dump_fails_every_named_fragment() {
        let src = [
            "Play [Foo] from here?",
            "「フー」を登場させる？",
            "登場「福」？",
            "登场“福”？",
        ]
        .map(str::to_owned);
        let cards = vec![("ZZ1-001".to_string(), src)];
        let empty = PrintedText::new();
        let (scanned, offenders) = prompt_name_offenders(&cards, &empty);
        assert_eq!(scanned, 1);
        assert_eq!(
            offenders,
            vec![
                "ZZ1-001 [en] «Foo» (card absent from storage/cards.jsonl)",
                "ZZ1-001 [ja] «フー» (card absent from storage/cards.jsonl)",
                "ZZ1-001 [zh-Hans] «福» (card absent from storage/cards.jsonl)",
                "ZZ1-001 [zh-Hant] «福» (card absent from storage/cards.jsonl)",
            ]
        );
        let mut known = PrintedText::new();
        known.insert(
            "ZZ1-001".to_string(),
            [
                "Foo\n[On Play] Play [Foo].".into(),
                "フー\n【登場時】「フー」を登場。".into(),
                "福\n【登場時】登場「福」。".into(),
                "福\n【登场时】登场“福”。".into(),
            ],
        );
        let (_, offenders) = prompt_name_offenders(&cards, &known);
        assert!(offenders.is_empty(), "{offenders:?}");

        // Rule 2: a bare Latin name in a ja / zh literal fails against the same oracle even with
        // no delimiter around it; notation and a Latin loanword the card prints pass; a CJK
        // character in the EN literal fails.
        let bare = [
            "Digivolve into [Foo] (＜Blocker＞) フー",
            "3000DP以下のデジモンをFooに進化させる（Lv.4、SoC）",
            "進化成 Foo（DP3000、SoC）",
            "进化成 Foo（DP3000、SoC）",
        ]
        .map(str::to_owned);
        let cards = vec![("ZZ1-001".to_string(), bare)];
        let mut known = PrintedText::new();
        known.insert(
            "ZZ1-001".to_string(),
            [
                "Foo\n[Foo] ＜Blocker＞ SoC".into(),
                "フー\n「フー」 SoC".into(),
                "福\n「福」 SoC".into(),
                "福\n“福” SoC".into(),
            ],
        );
        let (_, offenders) = prompt_name_offenders(&cards, &known);
        assert_eq!(
            offenders,
            vec![
                "ZZ1-001 [en] contains a CJK character «フ» — the EN prompt must be English",
                "ZZ1-001 [ja] «Foo» (bare Latin token)",
                "ZZ1-001 [zh-Hans] «Foo» (bare Latin token)",
                "ZZ1-001 [zh-Hant] «Foo» (bare Latin token)",
            ]
        );
        assert_eq!(
            latin_tokens("3000DP以下のLv.4、MetalGarurumon: Xros Heart/SoC 7D6 X抗体"),
            ["MetalGarurumon", "Xros", "Heart", "SoC"]
        );
    }

    /// The missing-dump half: an oracle that cannot be read is a panic, never an empty oracle
    /// that quietly passes a card-less pool.
    #[test]
    #[should_panic(expected = "storage/cards.jsonl is unreadable")]
    fn an_unreadable_dump_refuses_to_pass() {
        let _ = printed_text_at(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/this-file-does-not-exist.jsonl"
        )));
    }

    /// The literal reader on the shapes card files actually use: escapes, the rustfmt line
    /// continuation, and a call that is not four literals.
    #[test]
    fn named_prompt_fragments_keep_their_delimiters() {
        // Name pairs content-only in NAME_DELIMS order; keyword pairs WITH glyphs, nested ones
        // innermost first (`《復活+1《卡組》》` yields `《卡組》` then the whole).
        assert_eq!(
            named_fragments(
                "Say \"[Foo]\" 「フー」 and 『福』/“福” and ＜Blocker＞ ≪速攻≫ 《復活+1《卡組》》 ≪リカバリー+1《デッキ》≫"
            ),
            [
                "Foo",
                "フー",
                "福",
                "[Foo]",
                "福",
                "＜Blocker＞",
                "≪速攻≫",
                "≪リカバリー+1《デッキ》≫",
                "《卡組》",
                "《復活+1《卡組》》",
                "《デッキ》",
            ]
        );
    }
    /// One spelling a prompt must not use, scoped to ONE language slot.
    ///
    /// `unless_followed_by` is what separates a TRUNCATION from the official word it truncates:
    /// official zh-Hans writes 「选项卡牌」 and never bare 「选项卡」, so the ban has to read the
    /// character AFTER the match — a rule that only matched the needle would condemn every correct
    /// site too. `evidence` carries the corpus counts the ban rests on, so a reader can re-derive
    /// the judgement without hunting for the spec.
    ///
    /// `require_before` is the other half, added for the defect a pure denylist cannot
    /// state: the WORD is official and the SENTENCE is not. 「記憶體」 is the right noun — official
    /// zh-Hant prints it 934 times — but official memory is always a SIGNED quantity, 「記憶體+1」
    /// (643), never a verb's object: 「獲得 N 記憶體」 has zero official uses and 72 prompts had it.
    /// Banning 「記憶體」 outright would condemn all 613 correct sites, so the row bans it only in
    /// the immediate wake of the verb.
    struct TermRule {
        lang: &'static str,
        banned: &'static str,
        unless_followed_by: &'static [&'static str],
        /// A hit counts only when the text immediately before it — after dropping an optional
        /// ` N ` quantity — ends with one of these. Empty means the ban does not look backwards,
        /// which is every row that predates. Deliberately *immediate*: a windowed search
        /// would also condemn 「使其獲得「【消滅時】記憶體+2」的效果」, where 獲得 governs 效果 and
        /// the memory phrase is already the official one.
        require_before: &'static [&'static str],
        official: &'static str,
        /// Counts over `storage/cards.jsonl` (4,399 cards, `name` ∪ `effect` ∪ `inherited_effect`
        /// ∪ `security_effect`), measured 2026-08-27.
        evidence: &'static str,
        /// A line that MUST trip this rule, and the same line written the official way, which must
        /// trip NOTHING. Hand-written rather than derived from `banned` / `official`: a derived
        /// probe agrees with a typo'd needle by construction, which is how the "選項卡" defect
        /// survived four review rounds with the guards all green.
        probe_bad: &'static str,
        probe_good: &'static str,
    }

    /// The invented-vocabulary bans. Every row is a term whose official count is 0 (or, for the
    /// `unless_followed_by` families, a term official text never writes WITHOUT one of the listed
    /// continuations), against an official spelling the corpus uses in the hundreds or thousands.
    ///
    /// Scope, stated because a wider grep would trip over it: this reads ENGINE prompts only —
    /// `PromptText` literals under `crates/engine-core/src`. The front end's `web/src/locales/*`
    /// have their OWN table with its own exemptions, `web/src/locales/official-terms.test.ts`;
    /// two locale strings are exactly the shapes a pool-wide grep gets wrong and are excused there
    /// by name (`play.decision.option`＝「選項」 is a CHOICE in a picker, ja「選択肢」, not the card
    /// type; `online.guard.verifyBody`'s 「下方按鈕」 is the direction a button sits in, not the
    /// game's "under a card"). Keeping the two tables apart is deliberate: they share no needles
    /// beyond the vocabulary, and merging them would force one set of exemptions onto both corpora.
    const TERM_RULES: [TermRule; 51] = [
        TermRule {
            lang: "zh-Hant",
            banned: "選項卡",
            unless_followed_by: &[],
            require_before: &[],
            official: "行動卡",
            evidence: "行動卡 170 / 選項卡 0",
            probe_bad: "選擇要廢除的手牌選項卡",
            probe_good: "選擇要廢除的手牌行動卡",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "點記憶體",
            unless_followed_by: &[],
            require_before: &[],
            official: "記憶體+N",
            evidence: "記憶體+ 643 / 點記憶體 0（官方沒有量詞「點」）",
            probe_bad: "使此馴獸師休息以獲得 1 點記憶體？",
            probe_good: "使此馴獸師休息，記憶體+1？",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "記憶體點",
            unless_followed_by: &[],
            require_before: &[],
            official: "記憶體+N",
            evidence: "記憶體+ 643 / 記憶體點 0",
            probe_bad: "使此馴獸師休息以獲得 1 記憶體點？",
            probe_good: "使此馴獸師休息，記憶體+1？",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "記憶體值",
            unless_followed_by: &[],
            require_before: &[],
            official: "記憶體+N",
            evidence: "記憶體值 0（繁中「值」黏 DP：DP值+ 666，不黏記憶體）",
            probe_bad: "支付 3 記憶體值，將此卡放置為進化元？",
            probe_good: "耗費 3 消耗值，將此卡放置為進化元？",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "下方",
            unless_followed_by: &[],
            require_before: &[],
            official: "下面",
            evidence: "下面 1557 / 下方 2（且那 2 例的同構句其餘 31 張都寫「下面」）",
            probe_bad: "選擇要置於馴獸師下方的卡片",
            probe_good: "選擇要置於馴獸師下面的卡片",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "對手",
            unless_followed_by: &[],
            require_before: &[],
            official: "對方",
            evidence: "對方 4731 / 對手 22",
            probe_bad: "選擇 1 隻對手數碼寶貝消滅",
            probe_good: "選擇 1 隻對方數碼寶貝消滅",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "攻擊對象移",
            unless_followed_by: &[],
            require_before: &[],
            official: "將攻擊對象變為",
            evidence: "將攻擊對象變為 132 / 攻擊對象移 0",
            probe_bad: "將攻擊對象移至 1 隻我方數碼寶貝？",
            probe_good: "將攻擊對象變為我方 1 隻數碼寶貝？",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "行动卡",
            unless_followed_by: &[],
            require_before: &[],
            official: "选项卡牌",
            evidence: "选项卡牌 171 / 行动卡 0（Option 的簡繁是兩個詞根，不可互推）",
            probe_bad: "选择要丢弃的手牌行动卡",
            probe_good: "选择要丢弃的手牌选项卡牌",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "点内存",
            unless_followed_by: &[],
            require_before: &[],
            official: "内存值+N",
            evidence: "内存值+ 643 / 点内存 0（官方沒有量詞「点」）",
            probe_bad: "将此驯兽师转换为休息状态以获得 1 点内存？",
            probe_good: "将此驯兽师转换为休息状态，并使内存值+1？",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "内存点",
            unless_followed_by: &[],
            require_before: &[],
            official: "内存值+N",
            evidence: "内存值+ 643 / 内存点 0",
            probe_bad: "将此驯兽师转换为休息状态以获得 1 内存点？",
            probe_good: "将此驯兽师转换为休息状态，并使内存值+1？",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "对手",
            unless_followed_by: &[],
            require_before: &[],
            official: "对方",
            evidence: "对方 4826 / 对手 0",
            probe_bad: "选择 1 只对手数码宝贝消灭",
            probe_good: "选择 1 只对方数码宝贝消灭",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "选项卡",
            unless_followed_by: &["牌"],
            require_before: &[],
            official: "选项卡牌",
            evidence: "选项卡牌 171 / 不帶「牌」的选项卡 0",
            probe_bad: "选择要移回手牌的废弃区选项卡片",
            probe_good: "选择要移回手牌的废弃区选项卡牌",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "数码宝贝卡",
            unless_followed_by: &["牌"],
            require_before: &[],
            official: "数码宝贝卡牌",
            evidence: "数码宝贝卡牌 1335 / 不帶「牌」的数码宝贝卡 0",
            probe_bad: "选择 1 张翻开的数码宝贝卡加入手牌",
            probe_good: "选择 1 张翻开的数码宝贝卡牌加入手牌",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "驯兽师卡",
            unless_followed_by: &["牌"],
            require_before: &[],
            official: "驯兽师卡牌",
            evidence: "驯兽师卡牌 231 / 不帶「牌」的驯兽师卡 0",
            probe_bad: "将 1 张驯兽师卡加入手牌",
            probe_good: "将 1 张驯兽师卡牌加入手牌",
        },
        TermRule {
            // 「组」 is the Digi-Egg DECK (数码蛋卡组), a different noun that happens to start with
            // this one — the substring trap `docs/official-terms.md` warns about.
            lang: "zh-Hans",
            banned: "数码蛋卡",
            unless_followed_by: &["牌", "组"],
            require_before: &[],
            official: "数码蛋卡牌",
            evidence: "数码蛋卡牌 17 / 不帶「牌」的数码蛋卡 0；数码蛋卡组 7 是另一個詞",
            probe_bad: "从废弃区将 2 张非数码蛋卡放回卡组",
            probe_good: "从废弃区将 2 张非数码蛋卡牌放回卡组",
        },
        TermRule {
            // The MIRROR of the zh-Hant 「下方」 row above, and the reason a denylist has to be
            // read in both directions: the simplified/traditional split on this word is exact
            // and opposite. Leaving only one side banned is how the traditional prompts got
            // cleaned while the simplified ones kept the traditional word.
            lang: "zh-Hans",
            banned: "下面",
            unless_followed_by: &[],
            require_before: &[],
            official: "下方",
            evidence: "下方 1516 / 下面 0（繁中恰好相反：下面 1557 / 下方 2）",
            probe_bad: "从最下面丢弃 1 张进化源",
            probe_good: "从最下方丢弃 1 张进化源",
        },
        TermRule {
            // Same word, other end of the stack. NOT mirrored on the zh-Hant side on purpose:
            // 繁中「上方」 is also 0 例, but its replacement needs a per-site call (卡組取用帶
            // 「最」、去處不帶；安全區四格各不同), so it stays Backlog 6 instead of
            // being banned here with no correct answer to offer.
            lang: "zh-Hans",
            banned: "上面",
            unless_followed_by: &[],
            require_before: &[],
            official: "上方",
            evidence: "上方 1471 / 上面 0",
            probe_bad: "把这只数码宝贝最上面的卡置于其最下方",
            probe_good: "把这只数码宝贝最上方的卡置于其最下方",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "攻击对象移",
            unless_followed_by: &[],
            require_before: &[],
            official: "攻击对象变更为",
            evidence: "攻击对象变更为 67 / 攻击对象移 0",
            probe_bad: "将攻击对象移至 1 只我方数码宝贝？",
            probe_good: "将攻击对象变更为我方 1 只数码宝贝？",
        },
        TermRule {
            // The §15-7 cost form. Official ja spends a Tamer with 「〜をレストさせることで、」
            // (658 例, 437 of them exactly this phrase); 「をレストして」 is 0.
            lang: "ja",
            banned: "をレストして",
            unless_followed_by: &[],
            require_before: &[],
            official: "をレストさせることで、",
            evidence: "をレストさせ 658 / をレストして 0",
            probe_bad: "このテイマーをレストしてメモリー+1？",
            probe_good: "このテイマーをレストさせることで、メモリー+1？",
        },
        TermRule {
            // The ja twin of the four 「點記憶體」/「点内存」 rows above, and the reason they are
            // not enough on their own: BT3-094 and BT3-096 carried the invented quantifier in
            // zh-Hant AND zh-Hans AND ja, and an earlier round fixed only the two Chinese slots.
            // Official ja attaches a SIGN, never a verb: 「メモリー+1」 / 「メモリーを+1する」 /
            // 「メモリーを-3することで」 — which is why the allowed tails are the signs.
            lang: "ja",
            banned: "メモリーを",
            unless_followed_by: &["+", "-", "＋", "プラス", "相手側"],
            require_before: &[],
            official: "メモリー+N",
            evidence: "メモリー+ 508 /「メモリーを」167 例の続きは +・-・プラス・相手側 のみ、数字は 0",
            probe_bad: "このテイマーをレストさせることで、メモリーを1得る？",
            probe_good: "このテイマーをレストさせることで、メモリー+1？",
        },
        TermRule {
            // Same defect wearing 「も」 — 「進化元に…があればメモリーも1得る」.
            lang: "ja",
            banned: "メモリーも",
            unless_followed_by: &["+", "-", "＋"],
            require_before: &[],
            official: "メモリー+N",
            evidence: "メモリーも 0（官方只寫「メモリー+N」）",
            probe_bad: "進化元に「永住瑛士」があればメモリーも1得る",
            probe_good: "進化元に「永住瑛士」があればメモリー+1",
        },
        TermRule {
            // 「獲得」 appears 0 times in 4,399 ja cards — it is a dictionary word the game does
            // not use. The offending prompts wrote 「1体につき1メモリー獲得」.
            lang: "ja",
            banned: "メモリー獲得",
            unless_followed_by: &[],
            require_before: &[],
            official: "メモリー+N",
            evidence: "獲得 0（ja 全卡）／メモリー+ 508",
            probe_bad: "レスト状態のデジモン1体につき1メモリー獲得",
            probe_good: "レスト状態のデジモン1体ごとにメモリー+1",
        },
        TermRule {
            // The SHAPE row, and the reason `require_before` exists. 「記憶體」 itself is right;
            // official memory is a signed quantity attached to nothing (「，記憶體+1」 498 例,
            // 「、記憶體+1」 38, 「則記憶體+1」 3), never the object of a verb. 「獲得記憶體」 is 0.
            // Cross-checked against the carriers' own faces: BT10-090／BT11-090／BT12-095／
            // BT13-100／BT14-082 all print 「使此馴獸師休息，記憶體+1。」 for the prompt that said
            // 「使此馴獸師休息以獲得 1 記憶體？」.
            lang: "zh-Hant",
            banned: "記憶體",
            unless_followed_by: &[],
            require_before: &["獲得"],
            official: "記憶體+N",
            evidence: "，記憶體+ 498／、記憶體+ 38／則記憶體+ 3 / 獲得記憶體 0（「獲得」本身 605 例是官方詞，錯的是句型）",
            probe_bad: "使此馴獸師休息以獲得 1 記憶體？",
            probe_good: "使此馴獸師休息，記憶體+1？",
        },
        TermRule {
            // The zh-Hant mirror of the zh-Hans 「内存」 row below. No engine site has ever broken
            // it; it is here because the front end's memory gauge DID say 「記憶」 for months and
            // the two tables should not disagree about the same word.
            lang: "zh-Hant",
            banned: "記憶",
            unless_followed_by: &["體"],
            require_before: &[],
            official: "記憶體",
            evidence: "記憶體 934 / 不接「體」的記憶 1（ST3-07「記憶-2」，同構句其餘 613 張全寫記憶體）",
            probe_bad: "使此馴獸師休息，記憶+1？",
            probe_good: "使此馴獸師休息，記憶體+1？",
        },
        TermRule {
            // 「值」 sticks to a different noun in each script — simplified 内存值, traditional
            // DP值 — so this row has no traditional twin and the traditional 「記憶體值」 row above
            // bans the mirror mistake. Every one of the 1,023 official 「内存」 carries the 值.
            lang: "zh-Hans",
            banned: "内存",
            unless_followed_by: &["值"],
            require_before: &[],
            official: "内存值",
            evidence: "内存值 1023 / 不接「值」的内存 0（1023/1023 全接值；繁中相反：值黏 DP）",
            probe_bad: "将此驯兽师转换为休息状态以获得 1 内存？",
            probe_good: "将此驯兽师转换为休息状态，内存值+1？",
        },
        TermRule {
            // The zh-Hans twin of the 「獲得 N 記憶體」 shape row: same defect, same 72 prompts,
            // and it survives the 「内存」→「内存值」 fix above because 内存值 is then the correct
            // word in a still-wrong sentence. BT25-030 prints 「加入手牌，并使内存值+1」.
            lang: "zh-Hans",
            banned: "内存值",
            unless_followed_by: &[],
            require_before: &["获得"],
            official: "内存值+N",
            evidence: "，内存值+ 266／则内存值+ 139／并使内存值+ 96 / 获得内存值 0",
            probe_bad: "丢弃你安防区最上方 1 张卡，获得内存值+2？",
            probe_good: "丢弃你安防区最上方 1 张卡，内存值+2？",
        },
        TermRule {
            // The security zone, a mirror pair like 下面/下方. ST3-15 wrote 「安全攻擊/安全攻击」
            // in BOTH Chinese slots, a spelling neither language prints once, while its own face
            // says 《安全區攻擊-3》/《安防攻击-3》.
            lang: "zh-Hans",
            banned: "安全",
            unless_followed_by: &["部网络犯罪科第11搜查队数码宝贝犯罪对策小组"],
            require_before: &[],
            official: "安防",
            evidence: "安全在效果欄0例；BT16-096官方卡名的公共安全部例外，區域及攻擊仍為安防",
            probe_bad: "给与对方的 1 只数码宝贝《安全攻击-3》效果",
            probe_good: "给与对方的 1 只数码宝贝《安防攻击-3》效果",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "安防",
            unless_followed_by: &[],
            require_before: &[],
            official: "安全區",
            evidence: "安全區 2332 / 安防 0",
            probe_bad: "造成對方 1 隻數碼寶貝《安防攻擊-3》",
            probe_good: "造成對方 1 隻數碼寶貝《安全區攻擊-3》",
        },
        TermRule {
            // The breeding area. 育成 is the traditional (and Japanese) morpheme; official zh-Hans
            // writes 养成区 on exactly the same 87 cards zh-Hant writes 育成區 on, and 育成 zero
            // times. 61 prompts had the traditional word sitting in the simplified slot.
            lang: "zh-Hans",
            banned: "育成",
            unless_followed_by: &[],
            require_before: &[],
            official: "养成",
            evidence: "养成区 99 例/87 卡 / 育成 0（繁中鏡像：育成區 99 例/87 卡，同一批卡）",
            probe_bad: "将此数码宝贝从育成区移动到战斗区？",
            probe_good: "将此数码宝贝从养成区移动到战斗区？",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "养成卡组",
            unless_followed_by: &[],
            require_before: &[],
            official: "数码蛋卡组",
            evidence: "数码蛋卡组 7 / 养成卡组 0（4404卡离线库）；§3-1-3-9",
            probe_bad: "将数码蛋卡牌放回养成卡组",
            probe_good: "将数码蛋卡牌放回数码蛋卡组",
        },
        TermRule {
            // The possessive 「的」 in 我方／對方／雙方の回合 is another exact mirror, and one
            // needle covers all three persons: 「方回合」 matches 我方回合／对方回合／双方回合 and
            // cannot match 「方的回合」. Simplified official text writes the 的 3,409 times and omits
            // it zero times; traditional is the reverse, 3,408 : 0.
            lang: "zh-Hans",
            banned: "方回合",
            unless_followed_by: &[],
            require_before: &[],
            official: "…方的回合",
            evidence: "方的回合 3409 / 方回合 0（繁中相反：方回合 3408 / 方的回合 0）",
            probe_bad: "直到对方回合结束为止，此数码宝贝无法转换为休息状态",
            probe_good: "直到对方的回合结束为止，此数码宝贝无法转换为休息状态",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "方的回合",
            unless_followed_by: &[],
            require_before: &[],
            official: "…方回合",
            evidence: "方回合 3408 / 方的回合 0",
            probe_bad: "直到對方的回合結束為止，此數碼寶貝無法休息",
            probe_good: "直到對方回合結束為止，此數碼寶貝無法休息",
        },
        TermRule {
            // Word ORDER, the shape a needle list of single words cannot see: the word 「活動階段」
            // is right and 「下個」 is not a word official zh-Hant writes at all.
            lang: "zh-Hant",
            banned: "下個",
            unless_followed_by: &[],
            require_before: &[],
            official: "下一個",
            evidence: "下一個 224 / 下個 0（下一個活動階段 22 / 下個活動階段 0）",
            probe_bad: "選擇 1 隻對方數碼寶貝（下個活動階段無法為活動狀態）",
            probe_good: "選擇 1 隻對方數碼寶貝（下一個活動階段無法為活動狀態）",
        },
        TermRule {
            // The mirror, and the reason the traditional row alone is not enough: the two scripts
            // pick OPPOSITE forms, so a sweep that fixes one leaves the other reading as invented.
            lang: "zh-Hans",
            banned: "下一个",
            unless_followed_by: &[],
            require_before: &[],
            official: "下个",
            evidence: "下个 224 / 下一个 0（繁中相反：下一個 224 / 下個 0）",
            probe_bad: "使该数码宝贝在下一个对方的回合结束前 DP +2000？",
            probe_good: "使该数码宝贝在下个对方的回合结束前 DP +2000？",
        },
        TermRule {
            // The person, not the possessive: official text addresses the controller as 我方 in
            // both scripts. 你方 is a hybrid of the UI's second person and the card's word.
            lang: "zh-Hant",
            banned: "你方",
            unless_followed_by: &[],
            require_before: &[],
            official: "我方",
            evidence: "我方 8032 / 你方 0（「你的」是 UI 第二人稱語氣，不在此列）",
            probe_bad: "選擇 1 隻你方數碼寶貝，本回合獲得《S攻擊+1》",
            probe_good: "選擇 1 隻我方數碼寶貝，本回合獲得《S攻擊+1》",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "你方",
            unless_followed_by: &[],
            require_before: &[],
            official: "我方",
            evidence: "我方 8049 / 你方 0",
            probe_bad: "选择 1 只你方数码宝贝，本回合获得《安防攻击+1》",
            probe_good: "选择 1 只我方数码宝贝，本回合获得《安防攻击+1》",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "己方",
            unless_followed_by: &[],
            require_before: &[],
            official: "我方",
            evidence: "我方 8032 / 己方 0",
            probe_bad: "選擇 1 隻己方數碼寶貝置為活動狀態",
            probe_good: "選擇 1 隻我方數碼寶貝置為活動狀態",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "己方",
            unless_followed_by: &[],
            require_before: &[],
            official: "我方",
            evidence: "我方 8049 / 己方 0",
            probe_bad: "选择 1 只己方数码宝贝转换为活跃状态",
            probe_good: "选择 1 只我方数码宝贝转换为活跃状态",
        },
        TermRule {
            // The VERB, another shape a noun list misses: 「活動狀態」 is the official noun and
            // 「變成」 is not the verb official text puts in front of it — the negative form is
            // 「無法為活動狀態」, the positive one 「置為活動狀態」.
            lang: "zh-Hant",
            banned: "變成活動狀態",
            unless_followed_by: &[],
            require_before: &[],
            official: "無法為活動狀態／置為活動狀態",
            evidence: "無法為活動狀態 93／置為活動狀態 325 / 變成活動狀態 0",
            probe_bad: "選擇 1 隻對方數碼寶貝：直到對方回合結束無法變成活動狀態",
            probe_good: "選擇 1 隻對方數碼寶貝：直到對方回合結束無法為活動狀態",
        },
        TermRule {
            // The zh-Hans half of the same verb phrase: the noun is right, the negation is not.
            lang: "zh-Hans",
            banned: "不会转换",
            unless_followed_by: &[],
            require_before: &[],
            official: "无法转换为活跃状态",
            evidence: "无法转换 151 / 不会转换 0",
            probe_bad: "选择 1 只对方数码宝贝（下个激活阶段不会转换为活跃状态）",
            probe_good: "选择 1 只对方数码宝贝（下个激活阶段无法转换为活跃状态）",
        },
        TermRule {
            // Invented verbs for unsuspend. Neither script prints either word once.
            lang: "zh-Hant",
            banned: "起立",
            unless_followed_by: &[],
            require_before: &[],
            official: "活動階段／置為活動狀態",
            evidence: "活動階段 92／活動狀態 648 / 起立 0",
            probe_bad: "選擇 1 隻對方數碼寶貝（其下一個起立階段不會起立）",
            probe_good: "選擇 1 隻對方數碼寶貝（其下一個活動階段無法為活動狀態）",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "起立",
            unless_followed_by: &[],
            require_before: &[],
            official: "激活阶段／转换为活跃状态",
            evidence: "激活阶段 92／活跃状态 658 / 起立 0",
            probe_bad: "选择 1 只对方数码宝贝（其下个起立阶段不会起立）",
            probe_good: "选择 1 只对方数码宝贝（其下个激活阶段无法转换为活跃状态）",
        },
        TermRule {
            lang: "zh-Hant",
            banned: "豎起",
            unless_followed_by: &[],
            require_before: &[],
            official: "置為活動狀態",
            evidence: "置為活動狀態 325 / 豎起 0",
            probe_bad: "選擇 2 隻直到對方回合結束前無法豎起的對方數碼寶貝",
            probe_good: "選擇 2 隻直到對方回合結束前無法為活動狀態的對方數碼寶貝",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "竖起",
            unless_followed_by: &[],
            require_before: &[],
            official: "转换为活跃状态",
            evidence: "转换为活跃状态 476 / 竖起 0",
            probe_bad: "选择 2 只直到对方的回合结束前无法竖起的对方数码宝贝",
            probe_good: "选择 2 只直到对方的回合结束前无法转换为活跃状态的对方数码宝贝",
        },
        TermRule {
            // The verb for putting a card into play. Neither script prints 「打出」 once; the game's
            // word is 登場/登场 (Option cards take 使用/使用, per site).
            lang: "zh-Hant",
            banned: "打出",
            unless_followed_by: &[],
            require_before: &[],
            official: "登場",
            evidence: "登場 3924 / 打出 0",
            probe_bad: "對方可從手牌打出 1 張馴獸師卡",
            probe_good: "對方可從手牌登場 1 張馴獸師卡",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "打出",
            unless_followed_by: &[],
            require_before: &[],
            official: "登场",
            evidence: "登场 3869 / 打出 0",
            probe_bad: "对方可从手牌打出 1 张驯兽师卡牌",
            probe_good: "对方可从手牌登场 1 张驯兽师卡牌",
        },
        TermRule {
            // The zh-Hant mirror of the zh-Hans 「不会转换」 row: 「不會」 is an official word (441)
            // and 「置為活動狀態」 an official phrase (325), but official text never negates the
            // second with the first — the negative form is 「無法為活動狀態」.
            lang: "zh-Hant",
            banned: "不會置為",
            unless_followed_by: &[],
            require_before: &[],
            official: "無法為活動狀態",
            evidence: "無法為活動狀態 93 / 不會置為 0",
            probe_bad: "選擇 1 隻對方數碼寶貝，直到對方回合結束不會置為活動狀態",
            probe_good: "選擇 1 隻對方數碼寶貝，直到對方回合結束無法為活動狀態",
        },
        TermRule {
            // ＜Material Save＞ names what it saves by the DigiXros requirement line the card
            // prints. 「素材」 is the Japanese noun read straight into Chinese; both scripts write
            // the requirement instead.
            lang: "zh-Hant",
            banned: "合體素材",
            unless_followed_by: &[],
            require_before: &[],
            official: "數碼合體條件",
            evidence: "數碼合體條件 23 / 合體素材 0",
            probe_bad: "選擇此數碼寶貝的合體素材進化元卡",
            probe_good: "選擇此數碼寶貝數碼合體條件中的進化元卡",
        },
        TermRule {
            lang: "zh-Hans",
            banned: "合体素材",
            unless_followed_by: &[],
            require_before: &[],
            official: "数码合体条件",
            evidence: "数码合体条件 21 / 合体素材 0",
            probe_bad: "选择此数码宝贝的合体素材进化源卡牌",
            probe_good: "选择此数码宝贝数码合体条件中的进化源卡牌",
        },
        TermRule {
            // A Tamer's classifier. zh-Hant counts Tamers with 隻 (49) and zh-Hans with 张 (107);
            // 只 is the zh-Hant classifier's simplified character, which is how it got here.
            lang: "zh-Hans",
            banned: "只驯兽师",
            unless_followed_by: &[],
            require_before: &[],
            official: "张驯兽师",
            evidence: "1张驯兽师 102 / 1只驯兽师 0",
            probe_bad: "选择要置于我方 1 只驯兽师的下方的进化源卡牌",
            probe_good: "选择要置于我方 1 张驯兽师的下方的进化源卡牌",
        },
        TermRule {
            // ＜Save＞ / ＜Material Save＞: 保存 is the official zh-Hans word (159) and the zh-Hant
            // one is 儲存 (163) — a mirror pair, so the simplified half reads as correct on its own
            // and only the slot says otherwise.
            lang: "zh-Hant",
            banned: "保存",
            unless_followed_by: &[],
            require_before: &[],
            official: "儲存",
            evidence: "儲存 163 / 保存 0",
            probe_bad: "選擇 1 隻你的馴獸師，將保存的進化元卡放置在其下面",
            probe_good: "選擇 1 隻你的馴獸師，將儲存的進化元卡放置在其下面",
        },
    ];

    /// Every rule that `text` breaks in slot `lang`, as `(rule index, )` — the scan is a plain
    /// substring walk so one prompt can break several rules and one rule several times.
    fn term_hits(lang: &str, text: &str) -> Vec<usize> {
        let mut out = Vec::new();
        for (k, rule) in TERM_RULES.iter().enumerate() {
            if rule.lang != lang {
                continue;
            }
            let mut from = 0usize;
            while let Some(rel) = text.get(from..).and_then(|t| t.find(rule.banned)) {
                let at = from + rel;
                let tail = text.get(at + rule.banned.len()..).unwrap_or("");
                // The quantity between the verb and the noun is the only thing allowed to sit in
                // between: 「獲得 1 記憶體」 and 「獲得記憶體」 are the same defect, 「獲得「【消滅
                // 時】記憶體+2」」 is not one at all.
                let head = text
                    .get(..at)
                    .unwrap_or("")
                    .trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ');
                let shaped = rule.require_before.is_empty()
                    || rule.require_before.iter().any(|w| head.ends_with(w));
                if shaped
                    && !rule
                        .unless_followed_by
                        .iter()
                        .any(|allowed| tail.starts_with(allowed))
                {
                    out.push(k);
                }
                from = at + rule.banned.len();
            }
        }
        out
    }

    /// The gate proper over labelled four-slot prompts. One line per (label, rule).
    fn term_offenders(prompts: &[(String, [String; 4])]) -> Vec<String> {
        let mut out = Vec::new();
        for (label, four) in prompts {
            for (text, lang) in four.iter().zip(PROMPT_LANGS) {
                for k in term_hits(lang, text) {
                    let r = &TERM_RULES[k];
                    out.push(format!(
                        "{label} [{}] «{}» — official writes «{}» ({})",
                        r.lang, r.banned, r.official, r.evidence
                    ));
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Production wording is cataloged; synthetic test fixtures have no official card face.
    fn all_authored_prompts() -> Vec<(String, [String; 4])> {
        crate::prompt_declarations()
            .iter()
            .map(|d| (d.owner.to_owned(), prompt_cells(&d.wording())))
            .collect()
    }

    /// A prompt writes the term the player reads on the card, in the language the
    /// player picked. Four review rounds passed with 「選項卡」 in 127 card files — a word official
    /// zh-Hant prints ZERO times — because nothing looked; the round that finally found it left
    /// nothing behind that would notice it coming back. This is that something.
    ///
    /// The bans are SLOT-scoped, which is the whole point: 「下方」 is correct zh-Hans (1516 例) and
    /// wrong zh-Hant (2 例 against 1557 for 「下面」); 「行动卡」 is the zh-Hant word with zh-Hans
    /// characters and official zh-Hans prints it zero times. A pool-wide grep cannot express that
    /// and would have to be either wrong or silent.
    ///
    /// What it cannot see: a wrong term nobody has written down yet (the table is a denylist, not
    /// a model of the language), a term inside `web/src/locales/*` (see [`TERM_RULES`]), and a
    /// prompt that is right about vocabulary and wrong about meaning.
    #[test]
    fn a_prompt_writes_the_official_term_for_its_language() {
        // Positive controls, one per rule, BEFORE the corpus walk: a needle typo'd into something
        // that matches nothing would otherwise leave this test green for the wrong reason.
        for (k, rule) in TERM_RULES.iter().enumerate() {
            let hits = term_hits(rule.lang, rule.probe_bad);
            assert!(
                hits.contains(&k),
                "rule {k} ({} «{}») did not catch its own positive probe {:?} — the needle no \
                 longer matches the wording it exists to ban",
                rule.lang,
                rule.banned,
                rule.probe_bad
            );
            // Negative control 1: the official wording trips NOTHING in that language.
            let clean = term_hits(rule.lang, rule.probe_good);
            assert!(
                clean.is_empty(),
                "rule(s) {clean:?} fired on the OFFICIAL wording {:?} for {} — the table is now \
                 banning the thing it is supposed to ask for",
                rule.probe_good,
                rule.lang
            );
            // Negative control 2: slot scoping. The same offending line in any OTHER language slot
            // must be ignored, or the gate is a pool-wide grep wearing a table.
            for other in PROMPT_LANGS {
                if other == rule.lang {
                    continue;
                }
                assert!(
                    !term_hits(other, rule.probe_bad).contains(&k),
                    "rule {k} ({} «{}») also fired in the [{other}] slot — bans must be \
                     slot-scoped: 「下方」 is correct zh-Hans and wrong zh-Hant",
                    rule.lang,
                    rule.banned
                );
            }
        }
        // Negative control 3: the truncation families accept the official suffix and reject a
        // DIFFERENT one, which is the distinction `unless_followed_by` exists to draw.
        assert!(term_hits("zh-Hans", "废弃区的选项卡牌 1 张").is_empty());
        assert!(!term_hits("zh-Hans", "废弃区的选项卡片 1 张").is_empty());
        assert!(term_hits("zh-Hans", "把数码蛋卡组最上方的卡置为进化源").is_empty());
        assert!(!term_hits("zh-Hans", "从废弃区将 1 张数码蛋卡放回").is_empty());
        assert!(
            term_hits(
                "zh-Hans",
                "“警视厅公共安全部网络犯罪科第11搜查队数码宝贝犯罪对策小组”的安防效果"
            )
            .is_empty()
        );

        let prompts = all_authored_prompts();
        assert!(!prompts.is_empty());
        let offenders = term_offenders(&prompts);
        assert!(
            offenders.is_empty(),
            "{} prompt term(s) that official text in that language never prints. Copy the wording \
             from `storage/cards.jsonl` (same language) or from `docs/official-terms.md`; if you \
             believe the ban itself is wrong, change the row in `TERM_RULES` and say why in the \
             spec — do not work around it: {offenders:#?}",
            offenders.len(),
        );
    }

    /// One card's official NAME per language, `""` when that language has no entry. Kept apart
    /// from [`PrintedText`] on purpose: the name gate asks "is this fragment anywhere on the card",
    /// this one asks "is this the card's NAME", and joining the fields would make every effect
    /// mention of some other card count as this card's name.
    type PrintedNames = std::collections::HashMap<String, [String; 4]>;

    fn printed_names_from(jsonl: &str) -> PrintedNames {
        #[derive(serde::Deserialize)]
        struct Loc {
            name: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Card {
            card_number: String,
            localizations: std::collections::HashMap<String, Loc>,
        }
        let mut out = PrintedNames::new();
        for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(card) = serde_json::from_str::<Card>(line) else {
                continue;
            };
            let mut names: [String; 4] = Default::default();
            for (slot, lang) in names.iter_mut().zip(PROMPT_LANGS) {
                if let Some(loc) = card.localizations.get(lang) {
                    *slot = loc.name.clone().unwrap_or_default();
                }
            }
            out.insert(card.card_number, names);
        }
        out
    }

    fn printed_names_at(path: &Path) -> PrintedNames {
        printed_names_from(&printed_corpus_at(path))
    }

    /// An explicit trait label does not refer to the card itself.
    fn english_self_name(text: &str, name: &str) -> bool {
        text.match_indices(name).any(|(at, _)| {
            let trait_reference = text[..at].ends_with('[')
                && text[at + name.len()..]
                    .strip_prefix("] trait")
                    .is_some_and(|rest| {
                        rest.chars()
                            .next()
                            .is_none_or(|c| !c.is_alphanumeric() && c != '_')
                    });
            !trait_reference
        })
    }

    fn localized_self_name(text: &str, name: &str, printed: &str) -> bool {
        fn punctuation(value: &str) -> String {
            value.replace('：', ":").replace('・', "·")
        }
        text.contains(name)
            || named_fragments(text).into_iter().any(|fragment| {
                printed.contains(&fragment) && punctuation(&fragment) == punctuation(name)
            })
    }

    #[test]
    fn self_names_distinguish_traits_and_require_printed_punctuation_variants() {
        assert!(!english_self_name(
            "Choose a card with the [Dawn] trait.",
            "Dawn"
        ));
        assert!(english_self_name(
            "Play [Dawn] and choose a card with the [Dawn] trait.",
            "Dawn"
        ));
        assert!(english_self_name("[Dawn] traitorous", "Dawn"));
        assert!(localized_self_name(
            "「Alpha:Arm」",
            "Alpha：Arm",
            "Play 「Alpha:Arm」."
        ));
        assert!(!localized_self_name(
            "「Alpha:Arm」",
            "Alpha：Arm",
            "Play 「Alpha：Arm」."
        ));
        assert!(!localized_self_name(
            "「Beta:Arm」",
            "Alpha：Arm",
            "Play 「Beta:Arm」."
        ));
        assert!(localized_self_name(
            "“黑客・審判”",
            "黑客·審判",
            "“黑客・審判”"
        ));
    }

    fn selfname_offenders(
        cards: &[(String, [String; 4])],
        names: &PrintedNames,
        printed: &PrintedText,
    ) -> (usize, Vec<(String, String)>) {
        let mut checked = 0;
        let mut offenders = Vec::new();
        for (number, four) in cards {
            let Some(official) = names.get(number) else {
                continue;
            };
            if official[0].is_empty() || !english_self_name(&four[0], &official[0]) {
                continue;
            }
            checked += 1;
            for i in 1..4 {
                let want = &official[i];
                if !want.is_empty()
                    && !localized_self_name(
                        &four[i],
                        want,
                        printed
                            .get(number)
                            .map(|face| face[i].as_str())
                            .unwrap_or(""),
                    )
                {
                    offenders.push((
                        number.clone(),
                        format!(
                            "{number} [{}] does not name {want}: {}",
                            PROMPT_LANGS[i], four[i]
                        ),
                    ));
                }
            }
        }
        (checked, offenders)
    }

    /// Self-name references retain each language’s spelling; trait references are separate.
    #[test]
    fn a_prompt_that_names_the_card_in_english_names_it_in_every_language() {
        // Positive control first: a synthetic card whose en slot names it and whose ja slot does
        // not is caught, in that slot only.
        let mut oracle = PrintedNames::new();
        oracle.insert(
            "ZZ1-001".to_string(),
            ["Foo".into(), "フー".into(), "福".into(), "福".into()],
        );
        let bad = [
            "Suspend Foo to draw?",
            "このテイマーをレスト？",
            "使福休息？",
            "使福休息？",
        ]
        .map(str::to_owned);
        let (checked, offenders) = selfname_offenders(
            &[("ZZ1-001".to_string(), bad.clone())],
            &oracle,
            &PrintedText::new(),
        );
        assert_eq!(checked, 1);
        assert_eq!(offenders.len(), 1, "{offenders:?}");
        assert!(offenders[0].1.contains("[ja]"), "{offenders:?}");
        // Negative control 1: every language names it → clean.
        let good = [
            "Suspend Foo to draw?",
            "「フー」をレスト？",
            "使「福」休息？",
            "使“福”休息？",
        ]
        .map(str::to_owned);
        let (checked, offenders) = selfname_offenders(
            &[("ZZ1-001".to_string(), good.clone())],
            &oracle,
            &PrintedText::new(),
        );
        assert_eq!((checked, offenders.len()), (1, 0), "{offenders:?}");
        // Negative control 2: the EN slot does not name the card → the rule does not fire, so a
        // prompt that deliberately says "this Digimon" in all four languages stays clean.
        let quiet = [
            "Suspend this Tamer?",
            "このテイマーをレスト？",
            "使此馴獸師休息？",
            "使此驯兽师休息？",
        ]
        .map(str::to_owned);
        let (checked, offenders) = selfname_offenders(
            &[("ZZ1-001".to_string(), quiet.clone())],
            &oracle,
            &PrintedText::new(),
        );
        assert_eq!((checked, offenders.len()), (0, 0), "{offenders:?}");
        // Negative control 3: a card the oracle does not know is skipped, not silently "clean" for
        // a reason the caller could mistake for a pass.
        let (checked, offenders) = selfname_offenders(
            &[("ZZ9-999".to_string(), bad.clone())],
            &oracle,
            &PrintedText::new(),
        );
        assert_eq!((checked, offenders.len()), (0, 0), "{offenders:?}");

        let dump = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/cards.jsonl"
        ));
        let names = printed_names_at(dump);
        assert!(
            names.len() > 1000,
            "storage/cards.jsonl parsed to only {} cards — the oracle has stopped looking like the dump",
            names.len()
        );
        let cards = authored_prompts(false);
        let (checked, offenders) = selfname_offenders(&cards, &names, &printed_text_at(dump));
        // A MEASUREMENT: 346 prompts name their own card in English today, out of 7,187 per-card
        // prompts. This is the number that goes to zero if the catalog or the en-name
        // trigger breaks, and a `> 0` floor would survive that.
        assert!(
            checked >= 300,
            "only {checked} prompt(s) name their own card in the en slot — the trigger has stopped \
             firing (346 when this floor was set)"
        );
        assert!(
            offenders.is_empty(),
            "localized self-name references disagree: {offenders:#?}"
        );
    }

    // ---- A bare bracket names the card, not a substring of it --------------------------------

    /// Which reading of a bracketed name a printed sentence asks for.
    ///
    /// §2-3-1-2 and §2-3-1-3 are two different questions, and two more readings put a bracketed
    /// word somewhere that is not a name at all. Japanese marks each of the four EXCEPT the first:
    /// the bare bracket is the unmarked default, which is what §2-3-1-2 says. So every reading but
    /// [`NameRead::Exact`] is recognised by an explicit marker, and a marker this scan cannot place
    /// fails the gate instead of falling through to "exact".
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum NameRead {
        /// 「X」 standing alone — the card whose name IS X (§2-3-1-2).
        Exact,
        /// 名称に「X」を含む — a name HOLDING X (§2-3-1-3).
        Contains,
        /// 「X」の記述がある — X anywhere in the card's printed text (Q4519). Not a name read.
        InText,
        /// 特徴に「X」を持つ / 特徴「X」 / 特徴:タイプ「X」 — a trait, not a name.
        Trait,
        /// 〈ルール〉名称:「X」としても扱う — the card DECLARING an alias, not comparing one.
        RuleAlias,
    }

    /// Fullwidth forms folded onto their halfwidth twins, one char for one char.
    ///
    /// The dump prints BT10-067's NAME as 「ジャスティモン：クリティカルアーム」 and quotes the same
    /// name inside its own effect as 「ジャスティモン:クリティカルアーム」; six cards write the
    /// brackets themselves halfwidth (BT20-019 ｢シスタモン｣). Both sides of every comparison here
    /// are folded, so which form a card used stops mattering.
    fn fold_width(s: &str) -> String {
        s.chars()
            .map(|c| match c as u32 {
                o @ 0xFF01..=0xFF5E => char::from_u32(o - 0xFEE0).unwrap_or(c),
                0xFF61 => '。',
                0xFF62 => '「',
                0xFF63 => '」',
                0xFF64 => '、',
                0xFF65 => '・',
                _ => c,
            })
            .collect()
    }

    /// A card whose printed Japanese name happens to be spelled in ASCII. One card, named 「K」;
    /// every other printed name carries kana or kanji, which is what lets a leftover English
    /// needle be recognised by its alphabet alone.
    const ASCII_PRINTED_NAMES: &[&str] = &["K"];

    /// Whether `needle` could be a printed Japanese name at all. An English name is not a smaller
    /// mistake than a misspelt one: it names no card, so the comparison answers nothing.
    fn writes_a_name(needle: &str) -> bool {
        !needle.is_ascii() || ASCII_PRINTED_NAMES.contains(&needle)
    }

    /// The dump, folded and keyed by card number.
    struct NameOracle {
        /// Card number → its Japanese effect ∪ inherited ∪ security text.
        ja_text: std::collections::HashMap<String, String>,
    }

    impl NameOracle {
        /// The Japanese strings a 記述 token could mean. A token is written in the Japanese the
        /// face prints (ADR-0015), so it means itself and nothing translates it; an ASCII token is
        /// a leftover English one and means nothing — the caller reports it.
        fn candidates(&self, token: &str) -> Vec<String> {
            if token.is_ascii() {
                return Vec::new();
            }
            vec![token.to_string()]
        }
    }

    /// Cards whose Japanese face the dump transcribes with a wrong character, and what it should
    /// be. EX7-050 prints its digivolve line as 「ヤ―モン」 with U+2015 HORIZONTAL BAR where the
    /// card it names, ヤーモン, spells its own name with U+30FC — one mis-keyed character on the
    /// official page, not two different words. Applied when the oracle is built; a row whose wrong
    /// spelling is no longer in that card's text has been fixed upstream and must come off.
    const CORPUS_TYPOS: &[(&str, &str, &str)] = &[("EX7-050", "ヤ―モン", "ヤーモン")];

    /// The same defect on the NAME cell: `(number, what the dump spells, what the card prints)`.
    ///
    /// Two shapes, both measured against the rest of the pool rather than guessed. A hiragana べ
    /// inside an otherwise-katakana name — four cards whose every other printing spells the same
    /// name ベ. And ASCII `:` / `&` where 150 other names use ： / ＆; four of the seven have a
    /// full-width twin under the same name, and the other three are the same punctuation in the
    /// same position. Mixed kana is NOT folded wholesale: もんざえモン is how the card is printed.
    const NAME_CORPUS_TYPOS: &[(&str, &str, &str)] = &[
        ("BT1-002", "べビドモン", "ベビドモン"),
        ("BT6-021", "モドキべタモン", "モドキベタモン"),
        ("BT7-044", "べタモン", "ベタモン"),
        ("BT8-088", "本宮大輔&一乗寺賢", "本宮大輔＆一乗寺賢"),
        (
            "BT12-083",
            "アレスタードラモン:スペリオルモード",
            "アレスタードラモン：スペリオルモード",
        ),
        (
            "BT12-112",
            "シャウトモンX7:スペリオルモード",
            "シャウトモンX7：スペリオルモード",
        ),
        (
            "EX2-038",
            "ジャスティモン:ブリッツアーム",
            "ジャスティモン：ブリッツアーム",
        ),
        ("EX4-063", "李健良&李小春", "李健良＆李小春"),
        ("ST2-04", "べアモン", "ベアモン"),
        ("ST9-03", "べタモン", "ベタモン"),
        (
            "ST23-13",
            "天馬トモロウ&沢城キョウ",
            "天馬トモロウ＆沢城キョウ",
        ),
        (
            "ST23-14",
            "咲夜レーナ&久遠寺マコト",
            "咲夜レーナ＆久遠寺マコト",
        ),
    ];

    /// These sentences put the containment predicate on a bracket whose FIELD marker sits in an
    /// earlier clause, so the marker is not adjacent and the rules below cannot see it. They read
    /// name containment, written out rather than reached by a proximity window:
    /// BT10-067 「「ジャスティモン:クリティカルアーム」以外の「ジャスティモン」を含むカード」,
    /// EX4-061 / EX13-067 「…名称に、「グレイモン」を含むなら…、「ガルルモン」を含むなら…」.
    const ELIDED_NAME_CONTAINS: &[(&str, &str)] = &[
        ("BT10-067", "ジャスティモン"),
        ("EX4-061", "ガルルモン"),
        ("EX13-067", "ガルルモン"),
    ];

    /// A run of bracketed names reads as one clause when the brackets are joined by these —
    /// alternatives, so a clause marker after the run covers every name in it. `+`, `×` and `&`
    /// are NOT here: they join different requirement SLOTS (a DNA line's two sources, an
    /// Assembly's cards), each read on its own — 「A」+「B」の記述がある reads A bare and B in text.
    const CHAIN_SEPARATORS: [char; 5] = ['/', 'か', '・', '、', 'と'];
    /// One more way a run of brackets shares a clause marker, written out rather than reached by a
    /// proximity window: 特徴に「A」を持たず、「B」を持つ (EX7-073) puts the 特徴 head before a
    /// NEGATED first slot, so the second slot's marker is the same one, five characters further
    /// back. The joiner is a literal, so only this shape chains.
    const NEGATED_CHAIN: &str = "」を持たず、";
    /// Heads that put the bracket on a TRAIT rather than a name.
    const TRAIT_HEADS: [&str; 7] = [
        "特徴に",
        "特徴",
        "特徴:",
        "タイプ",
        "《特徴",
        "属性",
        "形態",
    ];
    /// Heads that name the NAME field for a containment predicate.
    const NAME_FIELD_HEADS: [&str; 2] = ["名称に", "カード名に"];
    /// Heads of a (Rule) alias declaration.
    const ALIAS_HEADS: [&str; 3] = ["名称は", "名称:", "デジクロスで"];

    /// The bracket run around `[start, end)`, extended over `CHAIN_SEPARATORS` on both sides so a
    /// clause's marker is read once for every name in it (名称に「A」/「B」を含む covers B too).
    fn bracket_chain(text: &[char], start: usize, end: usize) -> (usize, usize) {
        let mut ls = start;
        loop {
            let plain = ls >= 2 && CHAIN_SEPARATORS.contains(&text[ls - 1]) && text[ls - 2] == '」';
            let negated: Vec<char> = NEGATED_CHAIN.chars().collect();
            let joined = ls >= negated.len() && text[ls - negated.len()..ls] == negated[..];
            let close = if plain {
                ls - 2
            } else if joined {
                ls - negated.len()
            } else {
                break;
            };
            let Some(open) = text[..close].iter().rposition(|c| *c == '「') else {
                break;
            };
            if text[open + 1..close].contains(&'」') {
                break;
            }
            ls = open;
        }
        let mut rs = end;
        loop {
            let joined = text
                .get(rs)
                .is_some_and(|c| CHAIN_SEPARATORS.contains(c) && text.get(rs + 1) == Some(&'「'));
            if !joined {
                break;
            }
            let Some(close) = text[rs + 2..].iter().position(|c| *c == '」') else {
                break;
            };
            rs = rs + 2 + close + 1;
        }
        (ls, rs)
    }

    /// Which reading the clause around a bracket run asks for. `Err` carries the sentence — a
    /// marker this cannot place is a parse rule to add, never a reading to guess.
    fn place_read(
        number: &str,
        token: &str,
        text: &[char],
        ls: usize,
        rs: usize,
        elided: &[(&str, &str)],
    ) -> Result<NameRead, String> {
        let head: String = text[ls.saturating_sub(8)..ls].iter().collect();
        let head = head.trim_end_matches(['、', ',']);
        let tail: String = text[rs..text.len().min(rs + 16)].iter().collect();
        let trait_head = TRAIT_HEADS.iter().any(|h| head.ends_with(h));
        let unreadable = || {
            let from = ls.saturating_sub(24);
            let to = text.len().min(rs + 24);
            let quote: String = text[from..to].iter().collect();
            format!(
                "{number}: 「{token}」 sits in a sentence this gate has no rule for — «{}»",
                quote.replace('\n', "⏎")
            )
        };
        if tail.starts_with("の記述") {
            return Ok(NameRead::InText);
        }
        if tail.starts_with("を含むものとしても扱う")
            || tail.starts_with("としても扱う")
            || tail.starts_with("として扱う")
        {
            return Ok(NameRead::RuleAlias);
        }
        if tail.starts_with("を名称に含む") {
            return Ok(NameRead::Contains);
        }
        if tail.starts_with("を含") {
            if trait_head {
                return Ok(NameRead::Trait);
            }
            if NAME_FIELD_HEADS.iter().any(|h| head.ends_with(h))
                || elided.contains(&(number, token))
            {
                return Ok(NameRead::Contains);
            }
            return Err(unreadable());
        }
        if tail.starts_with("を持") {
            if trait_head {
                return Ok(NameRead::Trait);
            }
            // 進化元に「X」を持つ — "with [X] in its digivolution cards" is a NAME, not a trait.
            if head.ends_with("進化元に") {
                return Ok(NameRead::Exact);
            }
            // Some faces omit 特徴 before a trait list followed by を持つ.
            static PRINTED_TRAITS: std::sync::OnceLock<std::collections::HashSet<String>> =
                std::sync::OnceLock::new();
            if PRINTED_TRAITS
                .get_or_init(|| {
                    printed_ja_types()
                        .into_values()
                        .flatten()
                        .chain(cell_words().into_iter().map(str::to_string))
                        .collect()
                })
                .contains(token)
            {
                return Ok(NameRead::Trait);
            }
            return Err(unreadable());
        }
        if trait_head {
            return Ok(NameRead::Trait);
        }
        // A head that already named the NAME field cannot fall through to the unmarked reading —
        // whatever follows, the sentence has said which field it is asking about. 名称に「X」以外の
        // is the containment predicate negated ("without [X] in its name"); anything else is a
        // sentence shape to add here, not one to guess at.
        if NAME_FIELD_HEADS.iter().any(|h| head.ends_with(h)) {
            if tail.starts_with("以外") {
                return Ok(NameRead::Contains);
            }
            return Err(unreadable());
        }
        if ALIAS_HEADS.iter().any(|h| head.ends_with(h)) {
            return Ok(NameRead::RuleAlias);
        }
        Ok(NameRead::Exact)
    }

    /// BT20-081 「〔ジョグレス〕「フェンリルガモン」+「パルスモン」の記述がある黄のLv.6」: the marker
    /// after the second slot must not reach the first.
    #[test]
    fn a_slot_joiner_does_not_carry_a_marker_across() {
        let text = "〔ジョグレス〕「フェンリルガモン」+「パルスモン」の記述がある黄のLv.6:コスト0";
        assert_eq!(
            name_reads("BT20-081", text, "フェンリルガモン").expect("readable"),
            vec![NameRead::Exact]
        );
        assert_eq!(
            name_reads("BT20-081", text, "パルスモン").expect("readable"),
            vec![NameRead::InText]
        );
    }

    /// Every occurrence of 「token」 in `text`, placed. Empty when the name is not quoted at all.
    fn name_reads(number: &str, text: &str, token: &str) -> Result<Vec<NameRead>, String> {
        name_reads_with(number, text, token, ELIDED_NAME_CONTAINS)
    }

    /// [`name_reads`] with the elision list given explicitly, so the staleness check can ask what
    /// the sentences read WITHOUT it.
    fn name_reads_with(
        number: &str,
        text: &str,
        token: &str,
        elided: &[(&str, &str)],
    ) -> Result<Vec<NameRead>, String> {
        Ok(name_reads_at(number, text, token, elided)?
            .into_iter()
            .map(|(_, read)| read)
            .collect())
    }

    /// [`name_reads`] keeping each occurrence's CHAR offset, so a caller can ask what one
    /// particular clause of the face says rather than what the face says anywhere.
    fn name_reads_at(
        number: &str,
        text: &str,
        token: &str,
        elided: &[(&str, &str)],
    ) -> Result<Vec<(usize, NameRead)>, String> {
        let text: Vec<char> = text.chars().collect();
        let tok: Vec<char> = token.chars().collect();
        let mut out = Vec::new();
        let mut i = 0usize;
        while i + tok.len() + 2 <= text.len() {
            if text[i] == '「'
                && text[i + 1..i + 1 + tok.len()] == tok[..]
                && text[i + 1 + tok.len()] == '」'
            {
                let (ls, rs) = bracket_chain(&text, i, i + tok.len() + 2);
                out.push((i, place_read(number, token, &text, ls, rs, elided)?));
            }
            i += 1;
        }
        Ok(out)
    }

    /// Parse the dump into the oracle. A malformed line is skipped: a card the parse loses is a
    /// card missing from the oracle, and a missing card fails closed below.
    fn name_oracle_from(jsonl: &str, typos: &[(&str, &str, &str)]) -> NameOracle {
        #[derive(serde::Deserialize)]
        struct Loc {
            effect: Option<String>,
            inherited_effect: Option<String>,
            security_effect: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Card {
            card_number: String,
            localizations: std::collections::HashMap<String, Loc>,
        }
        let mut oracle = NameOracle {
            ja_text: std::collections::HashMap::new(),
        };
        for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(card) = serde_json::from_str::<Card>(line) else {
                continue;
            };
            if let Some(ja) = card.localizations.get("ja") {
                let text = [&ja.effect, &ja.inherited_effect, &ja.security_effect]
                    .into_iter()
                    .flatten()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n");
                let mut text = fold_width(&text);
                for (number, wrong, right) in typos {
                    if *number == card.card_number {
                        text = text.replace(wrong, right);
                    }
                }
                oracle.ja_text.insert(card.card_number, text);
            }
        }
        oracle
    }

    /// The oracle from disk. Unreadable is fatal, not empty — the honest failure is "the gate
    /// could not load its evidence".
    fn name_oracle() -> NameOracle {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../storage/cards.jsonl");
        let text = printed_corpus_at(Path::new(path));
        let oracle = name_oracle_from(&text, CORPUS_TYPOS);
        assert!(
            oracle.ja_text.len() > 4000,
            "storage/cards.jsonl parsed to only {} cards — the oracle has stopped looking like the dump",
            oracle.ja_text.len()
        );
        oracle
    }

    /// After the oracle identifies a trait, only its bracket chain's own tail sets its mode.
    fn trait_contains_at(text: &[char], at: usize, token_len: usize) -> bool {
        let (_, end) = bracket_chain(text, at, at + token_len + 2);
        text[end..].starts_with(&['を', '含', 'む'])
    }

    #[test]
    fn adjacent_trait_modes_stay_on_their_own_occurrence() {
        for (text, expected) in [
            ("特徴に「竜」を持つか特徴に「竜」を含む", [false, true]),
            ("特徴に「竜」を含むか特徴に「竜」を持つ", [true, false]),
        ] {
            let chars: Vec<char> = text.chars().collect();
            let reads = name_reads_at("fixture", text, "竜", &[]).unwrap();
            let modes: Vec<bool> = reads
                .iter()
                .map(|(at, read)| {
                    assert_eq!(*read, NameRead::Trait);
                    trait_contains_at(&chars, *at, 1)
                })
                .collect();
            assert_eq!(modes, expected);
            assert!(!modes.iter().all(|contains| *contains));
            assert!(!modes.iter().all(|contains| !contains));
        }
        for separator in CHAIN_SEPARATORS {
            let text =
                format!("特徴に「竜」{separator}「獣」を持つか特徴に「竜」{separator}「獣」を含む");
            let chars: Vec<char> = text.chars().collect();
            for token in ["竜", "獣"] {
                let reads = name_reads_at("fixture", &text, token, &[]).unwrap();
                let modes: Vec<bool> = reads
                    .iter()
                    .map(|(at, read)| {
                        assert_eq!(*read, NameRead::Trait);
                        trait_contains_at(&chars, *at, 1)
                    })
                    .collect();
                assert_eq!(modes, [false, true], "{text}: {token}");
            }
        }
    }

    fn declared_read_matches(reads: &[NameRead], expected: NameRead) -> bool {
        !reads.is_empty() && reads.iter().all(|read| *read == expected)
    }

    #[test]
    fn mixed_name_modes_require_an_exact_occurrence() {
        let text = "名称に「アンゴラモン」を含むか、進化元に「アンゴラモン」を持つ";
        let reads = name_reads("BT10-102", text, "アンゴラモン").unwrap();
        assert_eq!(reads, [NameRead::Contains, NameRead::Exact]);
        for expected in [NameRead::Exact, NameRead::Contains] {
            assert!(!declared_read_matches(&reads, expected));
        }
        assert!(declared_read_matches(&reads[0..1], NameRead::Contains));
        assert!(!declared_read_matches(&reads[0..1], NameRead::Exact));
        assert!(declared_read_matches(&reads[1..2], NameRead::Exact));
        assert!(!declared_read_matches(&reads[1..2], NameRead::Contains));
        assert!(!declared_read_matches(&[], NameRead::Exact));
    }

    #[test]
    fn declared_queries_match_their_printed_clause() {
        use crate::card_query::{QueryKind, query_declarations};
        let oracle = name_oracle();
        let mut findings = Vec::new();
        for query in query_declarations() {
            let card = query.card();
            let text = match query.clause() {
                crate::QueryClause::Effect(id) => card
                    .effect_texts
                    .iter()
                    .find(|text| text.id == id)
                    .map(|text| text.text.ja.as_ref()),
                crate::QueryClause::PrintedOccurrence(_) => {
                    oracle.ja_text.get(card.number).map(String::as_str)
                }
            };
            let Some(text) = text else {
                findings.push(format!(
                    "{}: missing clause {:?}",
                    query.key(),
                    query.clause()
                ));
                continue;
            };
            let text = fold_width(text);
            for token in query.tokens() {
                let token = fold_width(token);
                let reads = if token == "≪セーブ≫" {
                    text.match_indices("≪セーブ≫の記述")
                        .map(|(at, _)| (text[..at].chars().count(), NameRead::InText))
                        .collect()
                } else {
                    match name_reads_at(card.number, &text, &token, ELIDED_NAME_CONTAINS) {
                        Ok(reads) => reads,
                        Err(error) => {
                            findings.push(format!("{}: {}", query.key(), error));
                            continue;
                        }
                    }
                };
                let reads = match query.clause() {
                    crate::QueryClause::Effect(_) => reads,
                    crate::QueryClause::PrintedOccurrence(index) => {
                        let Some(&read) = reads.get(index) else {
                            findings.push(format!("{}: missing occurrence {index}", query.key()));
                            continue;
                        };
                        vec![read]
                    }
                };
                let expected = match query.kind() {
                    QueryKind::Name(crate::NameMatch::Exact) => NameRead::Exact,
                    QueryKind::Name(crate::NameMatch::Contains) => NameRead::Contains,
                    QueryKind::Trait(_) => NameRead::Trait,
                    QueryKind::Text => NameRead::InText,
                };
                if !declared_read_matches(
                    &reads.iter().map(|(_, read)| *read).collect::<Vec<_>>(),
                    expected,
                ) {
                    findings.push(format!(
                        "{}: {:?}({}) differs from {:?} in {:?}",
                        query.key(),
                        query.kind(),
                        query.token(),
                        reads,
                        query.clause()
                    ));
                }
                if let QueryKind::Trait(mode) = query.kind() {
                    let chars: Vec<char> = text.chars().collect();
                    if reads.iter().any(|(at, _)| {
                        trait_contains_at(&chars, *at, token.chars().count())
                            != (mode == crate::TraitMatch::Contains)
                    }) {
                        findings.push(format!("{}: trait read mode differs", query.key()));
                    }
                }
            }
        }
        assert!(
            findings.is_empty(),
            "compiled query findings: {findings:#?}"
        );
    }

    // ---- A card's name is the name printed on it ----------------------------------------------

    /// Every card in the dump as number → the Japanese name it prints, exactly as transcribed.
    fn dump_japanese_names(jsonl: &str) -> std::collections::HashMap<String, String> {
        #[derive(serde::Deserialize)]
        struct Loc {
            name: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Card {
            card_number: String,
            localizations: std::collections::HashMap<String, Loc>,
        }
        let mut out = std::collections::HashMap::new();
        for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(card) = serde_json::from_str::<Card>(line) else {
                continue;
            };
            if let Some(name) = card.localizations.get("ja").and_then(|l| l.name.as_ref()) {
                out.insert(card.card_number, name.trim().to_string());
            }
        }
        out
    }

    /// The printed names of the §4-21 TOKENS, which have no dump row because they are not cards.
    /// Read from the four-language table the battle view already shows the player, so the engine
    /// and the screen cannot end up calling one token two things.
    fn token_japanese_names() -> std::collections::HashMap<String, String> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../web/src/lib/token-names.json"
        );
        let Ok(text) = std::fs::read_to_string(path) else {
            panic!("{path} is unreadable — refusing to pass a gate whose evidence is missing");
        };
        let Ok(table) = serde_json::from_str::<
            std::collections::HashMap<String, std::collections::HashMap<String, String>>,
        >(&text) else {
            panic!("{path} is not the four-language name table this gate reads");
        };
        table
            .into_iter()
            .filter_map(|(key, row)| Some((key, row.get("ja")?.clone())))
            .collect()
    }

    /// The token table feeds [`printed_japanese_names`], so a row that names nothing widens every
    /// name gate by one string nobody can reach. Each row must be some card file's printed name —
    /// the same "every row must still hit" rule [`NAME_CORPUS_TYPOS`] is held to.
    #[test]
    fn every_token_name_row_names_a_card_file() {
        let rows = token_japanese_names();
        assert!(
            rows.len() > 20,
            "the token table parsed to only {} row(s)",
            rows.len()
        );
        let printed: std::collections::HashSet<_> = crate::cards::all_cards()
            .into_iter()
            .map(|card| card.name)
            .collect();
        let stale: Vec<String> = rows
            .iter()
            .filter(|(_, ja)| !printed.contains(ja.as_str()))
            .map(|(key, ja)| {
                format!("{key}: 「{ja}」 is no card file's printed name — the row is stale")
            })
            .collect();
        assert!(
            stale.is_empty(),
            "{} stale token row(s) of {}: {stale:#?}",
            stale.len(),
            rows.len()
        );
        println!("{} token name rows checked", rows.len());
    }

    /// What one run of the printed-name gate saw.
    struct PrintedNameVerdict {
        offenders: Vec<String>,
        /// How many card files were compared at all — a scan matching nothing passes silently.
        checked: usize,
    }

    /// The whole verdict as a pure function, so a control can hand it a source with one name
    /// changed and watch it bite.
    fn printed_name_offenders(
        names: &[(String, String)],
        dump: &std::collections::HashMap<String, String>,
        tokens: &std::collections::HashMap<String, String>,
        typos: &[(&str, &str, &str)],
    ) -> PrintedNameVerdict {
        let mut offenders = Vec::new();
        let mut checked = 0usize;
        let mut corrected = vec![false; typos.len()];
        for (number, written) in names {
            let token = tokens.get(number.as_str());
            let Some(raw) = dump.get(number.as_str()).or(token) else {
                offenders.push(format!(
                    "{number}: neither storage/cards.jsonl nor the token table names this card"
                ));
                continue;
            };
            let mut printed = raw.clone();
            for (i, (n, wrong, right)) in typos.iter().enumerate() {
                if *n == number.as_str() && printed == *wrong {
                    printed = (*right).to_string();
                    corrected[i] = true;
                }
            }
            checked += 1;
            if *written != printed {
                offenders.push(format!(
                    "{number}: the card file says 「{written}」, the card prints 「{printed}」"
                ));
            }
        }
        offenders.extend(
            typos
                .iter()
                .zip(&corrected)
                .filter(|(_, used)| !**used)
                .map(|((number, wrong, right), _)| {
                    format!(
                        "name-correction {number} 「{wrong}」→「{right}」 corrected no card — either \
                         the dump was fixed upstream or the number is wrong, and either way the \
                         row must come off"
                    )
                }),
        );
        PrintedNameVerdict { offenders, checked }
    }

    #[test]
    fn a_cards_name_is_its_printed_japanese_name() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../storage/cards.jsonl");
        let text = printed_corpus_at(Path::new(path));
        let dump = dump_japanese_names(&text);
        assert!(
            dump.len() > 4000,
            "the dump parsed to only {} Japanese names — it has stopped looking like the dump",
            dump.len()
        );
        let seen = printed_name_offenders(
            &crate::cards::all_cards()
                .into_iter()
                .map(|card| (card.number.to_owned(), card.name.to_owned()))
                .collect::<Vec<_>>(),
            &dump,
            &token_japanese_names(),
            NAME_CORPUS_TYPOS,
        );
        assert!(
            seen.checked > 3900,
            "only {} card file(s) were compared against a printed name — the scan has stopped \
             matching and every assertion below is passing vacuously",
            seen.checked
        );
        assert!(
            seen.offenders.is_empty(),
            "{} card(s) do not carry their printed Japanese name ({} cards checked). §2-3-1-2 / \
             §2-3-1-3 compare the name PRINTED on the card, and the Japanese print is the one that \
             decides (`crates/engine-core/AGENTS.md` source priority): {:#?}",
            seen.offenders.len(),
            seen.checked,
            seen.offenders
        );
        println!("{} cards checked", seen.checked);
    }

    fn declared_aliases(def: &crate::CardDef) -> [(&'static str, &'static [&'static str]); 4] {
        [
            ("also_named", def.also_named),
            ("also_having", def.also_having),
            ("revealed_also_named", def.revealed_also_named),
            ("xros_also_named", def.xros_also_named),
        ]
    }

    fn declared_name_fields() -> Vec<(&'static str, &'static str, &'static str)> {
        let mut out = Vec::new();
        for query in crate::query_declarations() {
            if matches!(query.kind(), crate::card_query::QueryKind::Name(_)) {
                out.push((query.card().number, query.key(), query.token()));
            }
        }
        for rename in crate::rename_declarations() {
            out.push((rename.card().number, "rename", rename.token()));
        }
        for def in super::all_cards() {
            let mut add = |field, token| out.push((def.number, field, token));
            add("name", def.name);
            if let Some(dual) = &def.dual {
                add("name", dual.name);
            }
            for (field, names) in declared_aliases(def) {
                for name in names {
                    add(field, *name);
                }
            }
            for req in def.digivolve {
                for (field, name) in [
                    ("name", req.name),
                    ("name_exact", req.name_exact),
                    ("under_name", req.under_name),
                ] {
                    if let Some(name) = name {
                        add(field, name);
                    }
                }
            }
            for line in def.conditional_digivolve_from {
                if let Some(name) = line.from_name {
                    add("from_name", name);
                }
                if let Some(name) = line.from_name_contains {
                    add("from_name_contains", name);
                }
            }
            for grant in def.digivolve_grants {
                add("into_name", grant.into_name);
            }
            for rule in def.assembly_treat_as {
                add("target_name", rule.target_name);
            }
            for name in def.blast_dna.iter().flatten() {
                add("blast_dna", name);
            }
            for rule in def.dna_treat_as {
                add("target_name", rule.target_name);
                if let Some(name) = rule.as_name {
                    add("as_name", name);
                }
            }
            for req in def.dna_card_reqs.iter().flatten().flatten() {
                match req {
                    crate::DnaCardReq::Is(name) | crate::DnaCardReq::Contains(name) => {
                        add("dna", name)
                    }
                    crate::DnaCardReq::InText(_) => {}
                }
            }
            if let Some(req) = &def.burst {
                add("return_tamer", req.return_tamer);
                add("from_name", req.from_name);
            }
            for req in def.app_fusion {
                add("link_card", req.link_card);
                add("from_name", req.from_name);
            }
            if let Some(req) = &def.link {
                if let Some(name) = req.name {
                    add("name", name);
                }
                if let Some(name) = req.name_exact {
                    add("name_exact", name);
                }
            }
            for property in def.properties {
                match property {
                    crate::Property::Partition { specs } => {
                        for spec in *specs {
                            if let Some(name) = spec.name {
                                add("partition", name);
                            }
                        }
                    }
                    crate::Property::Decode { spec } => {
                        if let Some(name) = spec.name {
                            add("decode", name);
                        }
                    }
                    _ => {}
                }
            }
            for spec in def.inherited_decode {
                if let Some(name) = spec.name {
                    add("decode", name);
                }
            }
            for req in def.digixros {
                for spec in req.materials {
                    match spec.name {
                        crate::NameRequirement::Any => {}
                        crate::NameRequirement::Exact(names)
                        | crate::NameRequirement::Contains(names) => {
                            for name in names {
                                add("xros", name);
                            }
                        }
                    }
                }
            }
            for absorption in def.effect_acquisitions {
                let crate::EffectDonors::Names(
                    crate::AbsorbedNames::Exact(names) | crate::AbsorbedNames::Contains(names),
                ) = absorption.donors
                else {
                    continue;
                };
                for name in names {
                    add("absorbed_names", name);
                }
            }
        }
        out
    }

    #[test]
    fn declared_names_use_printed_japanese_wording() {
        let oracle = name_oracle();
        let printed = printed_japanese_names();
        let names = printed_japanese_names_by_card();
        let mut offenders = Vec::new();
        let fields = declared_name_fields();
        assert!(fields.len() >= super::all_cards().len());
        for (number, field, value) in fields {
            if value.is_empty() {
                continue;
            }
            if !writes_a_name(value) && !printed.contains(value) {
                offenders.push(format!(
                    "{number}: {field}: {value:?} is not Japanese wording"
                ));
            } else if field != "also_having"
                && !is_printed_ace_alias(&names, number, field, value)
                && !printed.contains(value)
                && !oracle
                    .ja_text
                    .get(number)
                    .is_some_and(|text| text.contains(&format!("「{value}」")))
            {
                offenders.push(format!(
                    "{number}: {field}: {value:?} has no printed source"
                ));
            }
        }
        assert!(offenders.is_empty(), "declared names: {offenders:#?}");
    }

    fn printed_japanese_names_by_card() -> std::collections::HashMap<String, String> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../storage/cards.jsonl");
        let text = printed_corpus_at(Path::new(path));
        let mut dump = dump_japanese_names(&text);
        for (number, wrong, right) in NAME_CORPUS_TYPOS {
            if dump.get(*number).is_some_and(|n| n == wrong) {
                dump.insert((*number).to_string(), (*right).to_string());
            }
        }
        dump
    }

    /// §2-3-1-4 permits only this card's printed ACE-stripped name as an unscoped alias.
    fn is_printed_ace_alias(
        names: &std::collections::HashMap<String, String>,
        number: &str,
        field: &str,
        alias: &str,
    ) -> bool {
        field == "also_named"
            && names
                .get(number)
                .is_some_and(|name| name.ends_with("ACE") && crate::base_name(name) == alias)
    }

    #[test]
    fn ace_alias_source_is_the_same_cards_printed_name() {
        let names = std::collections::HashMap::from([
            ("T-ACE".to_owned(), "架空モン -絆-ACE".to_owned()),
            ("T-OTHER".to_owned(), "他モンACE".to_owned()),
            ("T-NON-ACE".to_owned(), "架空モンX抗体".to_owned()),
        ]);
        assert!(is_printed_ace_alias(
            &names,
            "T-ACE",
            "also_named",
            "架空モン -絆-"
        ));
        assert!(!is_printed_ace_alias(
            &names,
            "T-ACE",
            "also_named",
            "架空モン-絆-"
        ));
        assert!(!is_printed_ace_alias(
            &names,
            "T-ACE",
            "also_named",
            "不存在モン"
        ));
        assert!(!is_printed_ace_alias(
            &names,
            "T-ACE",
            "also_named",
            "他モン"
        ));
        assert!(!is_printed_ace_alias(
            &names,
            "T-MISSING",
            "also_named",
            "架空モン -絆-"
        ));
        assert!(!is_printed_ace_alias(
            &names,
            "T-NON-ACE",
            "also_named",
            "架空モン"
        ));
        assert!(!is_printed_ace_alias(
            &names,
            "T-ACE",
            "xros_also_named",
            "架空モン -絆-"
        ));
    }

    /// Every printed Japanese name in the pool — the dump, corrected, plus the token table.
    fn printed_japanese_names() -> std::collections::HashSet<String> {
        let dump = printed_japanese_names_by_card();
        let dual: serde_json::Value =
            serde_json::from_str(include_str!("../../data/dual-card-faces.json")).unwrap();
        let option_names = dual
            .as_object()
            .unwrap()
            .values()
            .map(|face| face["name"].as_str().unwrap().to_owned());
        dump.into_values()
            .chain(option_names)
            .chain(token_japanese_names().into_values())
            .collect()
    }

    /// The two faces whose Japanese print carries no 「X」として扱う line although the card answers
    /// to the other sister's name: the EN and JA localisations swap the pair, and Q1470 confirms
    /// the swap is deliberate rather than a misprint. Each card's header quotes the evidence.
    const ALIAS_WITHOUT_A_PRINTED_SENTENCE: &[(&str, &str)] = &[
        ("BT6-084", "シスタモン シエル"),
        ("BT7-083", "シスタモン シエル（覚醒）"),
    ];

    /// Whether one card's Japanese grants `alias`: a SENTENCE that both quotes the name and says
    /// として(も)扱う. Sentence-scoped because the line lists the names first and grants them at the
    /// end (「名称:「A」/「B」としても扱う。」), and because a card that merely READS a name in
    /// some other sentence grants nothing.
    fn grants_the_alias(ja: &str, alias: &str) -> bool {
        let quoted = format!("「{alias}」");
        ja.split('。')
            .any(|sentence| sentence.contains(&quoted) && sentence.contains('扱'))
    }

    /// §2-3-4-3/4: a card answers to a second name only because a printed line grants it —
    /// 「X」としても扱う. The name gate asks whether an alias is Japanese; it never asked whether
    /// the card says so, and an alias nothing prints is a rule this pool invented.
    ///
    /// One exemption that is itself printed: §2-3-1-4 takes ACE off the name, so an ACE card
    /// answers to its base name with no sentence at all.
    #[test]
    fn an_alias_is_a_name_the_card_prints_it_answers_to() {
        let oracle = name_oracle();
        let names = printed_japanese_names_by_card();
        let (mut checked, mut offenders) = (0usize, Vec::new());
        for def in super::all_cards() {
            let number = def.number;
            for (field, aliases) in declared_aliases(def) {
                for alias in aliases {
                    checked += 1;
                    if is_printed_ace_alias(&names, number, field, alias) {
                        continue;
                    }
                    if ALIAS_WITHOUT_A_PRINTED_SENTENCE
                        .iter()
                        .any(|(n, a)| *n == number && *a == *alias)
                    {
                        continue;
                    }
                    let prints = oracle
                        .ja_text
                        .get(number)
                        .is_some_and(|t| grants_the_alias(t, &fold_width(alias)));
                    if !prints {
                        offenders.push(format!(
                        "{number}: {field} answers to 「{alias}」, and the card's Japanese prints \
                         no 「{alias}」…として(も)扱 line granting it"
                    ));
                    }
                }
            }
        }
        assert!(
            checked > 100,
            "the scan read only {checked} alias value(s) — it has stopped matching"
        );
        assert!(
            offenders.is_empty(),
            "{} alias(es) with no printed source ({checked} checked): {offenders:#?}",
            offenders.len()
        );
        println!("{checked} alias values checked");
    }

    /// Both halves of the alias rule on a card nobody prints: a granted alias passes, an invented
    /// one is named. The live positive control is ST12-13, whose 「シスタモン シエル」 IS printed
    /// in a として扱う line — it goes through the gate above with the rest of the pool.
    #[test]
    fn the_alias_gate_wants_the_sentence_and_not_just_the_name() {
        assert!(grants_the_alias(
            "このカードの名称は「オメガモン」としても扱う。",
            "オメガモン"
        ));
        // The grant sits at the END of a list of names, far from the first one.
        assert!(grants_the_alias(
            "〈ルール〉名称:「氷見友樹」/「神原拓也」/「織本泉」としても扱う。",
            "氷見友樹"
        ));
        assert!(
            !grants_the_alias(
                "名称に「オメガモン」を含む自分のデジモンは進化できる。",
                "オメガモン"
            ),
            "a card that merely READS the name grants nothing"
        );
        assert!(
            !grants_the_alias(
                "名称に「オメガモン」を含む自分のデジモンは進化できる。名称は「アグモン」としても扱う。",
                "オメガモン"
            ),
            "the grant in the NEXT sentence is not this name's"
        );
        assert_eq!(crate::base_name("ワーガルルモンACE"), "ワーガルルモン");
        assert_eq!(crate::base_name("WarGarurumon ACE"), "WarGarurumon");
        assert_eq!(crate::base_name("オメガモン"), "オメガモン");
    }

    #[test]
    fn declared_renames_match_their_printed_clause() {
        let printed = printed_japanese_names();
        for rename in crate::rename_declarations() {
            assert!(
                printed.contains(rename.token()),
                "{}: unprinted rename",
                rename.card().number
            );
            let text = rename
                .card()
                .effect_texts
                .iter()
                .find(|text| text.id == rename.clause())
                .expect("rename clause exists");
            assert!(
                text.text
                    .ja
                    .contains(&format!("元々の名称「{}」", rename.token())),
                "{}: rename clause differs",
                rename.card().number
            );
        }
    }

    /// Full-width forms folded and hiragana raised to katakana — the two ways one Japanese name
    /// gets written two ways. Names that differ only here are the SAME name.
    fn one_spelling_key(s: &str) -> String {
        fold_width(s)
            .chars()
            .map(|c| match c as u32 {
                o @ 0x3041..=0x3096 => char::from_u32(o + 0x60).unwrap_or(c),
                _ => c,
            })
            .collect()
    }

    /// Names that normalise together but are not written the same way, as (number, name) pairs.
    fn one_spelling_offenders(names: &[(String, String)]) -> Vec<String> {
        let mut by_key: std::collections::HashMap<String, Vec<(&str, &str)>> =
            std::collections::HashMap::new();
        for (number, name) in names {
            by_key
                .entry(one_spelling_key(name))
                .or_default()
                .push((number, name));
        }
        let mut out: Vec<String> = by_key
            .values()
            .filter(|rows| rows.iter().any(|(_, n)| *n != rows[0].1))
            .map(|rows| {
                let mut spellings: Vec<String> = rows
                    .iter()
                    .map(|(number, name)| format!("{number} 「{name}」"))
                    .collect();
                spellings.sort();
                format!(
                    "one name, {} spellings: {}",
                    rows.len(),
                    spellings.join(" vs ")
                )
            })
            .collect();
        out.sort();
        out
    }

    #[test]
    fn a_japanese_name_has_one_spelling() {
        let names: Vec<_> = crate::cards::all_cards()
            .into_iter()
            .map(|card| (card.number.to_owned(), card.name.to_owned()))
            .collect();
        assert!(
            names.len() > 3900,
            "only {} card file(s) gave up a name — the scan has stopped matching",
            names.len()
        );
        let offenders = one_spelling_offenders(&names);
        assert!(
            offenders.is_empty(),
            "{} Japanese name(s) written two ways ({} names checked). A name is compared \
             character for character, so two spellings are two different cards to the engine: \
             {offenders:#?}",
            offenders.len(),
            names.len()
        );
        println!("{} names checked", names.len());
    }

    /// The two printed-name gates, held to a name that is wrong and to a name that is spelled a
    /// second way. Both mutations are one character.
    #[test]
    fn the_printed_name_gates_catch_a_wrong_name_and_a_second_spelling() {
        let dump = std::collections::HashMap::from([
            ("BT4-027".to_string(), "ガルムモン".to_string()),
            (
                "BT10-067".to_string(),
                "ジャスティモン:クリティカルアーム".to_string(),
            ),
        ]);
        let clean = printed_name_offenders(
            &[("BT4-027".to_string(), "ガルムモン".to_owned())],
            &dump,
            &std::collections::HashMap::new(),
            &[],
        );
        assert!(
            clean.offenders.is_empty() && clean.checked == 1,
            "the real name must pass: {:#?}",
            clean.offenders
        );
        // A name a Garurumon line WOULD accept, which the printed one does not.
        let wrong = printed_name_offenders(
            &[("BT4-027".to_string(), "ケンドガルルモン".to_owned())],
            &dump,
            &std::collections::HashMap::new(),
            &[],
        );
        assert!(
            wrong
                .offenders
                .iter()
                .any(|o| o.contains("ケンドガルルモン")),
            "a name the card does not print must fail: {:#?}",
            wrong.offenders
        );
        // A correction that corrects nothing is itself a finding.
        let stale = printed_name_offenders(
            &[("BT4-027".to_string(), "ガルムモン".to_owned())],
            &dump,
            &std::collections::HashMap::new(),
            &[("BT4-027", "ガルモン", "ガルムモン")],
        );
        assert!(
            stale
                .offenders
                .iter()
                .any(|o| o.contains("corrected no card")),
            "a stale correction must fail: {:#?}",
            stale.offenders
        );
        // Half-width against full-width: the same name, two spellings.
        let pair = one_spelling_offenders(&[
            (
                "BT10-067".to_string(),
                "ジャスティモン：クリティカルアーム".to_string(),
            ),
            (
                "T-TWIN".to_string(),
                "ジャスティモン:クリティカルアーム".to_string(),
            ),
        ]);
        assert!(
            pair.iter()
                .any(|o| o.contains("two spellings") || o.contains("spellings")),
            "a half-width twin must fail: {pair:#?}"
        );
        assert!(
            one_spelling_offenders(&[
                ("BT1-002".to_string(), "ベビドモン".to_string()),
                ("BT10-002".to_string(), "ベビドモン".to_string()),
            ])
            .is_empty(),
            "two cards spelling one name the same way are not a finding"
        );
    }

    // ---- A text condition is a text condition -------------------------------------------------

    /// What a site asks about a bracketed word, and therefore which sentence has to back it.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum TextSiteKind {
        /// `DigivolveReq { in_text: Some("X") }` — the same question, on a requirement line.
        DigivolveInText,
        /// `DigivolveReq { name: Some("X") }` — §2-3-1-3 名称に「X」を含む.
        DigivolveName,
        /// `DigivolveReq { name_exact: Some("X") }` — §2-3-1-2 the bare bracket.
        DigivolveNameExact,
        /// `LinkReq { in_text: Some("X") }` — the §10-1 [Link Condition]'s text read.
        LinkInText,
        /// `LinkReq { name: Some("X") }`.
        LinkName,
        /// `LinkReq { name_exact: Some("X") }`.
        LinkNameExact,
    }

    impl TextSiteKind {
        /// The reading the card's own sentence has to carry for this site to stand.
        fn wants(self) -> NameRead {
            match self {
                TextSiteKind::DigivolveInText | TextSiteKind::LinkInText => NameRead::InText,
                TextSiteKind::DigivolveName | TextSiteKind::LinkName => NameRead::Contains,
                TextSiteKind::DigivolveNameExact | TextSiteKind::LinkNameExact => NameRead::Exact,
            }
        }

        fn label(self) -> &'static str {
            match self {
                TextSiteKind::DigivolveInText => "digivolve in_text",
                TextSiteKind::DigivolveName => "digivolve name",
                TextSiteKind::DigivolveNameExact => "digivolve name_exact",
                TextSiteKind::LinkInText => "link in_text",
                TextSiteKind::LinkName => "link name",
                TextSiteKind::LinkNameExact => "link name_exact",
            }
        }

        fn sentence(self) -> &'static str {
            match self {
                TextSiteKind::DigivolveInText | TextSiteKind::LinkInText => "「X」の記述がある",
                TextSiteKind::DigivolveName | TextSiteKind::LinkName => "名称に「X」を含む",
                TextSiteKind::DigivolveNameExact | TextSiteKind::LinkNameExact => "a bare 「X」",
            }
        }
    }

    /// One place a card asks about a bracketed word by something other than a name helper.
    struct TextSite {
        /// The `fn` / `static` item holding it, for the failure message.
        function: String,
        kind: TextSiteKind,
        /// The printed Japanese comparison token.
        token: String,
    }

    fn requirement_text_sites(
        digivolve: &[crate::DigivolveReq],
        link: Option<&crate::LinkReq>,
    ) -> Vec<TextSite> {
        let mut sites = Vec::new();
        let mut add = |kind: TextSiteKind, token: Option<&str>| {
            if let Some(token) = token {
                sites.push(TextSite {
                    function: "requirement".into(),
                    kind,
                    token: token.into(),
                });
            }
        };
        for req in digivolve {
            add(
                TextSiteKind::DigivolveInText,
                req.in_text.map(crate::TextToken::as_str),
            );
            add(TextSiteKind::DigivolveName, req.name);
            add(TextSiteKind::DigivolveNameExact, req.name_exact);
        }
        if let Some(req) = link {
            add(
                TextSiteKind::LinkInText,
                req.in_text.map(crate::TextToken::as_str),
            );
            add(TextSiteKind::LinkName, req.name);
            add(TextSiteKind::LinkNameExact, req.name_exact);
        }
        sites
    }

    /// What one run of the text gate saw.
    struct TextVerdict {
        offenders: Vec<String>,
        /// Sites by kind, in [`TextSiteKind`] order, so a shape silently going to zero is visible.
        counts: [usize; 7],
    }

    impl TextVerdict {
        fn tally(&self) -> String {
            format!(
                "{} site(s) read: {} in-text predicate, {} digivolve in_text, {} digivolve name, \
                 {} digivolve name_exact, {} link in_text, {} link name, {} link name_exact",
                self.counts.iter().sum::<usize>(),
                self.counts[0],
                self.counts[1],
                self.counts[2],
                self.counts[3],
                self.counts[4],
                self.counts[5],
                self.counts[6]
            )
        }
    }

    fn text_declaration_offenders(
        declarations: &[(String, Vec<TextSite>)],
        oracle: &NameOracle,
    ) -> TextVerdict {
        let mut offenders = Vec::new();
        let mut counts = [0usize; 7];
        for (number, sites) in declarations {
            for site in sites {
                counts[match site.kind {
                    TextSiteKind::DigivolveInText => 1,
                    TextSiteKind::DigivolveName => 2,
                    TextSiteKind::DigivolveNameExact => 3,
                    TextSiteKind::LinkInText => 4,
                    TextSiteKind::LinkName => 5,
                    TextSiteKind::LinkNameExact => 6,
                }] += 1;
                let label = format!(
                    "{number} {}() {} \"{}\"",
                    site.function,
                    site.kind.label(),
                    site.token
                );
                // A NAME slot and a 記述 token alike write the printed Japanese, so nothing
                // translates either; an ASCII token is a leftover English one.
                let candidates = if site.kind.wants() == NameRead::InText {
                    let found = oracle.candidates(&fold_width(&site.token));
                    if found.is_empty() {
                        offenders.push(format!(
                            "{label}: the text token is not the Japanese the face prints"
                        ));
                        continue;
                    }
                    found
                } else {
                    if !writes_a_name(&site.token) {
                        offenders.push(format!(
                            "{label}: the slot is still an English name. §2-3-1-2 / §2-3-1-3 \
                             compare the printed Japanese name"
                        ));
                        continue;
                    }
                    vec![fold_width(&site.token)]
                };
                let Some(text) = oracle.ja_text.get(number.as_str()) else {
                    offenders.push(format!("{label}: {number} is not in storage/cards.jsonl"));
                    continue;
                };
                let mut present: Vec<(String, Vec<NameRead>)> = Vec::new();
                let mut failed = false;
                for ja in candidates {
                    match name_reads(number, text, &ja) {
                        Err(why) => {
                            offenders.push(format!("{label}: {why}"));
                            failed = true;
                        }
                        Ok(reads) if !reads.is_empty() => present.push((ja, reads)),
                        Ok(_) => {}
                    }
                }
                if failed {
                    continue;
                }
                if present.is_empty() {
                    offenders.push(format!(
                        "{label}: this card's Japanese face never quotes that name, so the site \
                         stands on nothing"
                    ));
                    continue;
                }
                let want = site.kind.wants();
                // ONE of the family's tokens has to be read the site's way — a two-token family
                // ([Dracomon] or [Examon]) is an OR, and a card naming only one of them is normal.
                if !present.iter().any(|(_, reads)| reads.contains(&want)) {
                    offenders.push(format!(
                        "{label}: the card's Japanese face reads that name as {:?}, and this site \
                         needs {}",
                        present
                            .iter()
                            .flat_map(|(_, reads)| reads.clone())
                            .collect::<Vec<_>>(),
                        site.kind.sentence()
                    ));
                }
            }
        }
        TextVerdict { offenders, counts }
    }

    /// Does this card's own printed Japanese show the ≪セーブ≫ icon? §4-23-1: anywhere on the face
    /// counts — a requirement line, a condition sentence, an effect, its own inherited box — and
    /// §4-23-3 does not ask the effect to be usable. §4-23-5 drops a keyword's annotation text;
    /// §4-23-4 makes ≪マテリアルセーブN≫ a different icon, which the exact token already excludes.
    fn face_prints_save(ja: &str) -> bool {
        crate::card_text::without_keyword_annotations(ja).contains("≪セーブ≫")
    }

    /// FACE → CODE for the ＜Save＞ flag. The flag is not a judgement call: it is whether the card's
    /// own Japanese prints the icon, so it is derived from the corpus rather than argued per card.
    #[test]
    fn prints_save_is_what_the_face_prints() {
        let oracle = name_oracle();
        let (mut printed, mut flagged, mut offenders) = (0usize, 0usize, Vec::new());
        for def in super::all_cards() {
            let number = def.number;
            let Some(ja) = oracle.ja_text.get(number) else {
                assert!(
                    def.token && !def.prints_save,
                    "{number} missing from official data"
                );
                continue;
            };
            let want = face_prints_save(ja);
            let got = def.prints_save;
            if want {
                printed += 1;
            }
            if got {
                flagged += 1;
            }
            if want != got {
                let stripped = crate::card_text::without_keyword_annotations(ja);
                let quote = stripped
                    .find("≪セーブ≫")
                    .map(|at| {
                        let (mut from, mut to) =
                            (at.saturating_sub(30), stripped.len().min(at + 30));
                        while from < at && !stripped.is_char_boundary(from) {
                            from += 1;
                        }
                        while to > at && !stripped.is_char_boundary(to) {
                            to -= 1;
                        }
                        stripped
                            .get(from..to)
                            .unwrap_or_default()
                            .replace('\n', "⏎")
                    })
                    .unwrap_or_else(|| "no ≪セーブ≫ on the face".to_string());
                offenders.push(format!(
                    "{number}: prints_save should be {want}, the file says {got} — «{quote}»"
                ));
            }
        }
        assert!(
            offenders.is_empty(),
            "{} ＜Save＞ flag(s) disagreeing with the printed face ({printed} cards print the icon, \
             {flagged} carry the flag): {offenders:#?}",
            offenders.len()
        );
        assert_eq!(printed, flagged);
        assert!(
            printed > 70,
            "only {printed} card(s) print ≪セーブ≫ — the corpus read has stopped working"
        );
    }

    /// The three exclusions the ruling names, on strings this test writes.
    #[test]
    fn the_save_flag_reads_the_icon_and_not_its_annotation() {
        // A requirement line alone is enough (§4-23-1, and §4-23-3 does not ask for usability).
        assert!(face_prints_save(
            "[特殊進化] 〔進化〕≪セーブ≫の記述があるLv.4から3"
        ));
        // A condition sentence is enough too.
        assert!(face_prints_save(
            "【進化時】このデジモンに≪セーブ≫の記述があるとき、≪1ドロー≫。"
        ));
        // …and the icon printed as an effect, of course.
        assert!(face_prints_save("【消滅時】その後、≪セーブ≫。"));
        // §4-23-5: a keyword's annotation text is not the card's text. Fed folded, the way the
        // oracle stores it (U+FF08/FF09 → ASCII), because that is the string the gate really reads.
        assert!(!face_prints_save(
            "≪マテリアルセーブ2≫(このデジモンの進化元から、≪セーブ≫できる)"
        ));
        assert!(!face_prints_save(
            "≪マテリアルセーブ2≫（このデジモンの進化元から、≪セーブ≫できる）"
        ));
        // …and the icon's OWN annotation does not hide the icon itself.
        assert!(face_prints_save(
            "≪セーブ≫(このカードを自分のテイマーの下に置ける)"
        ));
        // §4-23-4: ≪マテリアルセーブN≫ is a different icon.
        assert!(!face_prints_save("【消滅時】≪マテリアルセーブ1≫。"));
        // A card that says nothing about it.
        assert!(!face_prints_save("【登場時】≪1ドロー≫。"));
    }

    /// The slots of a card's printed `[特殊登場] デジクロス-N:` line, in face order. Slots are
    /// separated by `×` (BT19-010 prints an ASCII `x`); `/` inside one slot is a list of
    /// alternatives for THAT slot, not another slot. The trailing 「登場するとき、…」 boilerplate is
    /// not part of the requirement.
    fn xros_face_slots(ja: &str) -> Option<Vec<&str>> {
        let line = ja
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("[特殊登場]") && l.contains("デジクロス"))?;
        let after = ["デジクロス-", "〔デジクロス-"]
            .iter()
            .find_map(|m| line.find(m).map(|at| at + m.len()))?;
        let rest = line.get(after..)?;
        let head = rest.find([':', '：', '〕'])?;
        let body = rest.get(head + rest[head..].chars().next()?.len_utf8()..)?;
        let body = body.split("登場するとき").next().unwrap_or(body);
        Some(
            body.split(['×', 'x'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect(),
        )
    }

    /// §7-2-1: the card type one printed slot names. 「デジモンカード」/「テイマーカード」/
    /// 「オプションカード」 name one; a bare 「X」 (§2-3-1-2) and 「カード」 name none — and a bare name
    /// must NOT imply Digimon, because a Tamer can share it (EX4-062 天野ネネ).
    fn xros_slot_card_type(slot: &str) -> &'static str {
        if slot.contains("デジモンカード") {
            "Some(CardType::Digimon)"
        } else if slot.contains("テイマーカード") {
            "Some(CardType::Tamer)"
        } else if slot.contains("オプションカード") {
            "Some(CardType::Option)"
        } else if slot.contains("デジタマカード") {
            "Some(CardType::DigiEgg)"
        } else {
            "None"
        }
    }

    /// §2-3-1-2 vs §2-3-1-3 for one printed slot: a bare 「X」 names the material (exact),
    /// 名称に「X」を含む is a substring of its name (contains). A 「X」 inside 特徴に…を持つ is a
    /// TRAIT and one followed by の記述がある is the card's TEXT — neither is a name, and an
    /// alternation (「A」/「B」) inherits the clause it continues.
    fn xros_slot_name_kind(slot: &str) -> &'static str {
        let mut names = false;
        let (mut prev_trait, mut prev_end) = (false, 0usize);
        let mut from = 0usize;
        while let Some(rel) = slot[from..].find('「') {
            let open = from + rel;
            let Some(rel2) = slot[open..].find('」') else {
                break;
            };
            let close = open + rel2 + '」'.len_utf8();
            from = close;
            let gap = slot.get(prev_end..open).unwrap_or_default();
            let after = slot.get(close..).unwrap_or_default();
            let is_trait = if gap.ends_with("特徴に") || gap.ends_with("特徴") {
                true
            } else {
                prev_end > 0
                    && gap.chars().all(|c| {
                        matches!(c, '/' | '\u{ff0f}' | 'か' | '、' | '・') || c.is_whitespace()
                    })
                    && prev_trait
            };
            if !is_trait && !after.starts_with("の記述") {
                names = true;
            }
            prev_trait = is_trait;
            prev_end = close;
        }
        if !names {
            "none"
        } else if slot.contains("名称に") {
            "contains"
        } else {
            "exact"
        }
    }

    /// The colour a printed slot can put in front of its material, as the face writes it and as
    /// the `colors` field spells it. §7-2-2-5: the colour is part of WHICH card may be placed.
    const XROS_COLOUR_WORDS: [(&str, &str); 7] = [
        ("赤", "Red"),
        ("青", "Blue"),
        ("黄", "Yellow"),
        ("緑", "Green"),
        ("黒", "Black"),
        ("紫", "Purple"),
        ("白", "White"),
    ];

    /// Characters that may sit between a colour word and the 「の」 that qualifies the material —
    /// the brackets and conjunctions of 「赤」か「青」の…. Today only 青の is printed, so this
    /// branch is a guard written in advance: it matches nothing in the pool.
    const XROS_COLOUR_JOINERS: [char; 8] = ['「', '」', 'か', '/', '\u{ff0f}', '、', '・', ' '];

    /// The colours one printed slot puts in front of its material, as a sorted `+` list ("" = the
    /// line names none). A colour word counts only when 「の」 follows it — directly, or across the
    /// brackets and conjunctions of an alternation — which is what tells 青の「グレイモン」 apart
    /// from a 「青」 sitting inside a name or a trait.
    fn xros_slot_colors(slot: &str) -> String {
        let mut found: Vec<&str> = Vec::new();
        for (word, name) in XROS_COLOUR_WORDS {
            for (at, _) in slot.match_indices(word) {
                let rest = slot.get(at + word.len()..).unwrap_or_default();
                let tail = rest.trim_start_matches(|c| {
                    XROS_COLOUR_JOINERS.contains(&c)
                        || XROS_COLOUR_WORDS.iter().any(|(w, _)| w.starts_with(c))
                });
                if tail.starts_with('の') && !found.contains(&name) {
                    found.push(name);
                }
            }
        }
        found.sort_unstable();
        found.join("+")
    }

    fn xros_slot_color_fields(slots: &[&crate::XrosMaterialSpec]) -> Vec<String> {
        slots
            .iter()
            .map(|slot| {
                let mut colors: Vec<_> = slot
                    .colors
                    .iter()
                    .map(|color| format!("{color:?}"))
                    .collect();
                colors.sort_unstable();
                colors.dedup();
                colors.join("+")
            })
            .collect()
    }

    fn xros_slot_name_kinds(slots: &[&crate::XrosMaterialSpec]) -> Vec<&'static str> {
        slots
            .iter()
            .map(|slot| match slot.name {
                crate::NameRequirement::Any => "none",
                crate::NameRequirement::Exact(_) => "exact",
                crate::NameRequirement::Contains(_) => "contains",
            })
            .collect()
    }

    fn xros_slot_card_types(slots: &[&crate::XrosMaterialSpec]) -> Vec<String> {
        slots
            .iter()
            .map(|slot| match slot.card_type {
                Some(kind) => format!("Some(CardType::{kind:?})"),
                None => "None".to_owned(),
            })
            .collect()
    }

    /// One card's verdict for ONE property of its slots, as a pure function so the controls can
    /// feed it a face and a file that no card prints. `what` names the property in the finding —
    /// the card type a slot requires, or the name read it performs.
    fn xros_slot_findings(
        number: &str,
        face: &[&str],
        got: &[String],
        want_of: fn(&str) -> String,
        disagrees: fn(&str, &str) -> bool,
        what: &str,
    ) -> Vec<String> {
        let want: Vec<String> = face.iter().map(|s| want_of(s)).collect();
        let Some(first) = want.first().map(String::as_str) else {
            return vec![format!(
                "{number}: the face's DigiXros line lists no material slot"
            )];
        };
        let mut out = Vec::new();
        // A file may write the face's slot list SEVERAL TIMES — one `XrosReq` per alternative
        // (ST19-10's two lines, EX10-055's two) — in which case the face's slots repeat in order.
        if want.len() != got.len() && !want.is_empty() && got.len().is_multiple_of(want.len()) {
            for (i, g) in got.iter().enumerate() {
                let w = want.get(i % want.len()).map_or("", String::as_str);
                if disagrees(w, g) {
                    out.push(format!(
                        "{number} slot {i} {what}: the face reads «{}» ⇒ {w}, the file says {g}",
                        face.get(i % want.len()).copied().unwrap_or_default()
                    ));
                }
            }
            return out;
        }
        // Or it may GROUP the face's slots into one `max: N` slot (EX6-031's four names) —
        // allowed only while every face slot wants the same thing, which is the only case where
        // grouping cannot lose a requirement. Otherwise the counts have to line up.
        if want.len() != got.len() {
            if want.iter().all(|w| w == first) {
                for (i, g) in got.iter().enumerate() {
                    if disagrees(first, g) {
                        out.push(format!(
                            "{number} slot {i} {what}: the face's slots all read «{}» ⇒ {first}, \
                             the file says {g}",
                            face.first().copied().unwrap_or_default()
                        ));
                    }
                }
            } else {
                out.push(format!(
                    "{number} {what}: the face prints {} slot(s) {face:?} and the file has {} — \
                     they cannot be lined up, and the face's slots do not all agree",
                    want.len(),
                    got.len()
                ));
            }
            return out;
        }
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            if disagrees(w, g) {
                out.push(format!(
                    "{number} slot {i} {what}: the face reads «{}» ⇒ {w}, the file says {g}",
                    face[i]
                ));
            }
        }
        out
    }

    /// Every property the face and the file must state IDENTICALLY — all three of them.
    fn differs(want: &str, got: &str) -> bool {
        want != got
    }

    fn card_type_of(slot: &str) -> String {
        xros_slot_card_type(slot).to_string()
    }

    fn name_kind_of(slot: &str) -> String {
        xros_slot_name_kind(slot).to_string()
    }

    /// The card-type half, kept as its own name because that is what the controls exercise.
    fn xros_slot_offenders(number: &str, face: &[&str], got: &[String]) -> Vec<String> {
        xros_slot_findings(number, face, got, card_type_of, differs, "card type")
    }

    /// FACE → CODE for the DigiXros material slots, on three properties the face states and the
    /// file must not infer. The CARD TYPE, because a trait (「クロスハート」) and a name
    /// (「天野ネネ」) are both carried by Tamers too. The NAME READ, because a bare 「キメラモン」
    /// is the card called that (§2-3-1-2) — read as a substring it also takes マリンキメラモン,
    /// which the line does not name. The COLOUR, because §7-2-2-5 places the card the line
    /// specifies and 青の「グレイモン」 specifies a different one than 「グレイモン」.
    #[test]
    fn a_digixros_slot_requires_the_card_type_its_face_names() {
        let oracle = name_oracle();
        let (mut slots, mut typed, mut offenders) = (0usize, 0usize, Vec::new());
        let (mut exact, mut contains, mut coloured) = (0usize, 0usize, 0usize);
        for card in crate::cards::all_cards() {
            let number = card.number;
            let materials: Vec<_> = card
                .digixros
                .iter()
                .flat_map(|line| line.materials)
                .collect();
            let got = xros_slot_card_types(&materials);
            if got.is_empty() {
                continue;
            }
            let Some(ja) = oracle.ja_text.get(number) else {
                offenders.push(format!("{number}: not in storage/cards.jsonl"));
                continue;
            };
            let Some(face) = xros_face_slots(ja) else {
                offenders.push(format!(
                    "{number}: the file has {} DigiXros slot(s) and the face prints no \
                     `[特殊登場] デジクロス` line",
                    got.len()
                ));
                continue;
            };
            slots += got.len();
            typed += got.iter().filter(|t| *t != "None").count();
            offenders.extend(xros_slot_offenders(number, &face, &got));
            let kinds: Vec<String> = xros_slot_name_kinds(&materials)
                .into_iter()
                .map(str::to_string)
                .collect();
            exact += kinds.iter().filter(|k| *k == "exact").count();
            contains += kinds.iter().filter(|k| *k == "contains").count();
            offenders.extend(xros_slot_findings(
                number,
                &face,
                &kinds,
                name_kind_of,
                differs,
                "name read",
            ));
            coloured += face
                .iter()
                .filter(|s| !xros_slot_colors(s).is_empty())
                .count();
            offenders.extend(xros_slot_findings(
                number,
                &face,
                &xros_slot_color_fields(&materials),
                xros_slot_colors,
                differs,
                "colour",
            ));
        }
        assert!(
            offenders.is_empty(),
            "{} DigiXros slot(s) disagreeing with the printed line ({slots} production slots, \
             {typed} carrying a card type, {exact} exact-name, {contains} name-contains, \
             {coloured} colour-qualified): {offenders:#?}",
            offenders.len()
        );
        assert!(
            slots > 150,
            "only {slots} DigiXros slot(s) read — the scan has stopped finding them"
        );
        println!(
            "{slots} DigiXros slot(s): {typed} typed, {exact} exact-name, {contains} \
             name-contains, {coloured} colour-qualified"
        );
    }

    /// Both directions, on the two shapes that made this necessary.
    #[test]
    fn the_digixros_type_gate_reads_the_printed_word() {
        let digimon = "[特殊登場] デジクロス-2:特徴に「クロスハート」を持つデジモンカード1枚 登場するとき、手札/バトルエリアからこのカードの下に置ける。";
        assert_eq!(xros_face_slots(digimon).as_deref().map(<[_]>::len), Some(1));
        assert_eq!(
            xros_slot_card_type(xros_face_slots(digimon).expect("slots")[0]),
            "Some(CardType::Digimon)"
        );
        // A bare name names no type — EX4-062 is a TAMER called 天野ネネ.
        let bare = "[特殊登場] デジクロス-2:「天野ネネ」 登場するとき、手札/バトルエリアからこのカードの下に置ける。";
        assert_eq!(
            xros_slot_card_type(xros_face_slots(bare).expect("slots")[0]),
            "None"
        );
        // `×` separates slots, `/` lists alternatives inside one.
        let two =
            "[特殊登場] デジクロス-2:「マッドレオモン」×特徴に「バグラ軍」を持つデジモンカード1枚";
        let slots = xros_face_slots(two).expect("slots");
        assert_eq!(slots.len(), 2);
        assert_eq!(xros_slot_card_type(slots[0]), "None");
        assert_eq!(xros_slot_card_type(slots[1]), "Some(CardType::Digimon)");
        let alts = "[特殊登場] 〔デジクロス-2〕「サンゾモン」/「サゴモン」/「チョ・ハッカイモン」登場するとき、";
        assert_eq!(xros_face_slots(alts).expect("slots").len(), 1);
        // The fourth card type, on both sides.
        assert_eq!(
            xros_slot_card_type("特徴に「クロスハート」を持つデジタマカード1枚"),
            "Some(CardType::DigiEgg)"
        );
        assert_eq!(
            xros_slot_card_types(&[&crate::XrosMaterialSpec {
                card_type: Some(crate::CardType::DigiEgg),
                ..crate::XrosMaterialSpec::EMPTY
            }]),
            vec!["Some(CardType::DigiEgg)"]
        );
        // A `DigiEgg` slot on a bare-name face is a disagreement, not two `None`s agreeing.
        assert_eq!(
            xros_slot_offenders(
                "T481-EGG",
                &["「天野ネネ」"],
                &["Some(CardType::DigiEgg)".to_string()]
            ),
            vec![
                "T481-EGG slot 0 card type: the face reads «「天野ネネ」» ⇒ None, the file says \
                 Some(CardType::DigiEgg)"
                    .to_string()
            ]
        );
        // §2-3-1-2 vs §2-3-1-3, and the two brackets that are not names at all.
        assert_eq!(xros_slot_name_kind("「キメラモン」"), "exact");
        assert_eq!(xros_slot_name_kind("青の「グレイモン」"), "exact");
        assert_eq!(
            xros_slot_name_kind("「レーベモン」/「ダスクモン」"),
            "exact"
        );
        assert_eq!(
            xros_slot_name_kind("名称に「ティラノモン」/「レアモン」を含むLv.4"),
            "contains"
        );
        assert_eq!(
            xros_slot_name_kind("特徴に「クロスハート」を持つデジモンカード1枚"),
            "none",
            "a trait bracket is not a name"
        );
        assert_eq!(
            xros_slot_name_kind(
                "カードナンバーの異なる特徴に「サイボーグ型」/「合成型」を持つLv.5以下のデジモンカード5枚"
            ),
            "none",
            "an alternation continues the trait clause it is part of"
        );
        assert_eq!(
            xros_slot_name_kind(
                "Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード1枚"
            ),
            "none",
            "「X」の記述がある is the card's text, not its name"
        );
        // The file side reads the slot it actually writes.
        assert_eq!(
            xros_slot_name_kinds(&[&crate::XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["キメラモン"]),
                ..crate::XrosMaterialSpec::EMPTY
            }]),
            vec!["exact"]
        );
        assert_eq!(
            xros_slot_name_kinds(&[&crate::XrosMaterialSpec {
                name: crate::NameRequirement::Contains(&["A"]),
                ..crate::XrosMaterialSpec::EMPTY
            }]),
            vec!["contains"]
        );
        assert_eq!(
            xros_slot_name_kinds(&[&crate::XrosMaterialSpec {
                traits: &["Puppet"],
                ..crate::XrosMaterialSpec::EMPTY
            }]),
            vec!["none"]
        );
        // The colour half: a printed 青の in front of the name, and the shapes that are not one.
        assert_eq!(xros_slot_colors("青の「グレイモン」"), "Blue");
        assert_eq!(
            xros_slot_colors("「赤」か「青」のデジモンカード1枚"),
            "Blue+Red",
            "an alternation qualifies with both colours — no face prints this today"
        );
        assert_eq!(xros_slot_colors("「グレイモン」"), "");
        assert_eq!(
            xros_slot_colors("特徴に「青龍」を持つデジモンカード1枚"),
            "",
            "a colour word inside a name or a trait is not a qualifier"
        );
        assert_eq!(
            xros_slot_color_fields(&[&crate::XrosMaterialSpec {
                colors: &[crate::Color::Blue],
                ..crate::XrosMaterialSpec::EMPTY
            }]),
            vec!["Blue".to_string()]
        );
        assert_eq!(
            xros_slot_color_fields(&[&crate::XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["グレイモン"]),
                ..crate::XrosMaterialSpec::EMPTY
            }]),
            vec![String::new()]
        );
        // Both directions: a colour the file drops, and a colour the file invents.
        assert_eq!(
            xros_slot_findings(
                "T481-BLUE",
                &["青の「グレイモン」"],
                &[String::new()],
                xros_slot_colors,
                differs,
                "colour"
            ),
            vec![
                "T481-BLUE slot 0 colour: the face reads «青の「グレイモン」» ⇒ Blue, the file says "
                    .to_string()
            ]
        );
        assert_eq!(
            xros_slot_findings(
                "T481-PLAIN",
                &["「キメラモン」"],
                &["Blue".to_string()],
                xros_slot_colors,
                differs,
                "colour"
            ),
            vec![
                "T481-PLAIN slot 0 colour: the face reads «「キメラモン」» ⇒ , the file says Blue"
                    .to_string()
            ]
        );
        // A contains slot on a bare-name face is the bug this half exists for.
        assert_eq!(
            xros_slot_findings(
                "T481-XROS",
                &["「キメラモン」"],
                &["contains".to_string()],
                name_kind_of,
                differs,
                "name read"
            ),
            vec![
                "T481-XROS slot 0 name read: the face reads «「キメラモン」» ⇒ exact, the file \
                 says contains"
                    .to_string()
            ]
        );
        // A line whose material body is empty is NAMED, not an index panic.
        let empty =
            "[特殊登場] デジクロス-2:登場するとき、手札/バトルエリアからこのカードの下に置ける。";
        assert_eq!(xros_face_slots(empty).as_deref(), Some(&[][..]));
        assert_eq!(
            xros_slot_offenders("T481-EMPTY", &[], &["None".to_string()]),
            vec!["T481-EMPTY: the face's DigiXros line lists no material slot".to_string()]
        );
    }

    /// The 「X」の記述がある tokens a card's printed REQUIREMENT lines carry, split by which line
    /// prints them: the 〔進化〕 chunk of a special-digivolution segment, and the `[リンク条件]`
    /// line. 〔ジョグレス〕 and the other markers are NOT digivolution lines — BT20-081's DNA slot
    /// prints the same sentence and is out of this field's reach, which is why the marker decides
    /// rather than the segment.
    fn printed_requirement_text_tokens(ja: &str) -> (Vec<String>, Vec<String>) {
        let (mut digivolve, mut link) = (Vec::new(), Vec::new());
        for segment in ja.lines() {
            let segment = segment.trim();
            let push = |text: &str, out: &mut Vec<String>| {
                for token in in_text_tokens_of(text) {
                    out.push(token);
                }
            };
            if segment.starts_with("[リンク条件]") {
                push(segment, &mut link);
                continue;
            }
            // Only the part a 〔進化〕 marker introduces, up to the next marker.
            let marks: Vec<(usize, &str)> = segment
                .match_indices('〔')
                .filter_map(|(at, _)| {
                    let rest = segment.get(at + '〔'.len_utf8()..)?;
                    let close = rest.find('〕')?;
                    Some((
                        at + '〔'.len_utf8() + close + '〕'.len_utf8(),
                        rest.get(..close)?,
                    ))
                })
                .collect();
            for (k, (body_at, marker)) in marks.iter().enumerate() {
                if *marker != "進化" {
                    continue;
                }
                let end = marks.get(k + 1).map_or(segment.len(), |(next, _)| {
                    next.saturating_sub("〔進化〕".len())
                });
                let body = segment.get(*body_at..segment.len().min(end)).unwrap_or("");
                push(body, &mut digivolve);
            }
        }
        (digivolve, link)
    }

    /// Every 「X」の記述がある in `text`, as the bracketed token. ≪セーブ≫ is the keyword family,
    /// which is not a requirement-line name read.
    fn in_text_tokens_of(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find('「') {
            let after = rest.get(at + '「'.len_utf8()..).unwrap_or("");
            let Some(close) = after.find('」') else {
                break;
            };
            let token = after.get(..close).unwrap_or("");
            let tail = after.get(close + '」'.len_utf8()..).unwrap_or("");
            if tail.starts_with("の記述がある") && !token.contains("セーブ") {
                out.push(token.to_string());
            }
            rest = tail;
        }
        out
    }

    /// What a Japanese digivolution sentence's waiver phrase says about the requirements. The
    /// table is CLOSED: scanning the whole dump for 「…を無視」 finds exactly three phrases —
    /// 「色条件を無視」 (the §9-1 OPTION colour condition, not a digivolution requirement),
    /// 「進化条件を無視」 (§8-1-2-2) and 「Lv.を無視」 — plus BT8-059's 「進化条件を無視できない」,
    /// which is a prohibition rather than a waiver. A fourth phrase has to be added here
    /// deliberately; nothing falls through to a default.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum FaceWaiver {
        IgnoreAll,
        IgnoreLevel,
        TreatedAs,
        /// The sentence digivolves and waives nothing — Q1740: waiving the COST is not waiving
        /// the requirements.
        Respect,
    }

    impl FaceWaiver {
        /// The one `RequirementMode` this sentence authorizes.
        fn mode(self) -> &'static str {
            match self {
                FaceWaiver::IgnoreAll => "IgnoreAll",
                FaceWaiver::IgnoreLevel => "IgnoreLevel",
                FaceWaiver::TreatedAs => "SourceTreatedAs",
                FaceWaiver::Respect => "Respect",
            }
        }
    }

    fn face_waiver(sentence: &str) -> FaceWaiver {
        if sentence.contains("進化条件を無視できない") {
            FaceWaiver::Respect
        } else if sentence.contains("進化条件を無視") {
            FaceWaiver::IgnoreAll
        } else if sentence.contains("Lv.を無視") {
            FaceWaiver::IgnoreLevel
        } else if sentence.contains("として扱い") {
            FaceWaiver::TreatedAs
        } else {
            FaceWaiver::Respect
        }
    }

    /// The subject of every 「…が…進化したとき」 clause in `ja`: the last 「が」 before the trigger
    /// tail, and the text back to the nearest 「。」/「、」/「】」/newline before THAT 「が」. Anchoring
    /// on the 「が」 first is what keeps EX11-056's 「Lv.5以上の、名称に…」 (a 「、」 inside the subject's
    /// own clause) and EX9-012's 「…テイマーが登場したときか、自分のデジモンが…」 (an earlier clause
    /// with its own subject) from being read as each other.
    fn digivolve_trigger_subjects(ja: &str) -> Vec<String> {
        /// The byte just after the character at `cut`.
        fn after(text: &str, cut: usize) -> usize {
            cut + text[cut..].chars().next().map_or(1, char::len_utf8)
        }
        let mut out = Vec::new();
        for tail in ["進化したとき", "進化するとき", "進化した時"] {
            let mut from = 0usize;
            while let Some(rel) = ja[from..].find(tail) {
                let at = from + rel;
                from = at + tail.len();
                let sentence = ja[..at]
                    .rfind(['。', '\n'])
                    .map_or(0, |cut| after(&ja[..at], cut));
                let Some(ga) = ja[sentence..at].rfind('が').map(|rel| sentence + rel) else {
                    continue;
                };
                let start = ja[sentence..ga]
                    .rfind(['。', '、', '】', '\n'])
                    .map_or(sentence, |rel| after(&ja[..ga], sentence + rel));
                out.push(ja[start..ga].to_string());
            }
        }
        out
    }

    #[test]
    fn a_digivolve_observer_says_whose_digivolution_it_watches() {
        let oracle = name_oracle();
        let mut observers = 0;
        for card in super::all_cards() {
            let subjects: Vec<_> = card
                .effects
                .iter()
                .filter_map(|effect| effect.when.digivolution_subject())
                .collect();
            if subjects.is_empty() {
                continue;
            }
            observers += 1;
            let ja = oracle
                .ja_text
                .get(card.number)
                .expect("observer has an official face");
            let printed = digivolve_trigger_subjects(ja);
            assert!(
                !printed.is_empty(),
                "{}: no printed digivolution observer",
                card.number
            );
            let names_tamer = printed.iter().any(|subject| subject.contains("テイマー"));
            let declared = subjects.iter().any(|subject| {
                matches!(
                    subject,
                    crate::DigivolutionSubject::Tamer | crate::DigivolutionSubject::DigimonOrTamer
                )
            });
            assert_eq!(names_tamer, declared, "{}: observer subject", card.number);
        }
        assert!(observers > 60);
    }

    #[test]
    fn a_tamer_row_says_which_box_printed_it() {
        let oracle = name_oracle();
        let mut rows = 0;
        for card in super::all_cards() {
            for line in card.digivolve_onto_tamer {
                rows += 1;
                let ja = oracle
                    .ja_text
                    .get(card.number)
                    .expect("Tamer line has an official face");
                let treats = ["として扱い", "として扱って"]
                    .iter()
                    .any(|word| ja.contains(word));
                assert_eq!(
                    line.method.treats_as_digimon(),
                    treats,
                    "{}: Tamer evolution method",
                    card.number
                );
            }
        }
        assert!(rows > 40);
    }

    /// Per SITE: the mode an effect digivolution declares has to be printed by a sentence that is
    /// AVAILABLE TO THAT SITE (Q1740 — paying nothing is not ignoring the requirements). Two
    /// things make it per site rather than per card:
    ///
    /// * the site is named by its enclosing `fn`, so the report says which box is wrong; and
    /// * a sentence another MECHANISM already owns is not available to an effect box. The only
    ///   such sentence today is the ＜Hybrid＞ 「〜として扱い…進化できる」 Tamer-source row: it is a
    ///   printed requirement row, modelled by `digivolve_onto_tamer`, so a card carrying that
    ///   field does not thereby license an op site to declare `SourceTreatedAs`. That is exactly
    ///   BT17-012 and BT17-023, whose 【アタック時】 digivolutions **Q2737** and **Q2768** say
    ///   verbatim do not allow ignoring the digivolution requirements.
    ///
    /// The verdict is settled in three tiers, fail-closed:
    ///
    /// 1. **by timing** — the site's `When` (following one helper hop) maps to a 【…】 marker that
    ///    picks out exactly ONE available sentence: that sentence's waiver is the answer.
    /// 2. **unambiguous by card** — the map cannot place the site, but every sentence still
    ///    available on this card carries the SAME waiver class, so the card-level answer IS the
    ///    site-level answer and no attribution is needed to know it.
    /// 3. **pinned** — neither holds, which means the card prints two or more digivolution
    ///    sentences that DISAGREE and the map cannot say which is this site's. That is a NAMED
    ///    red unless the site is pinned in [`SITE_SENTENCE_PINS`] with the sentence it
    ///    implements. The table is empty today; the corpus has no such site.
    ///
    /// `common.rs` is not scanned: its shared helpers have no single printed sentence, and the
    /// faces that matter are their callers', which are scanned here.
    #[test]
    fn declared_effect_evolutions_match_their_printed_clause() {
        let mut findings = Vec::new();
        for declaration in crate::evolution_declarations() {
            let card = declaration.card();
            let Some(text) = card
                .effect_texts
                .iter()
                .find(|text| text.id == declaration.clause())
            else {
                findings.push(format!("{}: missing effect clause", declaration.key()));
                continue;
            };
            let sentence = fold_width(&text.text.ja);
            if !sentence.contains("進化") || face_waiver(&sentence).mode() != declaration.waiver()
            {
                findings.push(format!(
                    "{}: {} differs from {}",
                    declaration.key(),
                    declaration.waiver(),
                    sentence
                ));
            }
        }
        assert!(
            findings.is_empty(),
            "effect evolution declarations: {findings:#?}"
        );
    }

    #[test]
    fn effect_evolution_waivers_are_independent_of_payment() {
        assert_eq!(
            face_waiver("このデジモンを手札の「バオハックモン」にコストを支払わずに進化できる。"),
            FaceWaiver::Respect
        );
        assert_eq!(
            face_waiver("進化条件を無視して進化できる。"),
            FaceWaiver::IgnoreAll
        );
        assert_eq!(
            face_waiver("Lv.を無視して進化できる。"),
            FaceWaiver::IgnoreLevel
        );
        assert_eq!(
            face_waiver("このテイマーを赤のLv.5のデジモンとして扱い進化できる。"),
            FaceWaiver::TreatedAs
        );
        assert_eq!(
            face_waiver("お互いは進化条件を無視できない。"),
            FaceWaiver::Respect
        );
    }

    #[test]
    fn every_printed_in_text_requirement_line_has_a_slot() {
        let oracle = name_oracle();
        let (mut digivolve, mut link, mut offenders) = (0usize, 0usize, Vec::new());
        let declared_tokens = crate::TextToken::ALL;
        for def in super::all_cards() {
            let number = def.number;
            let Some(ja) = oracle.ja_text.get(number) else {
                continue;
            };
            let (d, l) = printed_requirement_text_tokens(ja);
            for (tokens, kind) in [(d, "digivolve"), (l, "link")] {
                for token in tokens {
                    if kind == "digivolve" {
                        digivolve += 1;
                    } else {
                        link += 1;
                    }
                    let Some(_) = declared_tokens.iter().position(|ja| ja.as_str() == token) else {
                        offenders.push(format!("{number}: unknown {kind} text token {token}"));
                        continue;
                    };
                    let has_slot = if kind == "digivolve" {
                        def.digivolve
                            .iter()
                            .any(|r| r.in_text.is_some_and(|t| t.as_str() == token))
                    } else {
                        def.link
                            .iter()
                            .any(|r| r.in_text.is_some_and(|t| t.as_str() == token))
                    };
                    if !has_slot {
                        offenders.push(format!("{number}: its {kind} line prints 「{token}」の記述がある without a matching text requirement"));
                    }
                }
            }
        }
        assert!(offenders.is_empty(), "{offenders:#?}");
        assert!(
            digivolve >= 52 && link >= 1,
            "the printed-line scan has stopped seeing lines: {digivolve} digivolve, {link} link"
        );
    }

    /// Both directions of the face→code gate, on sources this test writes.
    #[test]
    fn the_face_to_code_gate_catches_a_line_with_no_slot() {
        assert_eq!(
            printed_requirement_text_tokens(
                "[特殊進化] 〔進化〕「三銃士」の記述があるLv.2/特徴に「アプモン」を持つLv.2:コスト0"
            )
            .0,
            vec!["三銃士".to_string()],
        );
        // A 〔ジョグレス〕 slot prints the same sentence and is NOT a digivolution line.
        assert_eq!(
            printed_requirement_text_tokens(
                "[特殊進化] 〔ジョグレス〕「フェンリルガモン」+「パルスモン」の記述がある黄のLv.6:コスト0"
            ),
            (Vec::new(), Vec::new()),
        );
        assert_eq!(
            printed_requirement_text_tokens(
                "[リンク条件] 〈リンク〉「マキナモン」の記述がある:コスト2"
            )
            .1,
            vec!["マキナモン".to_string()],
        );
        // ≪セーブ≫ is the keyword family, answered by its own gate.
        assert!(
            printed_requirement_text_tokens("[特殊進化] 〔進化〕≪セーブ≫の記述があるLv.4:コスト3")
                .0
                .is_empty()
        );
    }

    /// The mirror of [`a_name_helper_matches_the_sentence_the_card_actually_prints`] for the
    /// conditions that are NOT name comparisons: a card only gets to ask "does it have [X] in its
    /// text" while its own Japanese says 「X」の記述がある, and a digivolution line's three bracket
    /// slots each need their own sentence.
    ///
    /// Its limit, stated rather than left implied: a card that reaches a text predicate ONLY
    /// through a `cards/common.rs` helper (`inherited_pulsemon_dp_1000`) has no call of its own
    /// here, so it is held to the weaker pool rule in
    /// [`a_shared_name_helper_asks_a_question_some_printed_card_asks`] instead. A card's own local
    /// wrapper is not that case — whatever it asks, it asks through a call in the same file.
    #[test]
    fn compiled_requirements_match_their_printed_sentences() {
        let oracle = name_oracle();
        let sites = super::all_cards()
            .into_iter()
            .map(|def| {
                (
                    def.number.into(),
                    requirement_text_sites(def.digivolve, def.link.as_ref()),
                )
            })
            .collect::<Vec<_>>();
        let seen = text_declaration_offenders(&sites, &oracle);
        // Floors, so a scan that has stopped matching the call shape cannot pass by reading
        // nothing. The live counts are in the tally the failure message prints — a second copy
        // here would be a number nobody updates.
        // `link name` has no floor: no printed [Link Condition] asks 名称に「X」を含む today, and a
        // floor over an empty bucket is a number that fails for the wrong reason.
        for (i, floor, what) in [
            (1usize, 25usize, "digivolve in_text lines"),
            (2, 120, "digivolve name lines"),
            (3, 300, "digivolve name_exact lines"),
            (4, 0, "link in_text lines"),
            (6, 0, "link name_exact lines"),
        ] {
            assert!(
                seen.counts[i] > floor,
                "{} — the scan found almost no {what}, so every assertion below is passing \
                 vacuously",
                seen.tally()
            );
        }
        let tally = seen.tally();
        assert!(
            seen.offenders.is_empty(),
            "{} text-condition finding(s) ({}). Q5846: 「X」の記述がある is the whole printed card, \
             §2-3-1-3 名称に「X」を含む is a substring of the NAME, and §2-3-1-2 「X」 is the card \
             itself — three sentences, three slots: {:#?}",
            seen.offenders.len(),
            tally,
            seen.offenders
        );
        println!("{tally}");
    }

    #[test]
    fn a_real_in_text_digivolve_line_passes() {
        let def = super::all_cards()
            .into_iter()
            .find(|d| d.number == "EX10-026")
            .expect("registered card");
        let sites = requirement_text_sites(def.digivolve, def.link.as_ref());
        let seen = text_declaration_offenders(&[(def.number.into(), sites)], &name_oracle());
        assert_eq!(seen.counts[1], 1, "{}", seen.tally());
        assert!(seen.offenders.is_empty(), "{:#?}", seen.offenders);
    }

    #[test]
    fn flipping_a_digivolve_slot_fails_the_text_gate_in_both_directions() {
        let oracle = name_oracle();
        for (number, req, expected) in [
            (
                "EX10-026",
                crate::DigivolveReq {
                    name: Some("ナイトモン"),
                    ..crate::DigivolveReq::EMPTY
                },
                "名称に「X」を含む",
            ),
            (
                "BT15-039",
                crate::DigivolveReq {
                    in_text: Some(crate::TextToken::Gammamon),
                    ..crate::DigivolveReq::EMPTY
                },
                "「X」の記述がある",
            ),
        ] {
            let sites = requirement_text_sites(&[req], None);
            let seen = text_declaration_offenders(&[(number.into(), sites)], &oracle);
            assert!(
                seen.offenders.iter().any(|o| o.contains(expected)),
                "{number}: {:#?}",
                seen.offenders
            );
        }
    }

    #[test]
    fn a_compiled_requirement_preserves_its_named_constant() {
        let def = super::all_cards()
            .into_iter()
            .find(|d| d.number == "EX10-021")
            .expect("registered card");
        let sites = requirement_text_sites(def.digivolve, def.link.as_ref());
        assert!(
            sites
                .iter()
                .any(|s| s.kind == TextSiteKind::DigivolveNameExact
                    && s.token == "ベルフェモン：レイジモード")
        );
        let seen = text_declaration_offenders(&[(def.number.into(), sites)], &name_oracle());
        assert!(seen.offenders.is_empty(), "{:#?}", seen.offenders);
    }

    /// A corpus-typo row earns its place only while the dump still holds the wrong spelling.
    #[test]
    fn every_corpus_typo_row_still_has_something_to_correct() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../storage/cards.jsonl");
        let text = printed_corpus_at(Path::new(path));
        let raw = name_oracle_from(&text, &[]);
        for (number, wrong, right) in CORPUS_TYPOS {
            let Some(face) = raw.ja_text.get(*number) else {
                panic!("corpus-typo row names {number}, which is not in the dump");
            };
            assert!(
                face.contains(wrong),
                "the dump no longer spells {number}'s text with 「{wrong}」 — the upstream page was \
                 fixed and this row (→「{right}」) corrects nothing, so it must come off"
            );
        }
    }

    #[test]
    fn each_sentence_shape_lands_on_its_own_reading() {
        let cases: [(&str, &str, NameRead); 9] = [
            (
                "自分のトラッシュから、「ベムモン」2枚までを",
                "ベムモン",
                NameRead::Exact,
            ),
            (
                "名称に「グレイモン」/「ガルルモン」を含むカード",
                "ガルルモン",
                NameRead::Contains,
            ),
            (
                "「オメガモン」の記述があるLv.3",
                "オメガモン",
                NameRead::InText,
            ),
            (
                "特徴に「アドベンチャー」を持つLv.3",
                "アドベンチャー",
                NameRead::Trait,
            ),
            (
                "〈ルール〉名称:「X抗体」としても扱う",
                "X抗体",
                NameRead::RuleAlias,
            ),
            (
                "名称:「スカモン」を含むものとしても扱う",
                "スカモン",
                NameRead::RuleAlias,
            ),
            (
                "進化元に「テリアモン」を持つ自分のデジモン",
                "テリアモン",
                NameRead::Exact,
            ),
            (
                "「アグモン」か特徴に「アドベンチャー」を持つ",
                "アグモン",
                NameRead::Exact,
            ),
            // BT11-073, the only 以外 sentence in the pool: 「without [X] in its name」.
            (
                "名称に「ジャスティモン:アクセルアーム」以外のLv.6のデジモンカード1枚",
                "ジャスティモン:アクセルアーム",
                NameRead::Contains,
            ),
        ];
        for (text, token, want) in cases {
            assert_eq!(
                name_reads("T-000", text, token),
                Ok(vec![want]),
                "«{text}» / 「{token}」"
            );
        }
    }

    /// A head that named the NAME field settles which field the sentence asks about, so an
    /// unrecognised tail after it is a parse rule to add — never the unmarked (exact) reading.
    #[test]
    fn a_named_field_head_with_an_unknown_tail_is_reported() {
        let out = name_reads("T-000", "名称に「ヌメモン」だったとき", "ヌメモン");
        assert!(
            out.is_err_and(|why| why.contains("no rule for")),
            "a 名称に head with a tail this gate has no rule for must fail, not read as exact"
        );
    }

    #[test]
    fn an_unplaceable_marker_is_reported_rather_than_read_as_exact() {
        let out = name_reads("T-000", "手札の「ヌメモン」を含むカード", "ヌメモン");
        assert!(
            out.is_err_and(|why| why.contains("no rule for")),
            "a containment predicate with no field marker must fail the gate"
        );
    }

    // ===== The four-language display table =====
    //
    // A comparison string is an identifier: a card's printed JAPANESE name (ADR-0015), or a trait
    // or 記述 token written in English. `internals::display_name` turns one into the wording a
    // language's own cards are printed with. Three questions keep it honest — does every string a
    // label can print have a row, is every cell somebody's actual wording, and does anything still
    // reach the player untranslated.

    use crate::{PromptText, Registry};

    /// Official nonnumeric circle text retained where the crawler omitted the wording.
    fn supplemental_circle_faces() -> HashMap<String, [String; 4]> {
        #[derive(serde::Deserialize)]
        struct Circle {
            card: String,
            texts: HashMap<String, String>,
        }
        #[derive(serde::Deserialize)]
        struct Evidence {
            cards: Vec<Circle>,
        }
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data/text-sources/appmon-circle-texts.json"
        );
        let evidence: Evidence = serde_json::from_str(
            &std::fs::read_to_string(path).expect("official circle evidence is required"),
        )
        .expect("valid official circle evidence");
        let mut out = HashMap::new();
        for circle in evidence.cards {
            let faces = PROMPT_LANGS.map(|lang| {
                let text = circle.texts.get(lang).expect("all four circle languages");
                assert!(
                    !text.trim().is_empty(),
                    "{}/{lang}: empty circle text",
                    circle.card
                );
                text.clone()
            });
            assert!(
                out.insert(circle.card, faces).is_none(),
                "duplicate circle evidence"
            );
        }
        out
    }

    /// Every language's whole printed corpus as one haystack: names, traits and text. A display
    /// cell and a prompt's bracketed token both have to be SOMEBODY's wording, and this is what
    /// answers that. Indexed the way [`PROMPT_LANGS`] is.
    fn printed_faces() -> [String; 4] {
        #[derive(serde::Deserialize)]
        struct Loc {
            name: Option<String>,
            effect: Option<String>,
            inherited_effect: Option<String>,
            security_effect: Option<String>,
            digi_types: Option<Vec<String>>,
        }
        #[derive(serde::Deserialize)]
        struct Card {
            localizations: HashMap<String, Loc>,
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../storage/cards.jsonl");
        let text = current_corpus_at(Path::new(path));
        let mut faces: [String; 4] = Default::default();
        let mut cards = 0usize;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(card) = serde_json::from_str::<Card>(line) else {
                continue;
            };
            cards += 1;
            for (face, lang) in faces.iter_mut().zip(PROMPT_LANGS) {
                let Some(loc) = card.localizations.get(lang) else {
                    continue;
                };
                for part in [
                    &loc.name,
                    &loc.effect,
                    &loc.inherited_effect,
                    &loc.security_effect,
                ]
                .into_iter()
                .flatten()
                {
                    face.push_str(part);
                    face.push('\n');
                }
                for kind in loc.digi_types.iter().flatten() {
                    face.push_str(kind);
                    face.push('\n');
                }
            }
        }
        assert!(
            cards > 4000,
            "storage/cards.jsonl parsed to only {cards} cards — the oracle has stopped looking like the dump"
        );
        for circle in supplemental_circle_faces().values() {
            for (face, text) in faces.iter_mut().zip(circle) {
                face.push('\n');
                face.push_str(text);
            }
        }
        faces
    }

    /// The display table folded the two ways these guards read it: the rows, and each language's
    /// column as a set (an engine-built bracket has to BE one of those cells, not merely resemble
    /// one). The column also carries the per-card override cells (BT10-013's 「多路路獸」) and,
    /// for en, each `/`-piece of a fragment's enumeration ("Aqua/Sea Animal"), since the label
    /// brackets the pieces one by one.
    struct DisplayTable {
        rows: Vec<(&'static str, [&'static str; 4])>,
        overrides: Vec<(&'static str, &'static str, [&'static str; 4])>,
        columns: [std::collections::HashSet<&'static str>; 4],
    }

    /// The words a cell asks the corpus for: the cell itself, and for the en cell of a fragment
    /// enumeration ("Dragon/saur/Ceratopsian") each piece — the face prints the pieces, not the
    /// slash.
    fn display_cell_words(cell: &'static str, language: usize) -> Vec<&'static str> {
        if language == 0 && cell.contains('/') {
            cell.split('/').collect()
        } else {
            vec![cell]
        }
    }

    impl DisplayTable {
        fn load() -> Self {
            let rows: Vec<(&'static str, [&'static str; 4])> = crate::display_name::rows()
                .map(|(key, cells)| (key, *cells))
                .collect();
            let overrides: Vec<(&'static str, &'static str, [&'static str; 4])> =
                crate::display_name::override_rows()
                    .map(|(card, key, cells)| (card, key, *cells))
                    .collect();
            let mut columns: [std::collections::HashSet<&'static str>; 4] = Default::default();
            for cells in rows
                .iter()
                .map(|(_, cells)| cells)
                .chain(overrides.iter().map(|(_, _, cells)| cells))
            {
                for (language, (column, cell)) in columns.iter_mut().zip(cells).enumerate() {
                    column.extend(display_cell_words(cell, language));
                }
            }
            DisplayTable {
                rows,
                overrides,
                columns,
            }
        }
    }

    /// What a label or a prompt puts in brackets: the `[X]` an engine-built label writes, the
    /// 「X」 a card-authored prompt writes around a name, a trait or a 記述 token, and the “X” the
    /// zh-Hans faces quote with (「名称中包含“哈克兽”」).
    fn bracketed(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (open, close) in [('[', ']'), ('「', '」'), ('“', '”')] {
            let mut rest = text;
            while let Some(at) = rest.find(open) {
                let after = &rest[at + open.len_utf8()..];
                let Some(end) = after.find(close) else { break };
                let fragment = after[..end].trim();
                if !fragment.is_empty() {
                    out.push(fragment.to_string());
                }
                rest = &after[end + close.len_utf8()..];
            }
        }
        out
    }

    #[derive(Clone, Copy, serde::Serialize)]
    #[serde(rename_all = "snake_case")]
    enum DisplayKind {
        Name,
        Trait,
        Text,
    }

    impl DisplayKind {
        fn description(self) -> &'static str {
            match self {
                Self::Name => "name",
                Self::Trait => "trait",
                Self::Text => "text",
            }
        }
    }

    fn display_sites() -> Vec<(&'static str, &'static str, DisplayKind)> {
        let mut out = Vec::new();
        for query in crate::card_query::query_declarations() {
            if query.kind() == crate::card_query::QueryKind::Trait(crate::TraitMatch::Contains) {
                out.push((query.card().number, query.token(), DisplayKind::Trait));
            }
        }
        for (number, key) in trait_fragment_sites() {
            out.push((number, key, DisplayKind::Trait));
        }
        for def in super::all_cards() {
            let mut add = |key: &'static str, kind: DisplayKind| {
                out.push((def.number, key, kind));
            };
            for req in def.digivolve {
                for (field, key) in [
                    (DisplayKind::Name, req.name),
                    (DisplayKind::Name, req.name_exact),
                    (DisplayKind::Text, req.in_text.map(crate::TextToken::as_str)),
                    (DisplayKind::Name, req.under_name),
                ] {
                    if let Some(key) = key {
                        add(key, field);
                    }
                }
                for key in req.traits {
                    add(key, DisplayKind::Trait);
                }
                for key in req.trait_fragments {
                    add(key, DisplayKind::Trait);
                }
            }
            for line in def.conditional_digivolve_from {
                for (field, key) in [
                    (DisplayKind::Name, line.from_name),
                    (DisplayKind::Name, line.from_name_contains),
                ] {
                    if let Some(key) = key {
                        add(key, field);
                    }
                }
            }
            // The author of a granted or alternate line names ITSELF in that line's label.
            if !def.digivolve_grants.is_empty() {
                add(def.name, DisplayKind::Name);
            }
            if !def.conditional_digivolve_from.is_empty() {
                add(def.name, DisplayKind::Name);
            }
            for property in def.properties {
                match property {
                    crate::Property::Partition { specs } => {
                        for spec in *specs {
                            if let Some(key) = spec.name {
                                add(key, DisplayKind::Name);
                            }
                        }
                    }
                    crate::Property::Decode { spec } => {
                        for key in spec.trait_fragments {
                            add(key, DisplayKind::Trait);
                        }
                    }
                    _ => {}
                }
            }
            for spec in def.inherited_decode {
                for key in spec.trait_fragments {
                    add(key, DisplayKind::Trait);
                }
            }
            for req in def.digixros {
                for spec in req.materials {
                    match spec.name {
                        crate::NameRequirement::Any => {}
                        crate::NameRequirement::Exact(names)
                        | crate::NameRequirement::Contains(names) => {
                            for name in names {
                                add(name, DisplayKind::Name);
                            }
                        }
                    }
                    for (field, set) in [
                        (DisplayKind::Trait, spec.traits),
                        (DisplayKind::Trait, spec.any_traits),
                        (DisplayKind::Trait, spec.trait_fragments),
                    ] {
                        for key in set {
                            add(key, field);
                        }
                    }
                }
            }
        }
        out
    }

    fn comparison_keys() -> Vec<(&'static str, &'static str, &'static str)> {
        display_sites()
            .into_iter()
            .map(|(card, key, kind)| (card, key, kind.description()))
            .collect()
    }

    fn display_manifest() -> serde_json::Value {
        serde_json::json!({
            "sites": display_sites(),
            "renames": crate::rename_declarations().iter().map(|r| r.token()).collect::<std::collections::BTreeSet<_>>(),
            "residue": crate::display_name::residue_rows().collect::<Vec<_>>()
        })
    }

    #[test]
    #[ignore = "export compiled display declarations for tools/gen-display-names.py"]
    fn export_display_manifest() {
        let path = std::env::var("ENGINE_DISPLAY_MANIFEST").expect("output path");
        std::fs::write(path, serde_json::to_vec(&display_manifest()).unwrap()).unwrap();
    }

    #[test]
    fn web_rename_names_cover_the_compiled_declarations() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let mut child = std::process::Command::new("node")
            .arg(format!("{root}/tools/gen-card-names.mjs"))
            .args(["--stdout", "--names-stdin"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("start rename generator");
        serde_json::to_writer(child.stdin.take().unwrap(), &display_manifest()["renames"]).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let generated: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let checked_in: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(format!("{root}/web/src/lib/card-names.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(checked_in, generated, "run node tools/gen-card-names.mjs");
    }

    /// GUARD 1a. A comparison string with no row prints as itself, which is the defect this table
    /// exists to undo — for three of the four languages.
    #[test]
    fn every_comparison_string_a_label_can_print_has_a_display_row() {
        let table = DisplayTable::load();
        let known: std::collections::HashSet<&str> =
            table.rows.iter().map(|(key, _)| *key).collect();
        let keys = comparison_keys();
        let mut offenders: Vec<String> = keys
            .iter()
            .filter(|(_, key, _)| !known.contains(key))
            .map(|(card, key, field)| {
                format!(
                    "{card} {field}: \"{key}\" has no display row, so the label prints the \
                     comparison string itself in all four languages"
                )
            })
            .collect();
        offenders.sort();
        offenders.dedup();
        assert!(
            keys.len() > 1000,
            "the scan read only {} comparison string slot(s) — it has stopped matching",
            keys.len()
        );
        assert!(
            offenders.is_empty(),
            "{} comparison string(s) with no display row: {offenders:#?}",
            offenders.len()
        );
        let distinct: std::collections::HashSet<&str> =
            keys.iter().map(|(_, key, _)| *key).collect();
        println!(
            "{} comparison string slot(s), {} distinct key(s), {} display row(s), 0 without a row",
            keys.len(),
            distinct.len(),
            table.rows.len()
        );
    }

    /// Cells no face of that language prints — the whole question of guard 1b, as a pure function
    /// so the controls can hand it a row nobody wrote.
    fn cells_no_face_prints(rows: &[(&str, [&str; 4])], faces: &[String; 4]) -> Vec<String> {
        let mut out = Vec::new();
        for (key, cells) in rows {
            for (language, ((cell, face), lang)) in
                cells.iter().zip(faces).zip(PROMPT_LANGS).enumerate()
            {
                // An en fragment enumeration is checked piece by piece (the face prints
                // "[Aqua] or [Sea Animal]", never the slash).
                let pieces: Vec<&str> = if language == 0 && cell.contains('/') {
                    cell.split('/').collect()
                } else {
                    vec![cell]
                };
                for piece in pieces {
                    if !face.contains(piece) {
                        out.push(format!(
                            "\"{key}\" [{lang}] «{piece}» — no card is printed with that wording"
                        ));
                    }
                }
            }
        }
        out
    }

    /// GUARD 1b. A display cell is official wording or it is an invented translation, and an
    /// invented one is worse than the identifier: the player cannot find it on any card either,
    /// and it reads as if they could.
    #[test]
    fn every_display_cell_is_wording_some_face_of_that_language_prints() {
        let faces = printed_faces();
        let table = DisplayTable::load();
        let rows: Vec<(&str, [&str; 4])> = table.rows.iter().map(|(k, c)| (*k, *c)).collect();
        let mut offenders = cells_no_face_prints(&rows, &faces);
        let overrides: Vec<(&str, [&str; 4])> =
            table.overrides.iter().map(|(_, k, c)| (*k, *c)).collect();
        offenders.extend(cells_no_face_prints(&overrides, &faces));
        assert!(
            offenders.is_empty(),
            "{} display cell(s) no official face prints: {offenders:#?}",
            offenders.len()
        );
        println!(
            "{} display row(s) and {} override row(s) × 4 cells checked against the corpus, 0 invented",
            rows.len(),
            overrides.len()
        );
    }

    /// The control pair for guard 1b: an invented row reds in every language, a real one is silent.
    #[test]
    fn the_display_cell_gate_catches_an_invented_word_and_spares_a_printed_one() {
        let faces = printed_faces();
        let invented: [(&str, [&str; 4]); 1] = [(
            "ゾンダーモン",
            ["Zondermon", "ゾンダーモン", "佐恩德獸", "佐恩德兽"],
        )];
        let caught = cells_no_face_prints(&invented, &faces);
        assert_eq!(
            caught.len(),
            4,
            "an invented residue row has to red in all four languages: {caught:#?}"
        );
        let real: [(&str, [&str; 4]); 1] = [(
            "ガルルモン",
            ["Garurumon", "ガルルモン", "加魯魯獸", "加鲁鲁兽"],
        )];
        assert!(
            cells_no_face_prints(&real, &faces).is_empty(),
            "the four official names of one card are not a finding"
        );
    }

    /// The words a site's displayed cell asks the referring face for — the en cell of a fragment
    /// enumeration piece by piece, every other cell whole.
    fn displayed_words(card: &str, key: &'static str, language: usize) -> Vec<&'static str> {
        display_cell_words(
            crate::display_name::display_name_for(card, key, language),
            language,
        )
    }

    /// Guard 1e's whole question, pure so the controls can hand it a site list of their own:
    /// the sites whose displayed cell the REFERRING card's face does not print and that
    /// `exempt` does not name, and the exemptions that are dead — naming no site, or a site
    /// whose face now prints the cell.
    fn sites_off_the_referring_face(
        sites: &[(&'static str, &'static str, &'static str)],
        faces: &HashMap<String, [String; 4]>,
        exempt: &[(&'static str, &'static str, &'static str, &'static str)],
    ) -> Vec<String> {
        let mut out = Vec::new();
        let mut exempt_used = vec![false; exempt.len()];
        let site_keys: std::collections::HashSet<(&str, &str)> =
            sites.iter().map(|(card, key, _)| (*card, *key)).collect();
        let mut seen = std::collections::HashSet::new();
        for (card, key, field) in sites {
            if !seen.insert((*card, *key)) {
                continue;
            }
            let Some(face) = faces.get(*card) else {
                out.push(format!(
                    "{card} {field}: no corpus row to hold \"{key}\" to"
                ));
                continue;
            };
            for (language, lang) in PROMPT_LANGS.iter().enumerate() {
                let words = displayed_words(card, key, language);
                if words.iter().all(|word| face[language].contains(word)) {
                    continue;
                }
                match exempt
                    .iter()
                    .position(|(c, k, l, _)| c == card && k == key && l == lang)
                {
                    Some(at) => {
                        if let Some(slot) = exempt_used.get_mut(at) {
                            *slot = true;
                        }
                    }
                    None => out.push(format!(
                        "{card} {field} [{lang}]: the label prints «{}», which {card}'s own face \
                         does not — another official spelling is on that face (regenerate the \
                         override table) or none is (say why in residue::UNPRINTED_SITES)",
                        words.join("/")
                    )),
                }
            }
        }
        for ((card, key, lang, why), used) in exempt.iter().zip(exempt_used) {
            if why.trim().is_empty() {
                out.push(format!(
                    "UNPRINTED_SITES ({card}, {key}, {lang}) gives no reason"
                ));
            }
            if !site_keys.contains(&(*card, *key)) {
                out.push(format!(
                    "UNPRINTED_SITES ({card}, {key}, {lang}) names a site no card prints — delete it"
                ));
            } else if !used {
                out.push(format!(
                    "UNPRINTED_SITES ({card}, {key}, {lang}) is dead: that face now prints the \
                     cell — delete it"
                ));
            }
        }
        out
    }

    /// GUARD 1e. A split spelling follows the referencing card: what a label prints for a site is
    /// on THAT card's own face in that language — the pool's cell where the card prints it, the
    /// override where the card prints the other spelling. The exceptions are the sites whose
    /// face prints no spelling at all, each named with its reason, and none of those may be dead.
    #[test]
    fn every_site_prints_the_spelling_on_the_referring_cards_own_face() {
        let faces = card_faces();
        let sites = comparison_keys();
        let exempt: Vec<_> = crate::display_name::unprinted_sites().collect();
        let offenders = sites_off_the_referring_face(&sites, &faces, &exempt);
        assert!(
            sites.len() > 1000,
            "the scan read only {} site(s) — it has stopped matching",
            sites.len()
        );
        assert!(
            offenders.is_empty(),
            "{} site(s) printing a spelling the referring face does not, or dead exemptions: \
             {offenders:#?}",
            offenders.len()
        );
        let distinct: std::collections::HashSet<(&str, &str)> =
            sites.iter().map(|(card, key, _)| (*card, *key)).collect();
        println!(
            "{} (card, key) site(s) × 4 languages read off the referring face, {} override row(s), \
             {} unprinted site(s) with a reason",
            distinct.len(),
            crate::display_name::override_rows().count(),
            exempt.len()
        );
    }

    /// The control pair for guard 1e: the pool's spelling on a card that prints the other one
    /// reds, the override is silent, and an exemption that names a printed site is dead.
    #[test]
    fn the_referring_face_gate_catches_the_pools_spelling_and_spares_the_cards_own() {
        let faces = card_faces();
        let Some(bt10_013) = faces.get("BT10-013") else {
            panic!("BT10-013 has no corpus row");
        };
        // The pool's row says 多魯路獸; BT10-013's zh-Hant face says 多路路獸, and only that.
        assert!(bt10_013[2].contains("多路路獸") && !bt10_013[2].contains("多魯路獸"));
        assert_eq!(
            crate::display_name::display_name_for("BT10-013", "ドルルモン", 2),
            "多路路獸"
        );
        let site = [("BT10-013", "ドルルモン", "XrosMaterialSpec.name_exact")];
        assert!(sites_off_the_referring_face(&site, &faces, &[]).is_empty());
        // A card that prints the pool's spelling reads the pool's row and is silent too.
        let site = [("BT19-033", "ドルルモン", "Op::OverrideCardInfo")];
        assert!(sites_off_the_referring_face(&site, &faces, &[]).is_empty());
        // A site with neither spelling on its face reds without a reason and is silent with one;
        // the reason is dead once it names a site whose face prints the cell.
        let site = [("BT15-060", "アグモン", "XrosMaterialSpec.any_names_exact")];
        let caught = sites_off_the_referring_face(&site, &faces, &[]);
        assert_eq!(caught.len(), 1, "{caught:#?}");
        assert!(caught[0].contains("[zh-Hant]"), "{caught:#?}");
        let reason = [(
            "BT15-060",
            "アグモン",
            "zh-Hant",
            "the zh-Hant text omits the line",
        )];
        assert!(sites_off_the_referring_face(&site, &faces, &reason).is_empty());
        let dead = [("BT15-060", "アグモン", "ja", "the ja face prints it")];
        let caught = sites_off_the_referring_face(&site, &faces, &dead);
        assert_eq!(caught.len(), 2, "{caught:#?}");
        assert!(caught.iter().any(|f| f.contains("is dead")), "{caught:#?}");
        let stray = [("BT1-001", "アグモン", "ja", "nobody prints this")];
        let caught = sites_off_the_referring_face(&site, &faces, &stray);
        assert!(
            caught
                .iter()
                .any(|f| f.contains("names a site no card prints")),
            "{caught:#?}"
        );
    }

    /// GUARD 1c. The generated half is generated: a file nobody regenerates drifts from the
    /// corpus one re-scrape at a time, and nothing would say so.
    #[test]
    fn the_checked_in_display_table_is_what_the_generator_produces_today() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let mut child = std::process::Command::new("python3")
            .arg(format!("{root}/tools/gen-display-names.py"))
            .args(["--stdout", "--manifest", "-"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("start display generator");
        serde_json::to_writer(
            child.stdin.take().expect("generator stdin"),
            &display_manifest(),
        )
        .unwrap();
        let out = child.wait_with_output();
        let out = match out {
            Ok(out) => out,
            Err(why) => panic!(
                "could not run tools/gen-display-names.py ({why}) — refusing to pass a gate that \
                 never compared anything"
            ),
        };
        assert!(
            out.status.success(),
            "tools/gen-display-names.py failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let produced = String::from_utf8_lossy(&out.stdout);
        let checked_in = include_str!("../internals/display_name/generated.rs");
        assert_eq!(
            produced.lines().count(),
            checked_in.lines().count(),
            "run `python3 tools/gen-display-names.py`: the checked-in table has {} line(s), the \
             generator produces {}",
            checked_in.lines().count(),
            produced.lines().count()
        );
        for (at, (mine, theirs)) in produced.lines().zip(checked_in.lines()).enumerate() {
            assert_eq!(
                mine,
                theirs,
                "run `python3 tools/gen-display-names.py`: line {} of the checked-in table has \
                 drifted from what the generator produces",
                at + 1
            );
        }
        println!(
            "the checked-in display table reproduces byte for byte ({} lines)",
            checked_in.lines().count()
        );
    }

    /// Every bracketed token an engine-built label writes in language L that L's column does not
    /// carry — pure, so the control can hand it the pre-fix label shape.
    fn untranslated_label_tokens(label: &PromptText, table: &DisplayTable) -> Vec<String> {
        let texts = [&label.en, &label.ja, &label.zh_hant, &label.zh_hans];
        let mut out = Vec::new();
        for ((text, column), lang) in texts.iter().zip(&table.columns).zip(PROMPT_LANGS) {
            for token in bracketed(text) {
                if !column.contains(token.as_str()) {
                    out.push(format!("[{lang}] «{token}» in «{text}»"));
                }
            }
        }
        out
    }

    /// GUARD 2. Every label the engine BUILDS, in all four languages: the §8-1-2-1 line choice,
    /// the DigiXros headings and the ＜Partition＞ prompts. A bracket holding a comparison string
    /// is the defect; a bracket holding that language's own wording is the fix, and only the
    /// table can tell them apart.
    #[test]
    fn every_engine_built_label_brackets_only_wording_the_table_carries() {
        let table = DisplayTable::load();
        let registry = Registry::new(super::all_cards());
        let (mut labels, mut tokens) = (0usize, 0usize);
        let mut offenders = Vec::new();
        for def in super::all_cards() {
            let built = crate::sim::every_requirement_label(def, &registry)
                .into_iter()
                .chain(crate::sim::every_xros_label(def))
                .chain(crate::sim::every_partition_label(def));
            for label in built {
                labels += 1;
                tokens += [&label.en, &label.ja, &label.zh_hant, &label.zh_hans]
                    .into_iter()
                    .map(|text| bracketed(text).len())
                    .sum::<usize>();
                for finding in untranslated_label_tokens(&label, &table) {
                    offenders.push(format!("{}: {finding}", def.number));
                }
            }
        }
        assert!(
            labels > 3000,
            "the scan built only {labels} label(s) — it has stopped matching"
        );
        assert!(
            offenders.is_empty(),
            "{} engine-built label bracket(s) holding an untranslated identifier: {offenders:#?}",
            offenders.len()
        );
        println!("{labels} engine-built label(s), {tokens} bracketed token(s), 0 untranslated");
    }

    /// The control pair for guard 2: the shape the label had before the table existed — the
    /// Japanese comparison string in every language — and the shape it has now.
    #[test]
    fn the_engine_label_gate_catches_the_comparison_string_and_spares_the_translation() {
        let table = DisplayTable::load();
        let before = PromptText::new(
            "Requirement: Name contains: [ガルルモン] → 3",
            "進化条件: 名称に含む: [ガルルモン] → 3",
            "進化條件: 名稱包含: [ガルルモン] → 3",
            "进化条件: 名称包含: [ガルルモン] → 3",
        );
        let caught = untranslated_label_tokens(&before, &table);
        assert_eq!(
            caught.len(),
            3,
            "the Japanese name is the ja column's own cell and a finding in the other three: \
             {caught:#?}"
        );
        let after = PromptText::new(
            "Requirement: [Garurumon] in name → Cost 3",
            "進化条件: 名称に「ガルルモン」を含む → コスト3",
            "進化條件: 名稱包含「加魯魯獸」 → 消耗值3",
            "进化条件: 名称中包含“加鲁鲁兽” → 费用3",
        );
        assert!(
            untranslated_label_tokens(&after, &table).is_empty(),
            "each language's own name is not a finding"
        );
        // The ＜Partition＞ gate before it read the table: the Japanese name in every quote.
        let partition = PromptText::new(
            "＜Partition ([ウォーグレイモン] & [メタルガルルモン])＞: play?",
            "≪パーティション《「ウォーグレイモン」＆「メタルガルルモン」》≫：登場させる？",
            "《分裂《「ウォーグレイモン」＆「メタルガルルモン」》》：登場？",
            "《分裂<“ウォーグレイモン”&“メタルガルルモン”>》：登场？",
        );
        assert_eq!(
            untranslated_label_tokens(&partition, &table).len(),
            6,
            "two Japanese names in each of the three other languages"
        );
        // The en enumeration of a fragment brackets its pieces, and each piece is a column word.
        let pieces = PromptText::new(
            "Requirement: [Dragon], [saur], or [Ceratopsian] in any trait → Cost 2",
            "進化条件: 特徴に「竜」を含む → コスト2",
            "進化條件: 含有「龍」特徵 → 消耗值2",
            "进化条件: 特征中包含“龙” → 费用2",
        );
        assert!(untranslated_label_tokens(&pieces, &table).is_empty());
    }

    /// Whether a template sample is printed on `face`. An English sample that enumerates two or
    /// more bracketed pieces ("[Avian], [Bird], [Beast], [Animal], or [Sovereign] in any trait")
    /// is a composition no single face prints — each face enumerates its own family — so it is
    /// checked the way the cells guard checks an enumeration: every `[X]` piece on a face, and
    /// the fixed tail after the last piece on a face. Everything else is checked whole.
    fn template_sample_on_face(language: usize, text: &str, face: &str) -> bool {
        if face.contains(text) {
            return true;
        }
        let pieces: Vec<String> = bracketed(text)
            .into_iter()
            .filter(|piece| text.contains(&format!("[{piece}]")))
            .collect();
        if language != 0 || pieces.len() < 2 {
            return false;
        }
        let Some(tail) = text.rsplit(']').next() else {
            return false;
        };
        !tail.trim().is_empty()
            && face.contains(tail)
            && pieces
                .iter()
                .all(|piece| face.contains(&format!("[{piece}]")))
    }

    /// GUARD 2b. The fixed wording of an engine-built label — the sentence around the bracket —
    /// is quoted from a face of that language too: `label_wording::samples` instantiates every
    /// template with a key some face carries, and each result has to be printed somewhere
    /// ([`template_sample_on_face`] for the one composed English shape).
    #[test]
    fn every_engine_label_template_is_wording_some_face_prints() {
        let faces = printed_faces();
        let samples = crate::label_wording::samples();
        let offenders: Vec<String> = samples
            .iter()
            .filter(|(_, language, text)| {
                !faces
                    .get(*language)
                    .is_some_and(|face| template_sample_on_face(*language, text, face))
            })
            .map(|(what, language, text)| {
                format!(
                    "{what} [{}] «{text}» — no card is printed with that wording",
                    PROMPT_LANGS.get(*language).copied().unwrap_or("?")
                )
            })
            .collect();
        assert!(
            samples.len() > 40,
            "only {} template sample(s) — the list has stopped enumerating",
            samples.len()
        );
        assert!(
            offenders.is_empty(),
            "{} engine label template(s) no official face prints: {offenders:#?}",
            offenders.len()
        );
        println!(
            "{} engine label template sample(s) found on a face of their language",
            samples.len()
        );
    }

    /// The control pair for guard 2b's composed English shape: the pieces and the tail each on
    /// a face passes, a tail no face prints reds, and the piecewise read never opens for a
    /// single-piece sample or for another language.
    #[test]
    fn the_template_gate_reads_an_english_enumeration_by_its_pieces_and_tail() {
        let face = "w/[Avian], [Bird] or [Fairy] in any of its traits … [Aqua] or [Sea Animal] in any trait";
        assert!(template_sample_on_face(
            0,
            "[Avian], [Bird], [Beast], [Animal], or [Fairy] in any trait",
            &face.replace("[Fairy]", "[Fairy], [Beast], [Animal]"),
        ));
        assert!(
            !template_sample_on_face(0, "[Avian] or [Bird] in any traits whatsoever", face),
            "a tail nobody prints is the finding"
        );
        assert!(
            !template_sample_on_face(0, "[Avian] or [Wyvern] in any trait", face),
            "a piece nobody prints is the finding"
        );
        assert!(
            !template_sample_on_face(0, "[Bird] in every trait", face),
            "one piece is checked whole"
        );
        assert!(
            !template_sample_on_face(
                1,
                "特徴に「鳥」/「獣」を含む",
                "特徴に「鳥」を含む 特徴に「獣」を含む"
            ),
            "the piecewise read is English-only"
        );
    }

    /// The findings for one card's DigiXros slots: a slot whose requirement lives in an `is`
    /// closure and carries no heading (the composed heading would then omit that half), and a
    /// heading cell the card's own face of that language does not print verbatim.
    fn xros_heading_offenders(
        number: &str,
        slots: &[(bool, Option<&PromptText>)],
        faces: &[String; 4],
    ) -> Vec<String> {
        let mut out = Vec::new();
        for (index, (has_closure, heading)) in slots.iter().enumerate() {
            match heading {
                None if *has_closure => out.push(format!(
                    "{number} slot {index}: an `is` closure with no `heading` — the composed \
                     heading cannot state what the closure asks, so the card has to quote the \
                     slot off its own faces"
                )),
                None => {}
                Some(heading) => {
                    let cells = [&heading.en, &heading.ja, &heading.zh_hant, &heading.zh_hans];
                    for ((cell, face), lang) in cells.iter().zip(faces).zip(PROMPT_LANGS) {
                        if cell.is_empty() || !face.contains(cell.as_ref()) {
                            out.push(format!(
                                "{number} slot {index} [{lang}] «{cell}» is not on the card's \
                                 own face"
                            ));
                        }
                    }
                }
            }
        }
        out
    }

    /// GUARD. A DigiXros slot the data fields cannot state in full (an `is` closure) carries the
    /// slot's own heading, and every heading cell is quoted VERBATIM from the card's own face of
    /// that language — the count and the cross-material constraint included, since the faces
    /// place those differently from line to line and a composed heading would guess.
    #[test]
    fn every_digixros_closure_slot_carries_a_heading_quoted_from_its_own_face() {
        let faces = card_faces();
        let (mut closures, mut headings) = (0usize, 0usize);
        let mut offenders = Vec::new();
        for def in super::all_cards() {
            let slots: Vec<(bool, Option<&PromptText>)> = def
                .digixros
                .iter()
                .flat_map(|req| req.materials.iter())
                .map(|spec| (spec.is.is_some(), spec.heading.map(crate::HeadingRef::text)))
                .collect();
            if slots.is_empty() {
                continue;
            }
            closures += slots.iter().filter(|(has_closure, _)| *has_closure).count();
            headings += slots
                .iter()
                .filter(|(_, heading)| heading.is_some())
                .count();
            let Some(own) = faces.get(def.number) else {
                if slots
                    .iter()
                    .any(|(has_closure, heading)| *has_closure || heading.is_some())
                {
                    offenders.push(format!(
                        "{}: no corpus row to quote a heading from",
                        def.number
                    ));
                }
                continue;
            };
            offenders.extend(xros_heading_offenders(def.number, &slots, own));
        }
        assert!(
            closures >= 4 && headings >= closures,
            "the scan found {closures} closure slot(s) and {headings} heading(s) — it has \
             stopped matching"
        );
        assert!(
            offenders.is_empty(),
            "{} DigiXros slot heading finding(s): {offenders:#?}",
            offenders.len()
        );
        println!(
            "{closures} DigiXros closure slot(s), {headings} authored heading(s), every cell on \
             the card's own face"
        );
    }

    /// The control pair for the DigiXros heading gate: a closure slot without a heading reds, a
    /// heading cell off the face reds in that language only, and a fully quoted slot is silent.
    #[test]
    fn the_digixros_heading_gate_catches_a_bare_closure_and_a_translated_cell() {
        let faces: [String; 4] = [
            "DigiXros -2: 1 Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait".into(),
            "デジクロス-2:Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード1枚".into(),
            "數碼合體-2:1張Lv.5以下、有記載「孫悟空獸」或擁有「SW」特徵的數碼寶貝卡".into(),
            "数码合体-2：1张等级不高于Lv.5，且记述有“悟空兽”或拥有“SW”特征的数码宝贝卡牌".into(),
        ];
        let quoted = PromptText::new(
            "Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait",
            "Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード",
            "Lv.5以下、有記載「孫悟空獸」或擁有「SW」特徵的數碼寶貝卡",
            "等级不高于Lv.5，且记述有“悟空兽”或拥有“SW”特征的数码宝贝卡牌",
        );
        let translated = PromptText::new(
            "Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait",
            "Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード",
            "Lv.5 以下、有記載「孫悟空獸」或擁有「SW」特徵的數碼寶貝卡",
            "等级不高于Lv.5，且记述有“悟空兽”或拥有“SW”特征的数码宝贝卡牌",
        );
        let bare = xros_heading_offenders("CONTROL", &[(true, None)], &faces);
        assert_eq!(bare.len(), 1, "a closure slot with no heading: {bare:#?}");
        assert!(bare[0].contains("no `heading`"));
        assert!(
            xros_heading_offenders("CONTROL", &[(true, Some(&quoted)), (false, None)], &faces)
                .is_empty(),
            "a quoted slot and a plain data slot are silent"
        );
        let off = xros_heading_offenders("CONTROL", &[(true, Some(&translated))], &faces);
        assert_eq!(
            off.len(),
            1,
            "the spaced zh-Hant cell is the finding, and the other three are not: {off:#?}"
        );
        assert!(off[0].contains("[zh-Hant]"));
    }

    /// GUARD 1d. A hand-written residue row is a key some card compares: a row nobody asks for is
    /// a translation kept alive by hand, and it drifts unread. (A generated row is a compared
    /// key by construction.)
    #[test]
    fn every_residue_row_is_a_key_some_card_compares() {
        let compared: std::collections::HashSet<&str> = comparison_keys()
            .into_iter()
            .map(|(_, key, _)| key)
            .collect();
        let dead: Vec<&str> = crate::display_name::residue_keys()
            .filter(|key| !compared.contains(key))
            .collect();
        assert!(
            dead.is_empty(),
            "{} residue row(s) no card compares — delete them: {dead:?}",
            dead.len()
        );
    }

    /// Guard 3's whole question over any source list: `(prompts, tokens, offenders)`.
    fn prompt_bracket_offenders(
        sources: &[(String, [String; 4])],
        faces: &[String; 4],
    ) -> (usize, usize, Vec<String>) {
        let mut tokens = 0;
        let mut offenders = Vec::new();
        for (number, four) in sources {
            for ((text, face), lang) in four.iter().zip(faces).zip(PROMPT_LANGS) {
                for token in bracketed(text) {
                    tokens += 1;
                    if !face.contains(&token) {
                        offenders.push(format!("{number} [{lang}] «{token}»"));
                    }
                }
            }
        }
        offenders.sort();
        offenders.dedup();
        (sources.len(), tokens, offenders)
    }

    /// GUARD 3. The hand-written half: a card's own `PromptText`. Its bracketed tokens are held to
    /// the whole POOL's faces in that language rather than to the card's own — a sibling gate
    /// already asks the narrower question, and this one is about the language, which is why
    /// 「Legend-Arms」 in a zh-Hant prompt passes (zh-Hant faces print it) while [Garurumon] there
    /// would not.
    #[test]
    fn every_hand_written_prompt_brackets_only_wording_that_language_prints() {
        let faces = printed_faces();
        let mut sources = authored_prompts(false);
        sources.extend(authored_prompts(true));
        let (prompts, tokens, offenders) = prompt_bracket_offenders(&sources, &faces);
        assert!(
            tokens > 400,
            "the scan read only {tokens} bracketed prompt token(s) — it has stopped matching"
        );
        assert!(
            offenders.is_empty(),
            "{} prompt bracket(s) holding wording that language does not print: {offenders:#?}",
            offenders.len()
        );
        println!("{prompts} hand-written prompt(s), {tokens} bracketed token(s), 0 offenders");
    }

    /// The control pair for guard 3. No allowlist exists, so the negative control has to be a
    /// shape that genuinely passes: official zh-Hant faces DO print 「Legend-Arms」.
    #[test]
    fn the_prompt_bracket_gate_catches_an_english_name_in_a_chinese_prompt() {
        let faces = printed_faces();
        let offender = [
            "Choose 1 [Garurumon]",
            "「ガルルモン」を1体選ぶ",
            "選擇 1 隻「Garurumon」",
            "选择 1 只「加鲁鲁兽」",
        ]
        .map(str::to_owned);
        let (_, _, caught) =
            prompt_bracket_offenders(&[("CONTROL".to_string(), offender.clone())], &faces);
        assert_eq!(
            caught,
            vec!["CONTROL [zh-Hant] «Garurumon»".to_string()],
            "an English name inside a zh-Hant prompt is the finding, and the other three are not"
        );
        let clean = [
            "Choose 1 [Legend-Arms] card",
            "「Legend-Arms」のカードを1枚選ぶ",
            "選擇 1 張「Legend-Arms」卡片",
            "选择 1 张「Legend-Arms」卡牌",
        ]
        .map(str::to_owned);
        let (prompts, tokens, caught) =
            prompt_bracket_offenders(&[("CONTROL".to_string(), clean.clone())], &faces);
        assert_eq!((prompts, tokens), (1, 4));
        assert!(
            caught.is_empty(),
            "every language's faces print Legend-Arms in Latin letters: {caught:#?}"
        );
    }

    // ---- Traits compare on the Japanese printed string (ADR-0015). ----

    /// The Japanese type cells the printed face contradicts the dump on, with the face as
    /// evidence (docs/official-card-text-overrides.md, 「日文語料 type 欄漏印」): the dump's ja row
    /// is empty where the card prints these.
    const JA_TYPE_OVERRIDES: &[(&str, &[&str])] = &[
        ("BT11-095", &["クロスハート", "ブルーフレア", "ジェネラル"]),
        ("ST13-16", &["Legend-Arms"]),
    ];

    /// Card number → the type cell as the Japanese face prints it, the dump corrected by
    /// [`JA_TYPE_OVERRIDES`].
    fn printed_ja_types() -> HashMap<String, Vec<String>> {
        #[derive(serde::Deserialize)]
        struct Loc {
            digi_types: Option<Vec<String>>,
        }
        #[derive(serde::Deserialize)]
        struct Card {
            card_number: String,
            localizations: HashMap<String, Loc>,
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../storage/cards.jsonl");
        let text = printed_corpus_at(Path::new(path));
        let mut out = HashMap::new();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let Ok(card) = serde_json::from_str::<Card>(line) else {
                continue;
            };
            let types = card
                .localizations
                .get("ja")
                .and_then(|l| l.digi_types.clone())
                .unwrap_or_default()
                .into_iter()
                .map(|t| t.trim().to_string())
                .collect();
            out.insert(card.card_number, types);
        }
        for (number, types) in JA_TYPE_OVERRIDES {
            out.insert(
                (*number).to_string(),
                types.iter().map(|t| (*t).to_string()).collect(),
            );
        }
        out
    }

    /// The finding for one card, or none: `traits` has to be the printed row, element for element.
    fn type_cell_finding(number: &str, traits: &[&str], printed: &[String]) -> Option<String> {
        (traits
            .iter()
            .copied()
            .ne(printed.iter().map(String::as_str)))
        .then(|| format!("{number}: `traits` is {traits:?}, the Japanese face prints {printed:?}"))
    }

    /// GUARD. A card's `traits` IS its Japanese type cell — transcribed by card number, never
    /// translated from the English face: the English face mistranslated 水棲型 as [Sea Animal] on
    /// five cards, 鳥型 as [Bird] and 珍獣型 as [Elusive Beast], and every requirement line that
    /// named those traits missed those cards. Zero exceptions: a dump row the face contradicts is
    /// corrected in [`JA_TYPE_OVERRIDES`] with the face as evidence, not excused here.
    #[test]
    fn a_cards_traits_are_its_japanese_type_cell() {
        let printed = printed_ja_types();
        let (mut compared, mut overridden) = (0usize, 0usize);
        let mut wrong = Vec::new();
        for def in super::all_cards() {
            let Some(row) = printed.get(def.number) else {
                continue; // a token has no card-list entry
            };
            compared += 1;
            if JA_TYPE_OVERRIDES.iter().any(|(n, _)| *n == def.number) {
                overridden += 1;
            }
            wrong.extend(type_cell_finding(
                def.number,
                &def.traits
                    .iter()
                    .copied()
                    .map(crate::TypeTrait::as_str)
                    .collect::<Vec<_>>(),
                row,
            ));
        }
        assert!(
            compared > 3000,
            "only {compared} cards were compared against the dump — the join broke and this gate is \
             passing vacuously"
        );
        assert_eq!(
            overridden,
            JA_TYPE_OVERRIDES.len(),
            "an override row names a card this pool no longer holds"
        );
        wrong.sort();
        assert!(
            wrong.is_empty(),
            "{} card file(s) whose `traits` is not the Japanese type cell:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
        println!(
            "{compared} card(s) whose `traits` equal the Japanese type cell ({overridden} through \
             an override), 0 differ"
        );
    }

    /// The control pair for the type-cell gate: the English transcription is the finding, the
    /// Japanese one is silent.
    #[test]
    fn the_type_cell_gate_catches_the_english_face_and_spares_the_japanese_one() {
        let printed = vec!["水棲型".to_string()];
        assert!(
            type_cell_finding("BT2-024", &["Sea Animal"], &printed).is_some(),
            "the English mistranslation has to be a finding"
        );
        assert!(
            type_cell_finding("BT2-024", &["水棲型", "X抗体"], &printed).is_some(),
            "an extra word is a finding"
        );
        assert!(type_cell_finding("BT2-024", &["水棲型"], &printed).is_none());
    }

    /// Printed form and attribute vocabulary comes from the actual cell definitions.
    fn cell_words() -> Vec<&'static str> {
        let mut words: Vec<_> = crate::Attribute::ALL
            .iter()
            .flat_map(|a| a.as_trait().iter().copied())
            .chain(
                crate::Form::ALL
                    .iter()
                    .flat_map(|f| f.as_trait().iter().copied()),
            )
            .collect();
        words.sort_unstable();
        words.dedup();
        words
    }

    /// The cell words that are NOT also a type-cell word somewhere in the pool — the ones a
    /// `traits` list may never carry. 「不明」 and 「アプモン」 are printed as types too (Calumon's
    /// three cells; the App Drivers' type cell), so the pool decides, not a hand list.
    fn forbidden_type_words(printed: &HashMap<String, Vec<String>>) -> Vec<&'static str> {
        cell_words()
            .into_iter()
            .filter(|w| !printed.values().flatten().any(|t| t == w))
            .collect()
    }

    /// The type vocabulary has an official source and excludes form-only and attribute-only words.
    #[test]
    fn a_form_or_attribute_word_is_never_written_as_a_type() {
        let printed = printed_ja_types();
        let forbidden = forbidden_type_words(&printed);
        assert!(
            forbidden.contains(&"ワクチン種") && forbidden.contains(&"究極体"),
            "the forbidden list has stopped looking like the cell vocabulary: {forbidden:?}"
        );
        assert!(
            !forbidden.contains(&"不明") && !forbidden.contains(&"アプモン"),
            "「不明」 and 「アプモン」 are printed as types and must stay allowed: {forbidden:?}"
        );
        // `rule_traits` is not looked at: a 〈ルール〉 clause may grant a cell word (シスタモン
        // ノワール's データ種, BT17-077's フリー), and that is a trait the card HAS, not a cell.
        let mut offenders = Vec::new();
        for def in super::all_cards() {
            for t in def.traits {
                if forbidden.contains(&t.as_str()) {
                    offenders.push(format!("{}: {t:?} written as a type", def.number));
                }
            }
        }
        for cell in crate::TypeTrait::ALL {
            if !printed.values().flatten().any(|word| word == cell.as_str()) {
                offenders.push(format!(
                    "type cell {:?} has no official source",
                    cell.as_str()
                ));
            }
        }
        offenders.sort();
        assert!(
            offenders.is_empty(),
            "{} form / attribute word(s) written as a type: {offenders:#?}",
            offenders.len()
        );
    }

    // ---- 「特徴に「X」を含む」: the family reads. ----

    /// The fragments a Japanese text prints as 「特徴に「X」を含む」 (also 「特徴「X」を含む」 inside a
    /// ≪デコード≫ spec): every 「…」 token of the OR-list (joined with `/` or か) in front of each
    /// を含む whose head is 特徴, never a 名称に…を含む list.
    fn printed_trait_fragments(ja: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = ja;
        while let Some(at) = rest.find("を含む") {
            let before = &rest[..at];
            // Walk back over `「X」`, `/「X」` … to the head that introduces the list.
            let mut tokens = Vec::new();
            let mut tail = before;
            while let Some(close) = tail.strip_suffix('」') {
                let Some(open) = close.rfind('「') else {
                    break;
                };
                tokens.push(close[open + '「'.len_utf8()..].to_string());
                tail = &close[..open];
                // The list joins with `/` (「鳥」/「獣」) or か (「鳥」か「獣」).
                match tail.strip_suffix('/').or_else(|| tail.strip_suffix('か')) {
                    Some(t) => tail = t,
                    None => break,
                }
            }
            if !tokens.is_empty() && (tail.ends_with("特徴に") || tail.ends_with("特徴")) {
                tokens.reverse();
                out.extend(tokens);
            }
            rest = &rest[at + "を含む".len()..];
        }
        out
    }

    /// Trait fragments referenced by compiled queries and printed requirements.
    fn trait_fragment_sites() -> Vec<(&'static str, &'static str)> {
        let mut sites = Vec::new();
        for query in crate::card_query::query_declarations() {
            if query.kind() == crate::card_query::QueryKind::Trait(crate::TraitMatch::Contains) {
                sites.push((query.card().number, query.token()));
            }
        }
        for card in super::all_cards() {
            let mut add = |fragments: &'static [&'static str]| {
                sites.extend(fragments.iter().map(|fragment| (card.number, *fragment)));
            };
            for requirement in card.digivolve {
                add(requirement.trait_fragments);
            }
            for requirement in card.digixros {
                for material in requirement.materials {
                    add(material.trait_fragments);
                }
            }
            for property in card.properties {
                if let crate::Property::Decode { spec } = property {
                    add(spec.trait_fragments);
                }
            }
            for spec in card.inherited_decode {
                add(spec.trait_fragments);
            }
        }
        sites.sort_unstable();
        sites.dedup();
        sites
    }

    /// GUARD. 「特徴に「X」を含む」 is ONE contains rule on the Japanese trait (Q3377), not an
    /// enumeration of English keys. Both directions, over the whole pool: a face that prints the
    /// sentence has a fragment read for that X in its card file, and a fragment read in a card file
    /// is a sentence its own face prints. The closed list of sites is the corpus itself — printed
    /// by this test — so a new card printing the sentence cannot ship as an enumeration.
    #[test]
    fn a_trait_fragment_sentence_is_read_as_a_fragment() {
        let oracle = name_oracle();
        let (mut cards, mut reads) = (0usize, 0usize);
        let mut sites = Vec::new();
        let mut offenders = Vec::new();
        let declarations = trait_fragment_sites();
        for card in super::all_cards() {
            let number = card.number;
            let printed: std::collections::BTreeSet<String> = oracle
                .ja_text
                .get(number)
                .map(|ja| printed_trait_fragments(ja).into_iter().collect())
                .unwrap_or_default();
            let read: std::collections::BTreeSet<String> = declarations
                .iter()
                .filter(|(owner, _)| *owner == number)
                .map(|(_, token)| (*token).to_owned())
                .collect();
            if printed.is_empty() && read.is_empty() {
                continue;
            }
            if !printed.is_empty() {
                cards += 1;
            }
            reads += read.len();
            sites.push(format!("{number}: prints {printed:?}, reads {read:?}"));
            for x in printed.difference(&read) {
                offenders.push(format!(
                    "{number}: the face prints 特徴に「{x}」を含む and the card file has no fragment \
                     read for it — an enumeration of whole traits is not that sentence"
                ));
            }
            for x in read.difference(&printed) {
                offenders.push(format!(
                    "{number}: the card file reads the fragment 「{x}」, which its face never prints \
                     as 特徴に「{x}」を含む"
                ));
            }
        }
        assert!(
            cards >= 70 && reads >= 70,
            "the scan found {cards} card(s) printing the sentence and {reads} read(s) — it has \
             stopped matching"
        );
        assert!(
            offenders.is_empty(),
            "{} fragment site(s) out of step with the face: {offenders:#?}",
            offenders.len()
        );
        println!(
            "{cards} card(s) print 特徴に「…」を含む, {reads} fragment read(s), 0 out of step:"
        );
        for site in sites {
            println!("  {site}");
        }
    }

    /// Official sentence grammar is independent of executable query declarations.
    #[test]
    fn trait_fragment_grammar_distinguishes_exact_and_contains() {
        assert_eq!(
            printed_trait_fragments(
                "特徴に「鳥」/「獣」を含むか特徴に「TS」を持つデジモンカード1枚。名称に「レイヴモン」を含むカード。"
            ),
            vec!["鳥".to_string(), "獣".to_string()],
        );
        assert_eq!(
            printed_trait_fragments("≪デコード《特徴「水棲」を含むLv.3》≫"),
            vec!["水棲".to_string()],
        );
        assert_eq!(
            printed_trait_fragments("特徴に「植物型」か「妖精型」を含むDP3000以下のデジモンカード"),
            vec!["植物型".to_string(), "妖精型".to_string()],
        );
        assert!(printed_trait_fragments("特徴に「TS」を持つLv.4").is_empty());
    }

    /// What 「特徴に「竜」を含む」 reaches in the pool, pinned: the distinct printed traits that
    /// contain 竜. 四大竜 is on the list because the rule is a substring (Q3377), and a card whose
    /// only 竜 is that archetype IS a 特徴に「竜」を含む card.
    #[test]
    fn the_dragon_fragment_reads_the_family_the_pool_prints() {
        let mut family: Vec<&str> = super::all_cards()
            .into_iter()
            .flat_map(|def| def.traits.iter().copied().map(crate::TypeTrait::as_str))
            .filter(|t| t.contains('竜'))
            .collect();
        family.sort_unstable();
        family.dedup();
        assert_eq!(
            family,
            [
                "光竜型",
                "古代竜人型",
                "古代竜型",
                "四大竜",
                "地竜型",
                "天竜型",
                "小竜型",
                "岩竜型",
                "幻竜型",
                "幼竜型",
                "恐竜型",
                "機竜型",
                "火炎竜型",
                "獣竜型",
                "竜人型",
                "竜型",
                "竜戦士型",
                "聖竜型",
                "角竜型",
                "邪竜型",
                "鎧竜型",
                "首長竜型",
                "魔竜型",
                "鳥竜型",
            ],
            "the 竜 family the pool prints has changed"
        );
        let dragon = crate::CardDef {
            number: "T-DRAGON",
            name: "T",
            card_type: crate::CardType::Digimon,
            colors: &[crate::Color::Red],
            traits: &[crate::TypeTrait::CERATOPSIAN],
            ..crate::CardDef::EMPTY
        };
        let beast = crate::CardDef {
            traits: &[crate::TypeTrait::BEAST],
            ..crate::CardDef::EMPTY
        };
        assert!(crate::TraitRef::test_contains("竜").matches(&crate::LiveCard::loose(&dragon)));
        assert!(!crate::TraitRef::test_contains("竜").matches(&crate::LiveCard::loose(&beast)));
        assert!(!crate::TraitRef::test_contains("").matches(&crate::LiveCard::loose(&dragon)));
    }

    // ---- A group heading is the player's language, never an engine key. ----

    /// The `play.group.*` keys every one of the four locale files carries — the only keys a
    /// `GroupLabel::Key` may name. Read from the JSON, so the list cannot drift from the screen.
    fn locale_group_keys() -> std::collections::BTreeSet<String> {
        let mut common: Option<std::collections::BTreeSet<String>> = None;
        for lang in ["en", "ja", "zh-Hant", "zh-Hans"] {
            let path = format!(
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/src/locales/{}.json"),
                lang
            );
            let Ok(text) = std::fs::read_to_string(&path) else {
                panic!("{path} is unreadable — refusing to pass a gate whose evidence is missing");
            };
            let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
                panic!("{path} is not JSON");
            };
            let keys: std::collections::BTreeSet<String> = json["play"]["group"]
                .as_object()
                .map(|o| o.keys().cloned().collect())
                .unwrap_or_default();
            common = Some(match common {
                None => keys,
                Some(had) => had.intersection(&keys).cloned().collect(),
            });
        }
        common.unwrap_or_default()
    }

    #[test]
    fn every_group_key_is_a_locale_entry() {
        let declared = crate::GroupKey::ALL
            .into_iter()
            .map(|key| {
                serde_json::to_value(key)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        assert_eq!(locale_group_keys(), declared);
        assert!(serde_json::from_str::<crate::GroupKey>("\"missing\"").is_err());
    }

    /// Card number → its four faces (name + effect + inherited + security), for the own-face gate.
    fn card_faces() -> HashMap<String, [String; 4]> {
        let path = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../storage/cards.jsonl"
        ));
        let mut out = printed_text_at(path);
        for (card, circles) in supplemental_circle_faces() {
            let faces = out
                .get_mut(&card)
                .expect("circle evidence refers to a corpus card");
            for (face, circle) in faces.iter_mut().zip(circles) {
                face.push('\n');
                face.push_str(&circle);
            }
        }
        out
    }

    /// The noun a heading may complete a face fragment with, per language — a CLOSED list, and
    /// the head has to be printed on that same card's face too. A face names the noun once after
    /// a shared list (「青と緑のデジモンカード」, "1 blue and 1 green Digimon card"), so the first
    /// group's verbatim slice would be a bare 「青」; the heading may say 「青のデジモンカード」.
    const HEADING_NOUN_HEADS: [&[&str]; 4] = [
        &["Digimon card", "Tamer card", "Option card", "card"],
        &[
            "デジモンカード",
            "テイマーカード",
            "オプションカード",
            "カード",
        ],
        &["數碼寶貝卡片", "數碼寶貝卡", "馴獸師卡", "行動卡", "卡片"],
        &["数码宝贝卡牌", "驯兽师卡牌", "选项卡牌", "卡牌"],
    ];

    /// What joins the fragment to the noun head, per language: en a space, ja 「の」 or nothing,
    /// zh-Hant 「的」 or nothing, zh-Hans nothing or 「的」.
    const HEADING_CONNECTORS: [&[&str]; 4] = [&[" "], &["の", ""], &["的", ""], &["", "的"]];

    /// The list words a face puts between the things one modifier or one head is shared by
    /// (「緑のデジモンカードとテイマーカード」, "1 Digimon card and 1 Tamer card―both with …",
    /// "1 such Tamer card or Option card"). With the connectors, the heads, digits and spaces,
    /// these are the only things allowed between a fragment and the head it is completed with.
    const HEADING_LIST_GLUE: [&[&str]; 4] = [
        &[" and ", " or ", "/", "―", "both", "such", " "],
        &["と", "か", "/", "・"],
        &["和", "或", "/", "、"],
        &["和", "或", "/", "、"],
    ];

    /// The longest noun head printed at byte `at` of `text`, if any.
    fn longest_head_at(text: &str, at: usize, language: usize) -> Option<&'static str> {
        let rest = text.get(at..)?;
        HEADING_NOUN_HEADS
            .get(language)
            .copied()
            .unwrap_or_default()
            .iter()
            .copied()
            .filter(|head| rest.starts_with(head))
            .max_by_key(|head| head.len())
    }

    /// The first noun head printed after byte `from` — the earliest start, the longest there.
    fn first_head_after(face: &str, from: usize, language: usize) -> Option<&'static str> {
        face.get(from..)?
            .char_indices()
            .find_map(|(i, _)| longest_head_at(face, from + i, language))
    }

    /// Whether `rest` reaches `target` through glue alone: connectors, list words, other noun
    /// heads, digits and spaces — the shape of a shared modifier (「緑のデジモンカードと
    /// テイマーカード」 reaches テイマーカード from 緑) or a shared postmodifier ("Tamer card―both
    /// with [Xros Heart] …" reaches the fragment from "Tamer card"). A second modifier in
    /// between (BT14-088 「Lv.3のデジモンカード1枚と白以外のテイマーカード」 from Lv.3) is not glue,
    /// so the cross-pair 「Lv.3のテイマーカード」 does not get through.
    fn glue_run_reaches(rest: &str, target: &str, language: usize) -> bool {
        let tokens: Vec<&str> = HEADING_CONNECTORS
            .get(language)
            .copied()
            .unwrap_or_default()
            .iter()
            .chain(HEADING_LIST_GLUE.get(language).copied().unwrap_or_default())
            .chain(
                HEADING_NOUN_HEADS
                    .get(language)
                    .copied()
                    .unwrap_or_default(),
            )
            .copied()
            .filter(|token| !token.is_empty())
            .collect();
        let mut at = 0usize;
        loop {
            let Some(tail) = rest.get(at..) else {
                return false;
            };
            if tail.starts_with(target) {
                return true;
            }
            let step = tokens
                .iter()
                .filter(|token| tail.starts_with(*token))
                .map(|token| token.len())
                .max()
                .or_else(|| {
                    tail.chars()
                        .next()
                        .filter(char::is_ascii_digit)
                        .map(char::len_utf8)
                });
            match step {
                Some(n) => at += n,
                None => return false,
            }
        }
    }

    /// Whether the face pairs `fragment` with `head`: at some printing of the fragment, `head`
    /// is the first noun head after it (「青と緑のデジモンカード」 for 青), or is reached from it
    /// through glue alone (「緑のデジモンカードとテイマーカード」 for テイマーカード).
    fn fragment_reaches_head(face: &str, fragment: &str, head: &str, language: usize) -> bool {
        face.match_indices(fragment).any(|(at, _)| {
            let end = at + fragment.len();
            first_head_after(face, end, language).is_some_and(|first| first == head)
                || face
                    .get(end..)
                    .is_some_and(|rest| glue_run_reaches(rest, head, language))
        })
    }

    /// Whether `run` is nothing but noun heads and English list glue, with at least one head
    /// ("Tamer card", "Tamer card or Option card").
    fn is_en_head_run(run: &str) -> bool {
        let heads = HEADING_NOUN_HEADS[0];
        let mut at = 0usize;
        let mut seen_head = false;
        while let Some(tail) = run.get(at..) {
            if tail.is_empty() {
                return seen_head;
            }
            let head = heads
                .iter()
                .filter(|head| tail.starts_with(*head))
                .map(|head| head.len())
                .max();
            let glue = HEADING_LIST_GLUE[0]
                .iter()
                .filter(|glue| tail.starts_with(*glue))
                .map(|glue| glue.len())
                .max();
            match (head, glue) {
                (Some(n), g) if g.is_none_or(|g| n >= g) => {
                    seen_head = true;
                    at += n;
                }
                (_, Some(n)) => at += n,
                (_, None) => return false,
            }
        }
        false
    }

    /// The English head-first completion, `<head run> <fragment>`: the face prints the fragment
    /// and either "such <head run>" (BT15-011 "Digimon card with the [SoC] trait and 1 such Tamer
    /// card": the anaphora carries the modifier onto that head) or the head run reaching the
    /// fragment through glue alone (BT10-008 "1 Digimon card and 1 Tamer card―both with
    /// [Xros Heart] in their traits").
    fn en_head_run_then_fragment(cell: &str, face: &str) -> bool {
        cell.match_indices(' ').any(|(i, _)| {
            let (run, fragment) = (&cell[..i], &cell[i + 1..]);
            !run.is_empty()
                && !fragment.is_empty()
                && is_en_head_run(run)
                && face.contains(fragment)
                && (face.contains(&format!("such {run}"))
                    || face.match_indices(run).any(|(at, _)| {
                        face.get(at + run.len()..)
                            .is_some_and(|rest| glue_run_reaches(rest, fragment, 0))
                    }))
        })
    }

    /// Whether `cell` is quoted from `face`: verbatim, or a face fragment completed with a noun
    /// head the same face pairs it with (`<fragment><connector><head>`, [`fragment_reaches_head`]);
    /// English may also lead with the head ([`en_head_run_then_fragment`]). A head printed
    /// elsewhere on the face, next to some other fragment, is not a completion: BT14-088 prints
    /// 「Lv.3のデジモンカード1枚と白以外のテイマーカード1枚」 and 「白以外のデジモンカード」 is a
    /// heading for a group the card does not have.
    fn heading_cell_on_face(cell: &str, face: &str, language: usize) -> bool {
        if cell.is_empty() {
            return false;
        }
        if face.contains(cell) {
            return true;
        }
        let heads = HEADING_NOUN_HEADS
            .get(language)
            .copied()
            .unwrap_or_default();
        let connectors = HEADING_CONNECTORS
            .get(language)
            .copied()
            .unwrap_or_default();
        let trailing = heads
            .iter()
            .filter(|head| face.contains(*head))
            .any(|head| {
                connectors.iter().any(|connector| {
                    cell.strip_suffix(format!("{connector}{head}").as_str())
                        .is_some_and(|fragment| {
                            !fragment.is_empty()
                                && fragment_reaches_head(face, fragment, head, language)
                        })
                })
            });
        trailing || (language == 0 && en_head_run_then_fragment(cell, face))
    }

    /// The cells of `headings` that language's face does not print — verbatim or noun-completed.
    fn heading_cells_off_face(
        headings: &[(String, [String; 4])],
        faces: &[String; 4],
    ) -> Vec<String> {
        let mut out = Vec::new();
        for (name, cells) in headings {
            for (language, ((cell, face), lang)) in
                cells.iter().zip(faces).zip(PROMPT_LANGS).enumerate()
            {
                if !heading_cell_on_face(cell, face, language) {
                    out.push(format!("{name} [{lang}] «{cell}» is not on the face"));
                }
            }
        }
        out
    }

    /// GUARD. A card-authored group heading is quoted from the card's OWN four faces — the
    /// printed condition the group selects, in that language's official wording, at most
    /// completed with a noun head the same face prints — never translated by hand. A shared
    /// helper's heading is held to the whole pool's faces, since every caller prints the clause.
    #[test]
    fn every_group_heading_is_quoted_from_the_cards_own_face() {
        let faces = card_faces();
        let pool = printed_faces();
        let declarations: Vec<_> = crate::prompt_declarations()
            .iter()
            .filter(|d| d.kind == crate::PromptKind::Heading)
            .collect();
        assert!(!declarations.is_empty());
        let mut offenders = Vec::new();
        for declaration in declarations {
            let own = if declaration.owner == "shared" {
                Some(&pool)
            } else {
                faces.get(declaration.owner)
            };
            let Some(own) = own else {
                offenders.push(format!(
                    "{}: no official face for heading {}",
                    declaration.owner, declaration.key
                ));
                continue;
            };
            let heading = [(
                declaration.key.to_owned(),
                prompt_cells(declaration.prompt.text()),
            )];
            offenders.extend(
                heading_cells_off_face(&heading, own)
                    .into_iter()
                    .map(|finding| format!("{}: {finding}", declaration.owner)),
            );
        }
        assert!(
            offenders.is_empty(),
            "group heading(s) not quoted from their official face: {offenders:#?}"
        );
    }

    /// The control pair for the heading gate: a translated cell reds, a quoted one is silent.
    #[test]
    fn the_group_heading_gate_catches_a_translation_and_spares_a_quotation() {
        let faces = card_faces();
        let Some(bt14_088) = faces.get("BT14-088") else {
            panic!("BT14-088 has no corpus row");
        };
        let quoted = [(
            "GROUP_LEVEL_3_DIGIMON".to_string(),
            [
                "level 3 Digimon card".to_string(),
                "Lv.3のデジモンカード".to_string(),
                "Lv.3的數碼寶貝卡".to_string(),
                "Lv.3的数码宝贝卡牌".to_string(),
            ],
        )];
        assert!(heading_cells_off_face(&quoted, bt14_088).is_empty());
        let translated = [(
            "GROUP_LEVEL_3_DIGIMON".to_string(),
            [
                "Level 3 Digimon".to_string(),
                "レベル3のデジモン".to_string(),
                "Lv.3的數碼寶貝卡".to_string(),
                "Lv.3的数码宝贝卡牌".to_string(),
            ],
        )];
        assert_eq!(heading_cells_off_face(&translated, bt14_088).len(), 2);
        // A face fragment completed with the noun head the face pairs it with is a quotation:
        // BT14-088 writes 「Lv.3のデジモンカード1枚と白以外のテイマーカード1枚」, so a heading may
        // complete 「白以外」 with the 「テイマーカード」 that follows it. A head the face does NOT
        // print (オプションカード), or a fragment it does not (Lv.4), is a translation — and so
        // is a head the face prints next to the OTHER group's fragment (「白以外のデジモンカード」,
        // 「Lv.3のテイマーカード」): the card has no such group.
        let cross_paired = [(
            "GROUP_CROSS".to_string(),
            [
                "non-white Digimon card".to_string(),
                "白以外のデジモンカード".to_string(),
                "白色以外的數碼寶貝卡".to_string(),
                "白色以外的数码宝贝卡牌".to_string(),
            ],
        )];
        assert_eq!(
            heading_cells_off_face(&cross_paired, bt14_088).len(),
            4,
            "a head the face pairs with the other group's fragment reds in every language"
        );
        assert!(!heading_cell_on_face(
            "Lv.3のテイマーカード",
            &bt14_088[1],
            1
        ));
        // A modifier the face shares over a list of heads completes with any of them: ST17-11
        // 「緑のデジモンカードとテイマーカード1枚ずつ」 pairs 緑 with both.
        let Some(st17_11) = faces.get("ST17-11") else {
            panic!("ST17-11 has no corpus row");
        };
        assert!(heading_cell_on_face("緑のテイマーカード", &st17_11[1], 1));
        assert!(heading_cell_on_face("green Tamer card", &st17_11[0], 0));
        // The face names a Tamer, not a Tamer card: BT10-032 「黄のテイマー1枚」 does not print
        // 「黄のテイマーカード」, and 「カード」 elsewhere on the card does not lend it one.
        let Some(bt10_032) = faces.get("BT10-032") else {
            panic!("BT10-032 has no corpus row");
        };
        assert!(!heading_cell_on_face("黄のテイマーカード", &bt10_032[1], 1));
        assert!(heading_cell_on_face("黄のテイマー", &bt10_032[1], 1));
        let completed = [(
            "GROUP_NON_WHITE_TAMER".to_string(),
            [
                "non-white Tamer card".to_string(),
                "白以外のテイマーカード".to_string(),
                "白色以外的馴獸師卡".to_string(),
                "白色以外的驯兽师卡牌".to_string(),
            ],
        )];
        assert!(heading_cells_off_face(&completed, bt14_088).is_empty());
        let foreign_head = [(
            "GROUP_LEVEL_3_OPTION".to_string(),
            [
                "level 3 Option card".to_string(),
                "Lv.3のオプションカード".to_string(),
                "Lv.3的行動卡".to_string(),
                "Lv.3的选项卡牌".to_string(),
            ],
        )];
        assert_eq!(
            heading_cells_off_face(&foreign_head, bt14_088).len(),
            4,
            "a noun head the card's own face does not print reds in every language"
        );
        let foreign_fragment = [(
            "GROUP_LEVEL_4_DIGIMON".to_string(),
            [
                "level 4 Digimon card".to_string(),
                "Lv.4のデジモンカード".to_string(),
                "Lv.4的數碼寶貝卡".to_string(),
                "Lv.4的数码宝贝卡牌".to_string(),
            ],
        )];
        assert_eq!(heading_cells_off_face(&foreign_fragment, bt14_088).len(), 4);
        // English may lead with the head: BT15-011 prints "Digimon card with the [SoC] trait and
        // 1 such Tamer card", so "Tamer card with the [SoC] trait" is head + face postmodifier,
        // the "such" carrying the modifier onto that head; ST20-02 "1 such Tamer card or Option
        // card" carries it onto a head run. Without "such", the head has to reach the
        // postmodifier through glue (BT10-008 "1 Tamer card―both with [Xros Heart] …").
        let Some(bt15_011) = faces.get("BT15-011") else {
            panic!("BT15-011 has no corpus row");
        };
        assert!(heading_cell_on_face(
            "Tamer card with the [SoC] trait",
            &bt15_011[0],
            0
        ));
        let Some(st20_02) = faces.get("ST20-02") else {
            panic!("ST20-02 has no corpus row");
        };
        assert!(heading_cell_on_face(
            "Tamer card or Option card with the [ADVENTURE] trait",
            &st20_02[0],
            0
        ));
        assert!(!heading_cell_on_face(
            "Digi-Egg card with the [ADVENTURE] trait",
            &st20_02[0],
            0
        ));
        let Some(bt10_008) = faces.get("BT10-008") else {
            panic!("BT10-008 has no corpus row");
        };
        assert!(heading_cell_on_face(
            "Tamer card with [Xros Heart] in their traits",
            &bt10_008[0],
            0
        ));
        assert!(!heading_cell_on_face(
            "Tamer card with the [SoC] trait",
            &bt15_011[1],
            1
        ));
        // A bare head alone is verbatim when printed, and an empty cell is never quoted.
        assert!(heading_cell_on_face("Tamer card", &bt15_011[0], 0));
        assert!(!heading_cell_on_face("", &bt15_011[0], 0));
    }
}

#[cfg(test)]
mod box_universe {
    //! The per-box census POPULATION, dumped from the registry — not a source-text
    //! scan (pool-wide claims resolve through the registry; a regex re-derivation of
    //! `effects[]` indices would have to reproduce declaration-order and `dual` block edge
    //! cases the compiler already resolved). One `UNIV` record per printed box, written into
    //! the same trace the coverage records land in, so `scripts/engine-coverage.py` reads the
    //! population and the evidence out of one run — they cannot come from different commits.
    //!
    //! `UNIV` alone is blind to a box-less card (a Token with no `effects` entry at
    //! all) — it never appears in that population, so a stray record naming one matches neither
    //! "a real box" nor "a card with boxes" and disappears instead of failing. `REG` is the wider
    //! dump this needs: one line per printed card, box count irrelevant, so the stray check has
    //! somewhere to look up every real card number against.

    #[test]
    fn dump_box_universe() {
        for def in super::all_cards() {
            // Every new field must be classified before coverage can compile.
            let crate::CardDef {
                number,
                effects,
                dual,
                persistent,
                digivolve_onto_tamer,
                conditional_digivolve_from,
                play_cost_mods,
                digivolve_cost_mods,
                digivolve_grants,
                opponent_digivolve_surcharge,
                rules,
                // These fields do not contribute to the traced capability dimensions.
                name: _,
                card_type: _,
                colors: _,
                attribute: _,
                form: _,
                level: _,
                dp: _,
                play_cost: _,
                digivolve: _,
                digivolve_labels: _,
                traits: _,
                rule_traits: _,
                also_named: _,
                also_having: _,
                revealed_also_level: _,
                revealed_also_named: _,
                xros_also_named: _,
                token: _,
                prints_save: _,
                digixros: _,
                xros_trash_condition: _,
                assembly: _,
                assembly_treat_as: _,
                dna: _,
                blast_dna: _,
                dna_treat_as: _,
                dna_card_reqs: _,
                burst: _,
                app_fusion: _,
                link: _,
                link_dp: _,
                properties: _,
                effect_texts: _,
                blitz_effects: _,
                battle_mods: _,
                security_mods: _,
                security_effects_on_effect_trash: _,
                color_waiver: _,
                use_requirement: _,
                dynamic_digivolve_cost: _,
                option_cost: _,
                option_payment_cost: _,
                dynamic_line_cost: _,
                digivolve_into: _,
                cant_be_attacked_by_security_attacker: _,
                effect_acquisitions: _,
                granted_board_effects: _,
                gains_low_level_stack_names: _,
                inherited_decode: _,
                main_in_breeding: _,
                deck_copy_limit: _,
                also_card_numbers: _,
            } = def;
            let capabilities: Vec<&str> = [
                (
                    "handler",
                    !effects.is_empty()
                        || dual
                            .as_ref()
                            .is_some_and(|side| !side.option_effect.is_empty()),
                ),
                ("digivolve_onto_tamer", !digivolve_onto_tamer.is_empty()),
                (
                    "conditional_digivolve_from",
                    !conditional_digivolve_from.is_empty(),
                ),
                ("play_cost_mods", !play_cost_mods.is_empty()),
                ("digivolve_cost_mods", !digivolve_cost_mods.is_empty()),
                ("digivolve_grants", !digivolve_grants.is_empty()),
                (
                    "opponent_digivolve_surcharge",
                    *opponent_digivolve_surcharge != 0,
                ),
                ("rules", !rules.is_empty()),
            ]
            .into_iter()
            .filter_map(|(name, present)| present.then_some(name))
            .collect();
            crate::trace::record("REG", Some(number), &capabilities);
            for (i, eff) in effects.iter().enumerate() {
                crate::trace::record("UNIV", Some(&format!("{number}#{i}")), &eff.when);
            }
            for (i, per) in persistent.iter().enumerate() {
                crate::trace::record(
                    "UNIV",
                    Some(&format!("{number}#p{i}")),
                    &(per.active_at, per.turn, per.scope),
                );
            }
            if let Some(dual) = dual {
                for (i, eff) in dual.option_effect.iter().enumerate() {
                    crate::trace::record("UNIV", Some(&format!("{number}#d{i}")), &eff.when);
                }
            }
        }
    }
}
