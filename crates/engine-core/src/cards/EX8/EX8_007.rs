//! EX8-007 Agumon（アグモン） — Red·Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, Vaccine, [Reptile][LIBERATOR].
//! Digivolve: Red/Green Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] [Koromon]: Cost 0 (bare-bracket exact name).
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Tyrannomon] in its name or the
//!     [Reptile] or [Dinosaur] trait and 1 [Ryutaro Williams] among them to the hand. Return the rest
//!     to the bottom of the deck.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex8_007 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_007::GROUP_TYRANNO_OR_REPTILE_DINO;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_007::GROUP_RYUTARO_WILLIAMS;

use crate::decision::prompt::catalog::ex8_007::REVEAL_ADD;

/// A card with [Tyrannomon] in its name OR the [Reptile] / [Dinosaur] trait.
fn tyranno_or_reptile_dino(d: &impl CardTraits) -> bool {
    d.matches_name(&query::NAME_CONTAINS_TYRANNOMON)
        || d.matches_trait(&query::TRAIT_EXACT_REPTILE)
        || d.matches_trait(&query::TRAIT_EXACT_DINOSAUR)
}

/// The Tamer named [Ryutaro Williams].
fn ryutaro_williams(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_4)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group = |accept: fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                let n = eligible.len().min(1) as u8; // "add as many as possible" → forced ≤1 each
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // The two criteria are disjoint by card design; still, drop any shared index from group A so the
            // pick machinery (which assumes DISJOINT groups) prefers the stricter Ryutaro group (EX7-008 idiom).
            let mut a = group(tyranno_or_reptile_dino, &GROUP_TYRANNO_OR_REPTILE_DINO);
            let b = group(ryutaro_williams, &GROUP_RYUTARO_WILLIAMS);
            a.eligible.retain(|i| !b.eligible.contains(i));
            a.min = a.eligible.len().min(1) as u8;
            a.max = a.min;
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, vec![a, b], &REVEAL_ADD)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Koromon]: Cost 0 (bare-bracket exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait and 1 [Ryutaro Williams] among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つカード1枚と「リュウタロー・ウィリアムズ」1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的卡片和1張「龍太郎・威廉士」加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的卡牌和1张“龙太郎·威廉姆斯”加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KOROMON: CardDef = CardDef {
        number: "T-KORO",
        name: "コロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Tyrannomon]-name card (group A via name).
    static TYRANNO: CardDef = CardDef {
        number: "T-TYR",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // The Tamer [Ryutaro Williams] (group B).
    static RYUTARO: CardDef = CardDef {
        number: "EX8-065",
        name: "リュウタロー・ウィリアムズ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // §A7 (Rule) Trait: a card whose [Dinosaur] comes from `rule_traits`, printed NOWHERE in its
    // trait list. EX7-033 Monochromon is the real one; this mirrors it. Reading `printed_traits`
    // would reject it, which is the bug the assertion below pins.
    static RULE_TRAIT_DINO: CardDef = CardDef {
        number: "T-RTDINO",
        name: "モノクロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSP],
        rule_traits: &["恐竜型"],
        ..CardDef::EMPTY
    };

    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // The [Special Digivolution Condition] bare-name [Koromon] line: a Koromon source ALSO matches
    // the printed Red Lv.2 cost-1 line, so the two DISTINCT costs [0, 1] raise a ChooseMode — index 0
    // is the cheaper. Drives a real Digivolve to prove the cost-0 line actually resolves.
    #[test]
    fn special_koromon_line_is_cost_zero() {
        let reg = Registry::new(vec![&CARD, &KOROMON]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-KORO"]));
        g.players[0].hand = vec!["EX8-007".into()];
        g.players[0].deck = vec!["T-KORO".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 5, "the special [Koromon] line paid cost 0");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("EX8-007")
        );
    }

    // [On Play] via a real PlayFromHand: reveals a [Tyrannomon]-name card + [Ryutaro Williams] + a
    // vanilla card → force-adds the two matching groups, returns the vanilla to the deck bottom.
    // REVERT-PROOF via the committed board.
    #[test]
    fn on_play_adds_group_a_and_ryutaro() {
        let reg = Registry::new(vec![&CARD, &TYRANNO, &RYUTARO, &VANILLA]);
        let mut g = base_game();
        g.memory = 10; // above the play cost of 3
        g.players[0].hand = vec!["EX8-007".into()];
        // Deck top→down: vanilla (offset2), Ryutaro (offset1), Tyrannomon (offset0, very top).
        g.players[0].deck = vec!["T-VAN".into(), "EX8-065".into(), "T-TYR".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])], // Tyrannomon (group A) + Ryutaro Williams (group B)
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TYR"),
            "the [Tyrannomon]-name card was added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX8-065"),
            "[Ryutaro Williams] was added"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-VAN"),
            "the vanilla card was NOT added"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string()],
            "the vanilla card returned to the deck bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-007")),
            "Agumon entered the field"
        );
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-007", "T-HOST"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
    }
    /// "the [Reptile] or [Dinosaur] trait" is the §A7 EFFECTIVE read, not the printed list. A
    /// (Rule) Trait card prints the trait nowhere — EX7-033 Monochromon carries [Dinosaur] only as
    /// a rule-trait — so a `printed_traits` read silently refuses a card the text plainly allows.
    #[test]
    fn a_rule_trait_dinosaur_is_a_valid_add_target() {
        assert!(
            tyranno_or_reptile_dino(&crate::LiveCard::loose(&RULE_TRAIT_DINO)),
            "[Dinosaur] granted by §A7 rule_traits still satisfies \"the [Dinosaur] trait\""
        );
        assert!(
            !RULE_TRAIT_DINO
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"恐竜型"),
            "and it is genuinely absent from the printed list — otherwise this proves nothing"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
