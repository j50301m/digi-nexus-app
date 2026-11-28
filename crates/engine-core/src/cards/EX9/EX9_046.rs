//! EX9-046 Soundbirdmon（サウンドバードモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, Avian, Virus.
//! Digivolve: Black cost 0 from Lv.2.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Negamon] in its text and 1
//!         Digimon card with [Abbadomon] in its name among them to the hand. Return the rest to the
//!         bottom of the deck.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q4801, Q1798.

use crate::card_query::catalog::ex9_046 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex9_046::GROUP_ADD_NEGAMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex9_046::GROUP_ADD_ABBADOMON;

use crate::decision::prompt::catalog::ex9_046::ADD_TO_HAND;

/// "[Abbadomon] in its name" Digimon card.
fn abbadomon_named_digimon(def: &impl CardFacts) -> bool {
    def.is_digimon_card() && def.matches_name(&query::NAME_CONTAINS_ABBADOMON)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last Vec element; `o < look <= len` keeps the index in range.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Group B: [Abbadomon]-name Digimon.
            let abbadomon: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, abbadomon_named_digimon);
            // Group A: [Negamon]-text cards — Abbadomon-name cards included (they satisfy both slots;
            // the validator's per-card assignment keeps one card from filling both).
            let negamon: Vec<DeckOffset> = revealed_offsets_where(&reveal, |candidate| {
                crate::card_query::catalog::ex9_046::TEXT_NEGAMON.matches(candidate)
            });
            let neg_n = negamon.len().min(1) as u8;
            let abb_n = abbadomon.len().min(1) as u8;
            let to_hand = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![
                    RevealGroup {
                        label: GroupLabel::Text(GROUP_ADD_NEGAMON.clone()),
                        eligible: negamon,
                        min: neg_n,
                        max: neg_n,
                    },
                    RevealGroup {
                        label: GroupLabel::Text(GROUP_ADD_ABBADOMON.clone()),
                        eligible: abbadomon,
                        min: abb_n,
                        max: abb_n,
                    },
                ],
                &ADD_TO_HAND,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-046",
    name: "サウンドバードモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Negamon] in its text and 1 Digimon card with [Abbadomon] in its name among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の「ネガーモン」の記述があるカード1枚と名称に「アバドモン」を含むデジモンカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「負面獸」的卡片和1張名稱包含「亞巴頓獸」的數碼寶貝卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“负面兽”的卡牌和1张名称中包含“亚巴顿兽”的数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Negamon]-text card (uses EX9-054's number so `has_negamon_in_text` matches it).
    static NEGA: CardDef = CardDef {
        number: "EX9-054",
        name: "レアレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    // An [Abbadomon]-name Digimon.
    static ABBA: CardDef = CardDef {
        number: "T-ABBA",
        name: "アバドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: add the [Negamon]-text card AND the [Abbadomon]-name Digimon to hand; the vanilla
    // returns to the deck bottom.
    #[test]
    fn on_play_adds_negamon_and_abbadomon() {
        let reg = Registry::new(vec![&CARD, &NEGA, &ABBA, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX9-046".into()];
        // Deck top→down: NEGA (offset 0), ABBA (offset 1), vanilla (offset 2 = deck front).
        g.players[0].deck = vec!["T-VAN".into(), "T-ABBA".into(), "EX9-054".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let picks: Vec<usize> =
                        groups.iter().flat_map(|g| g.eligible.clone()).collect();
                    e.answer_choice(Answer::Indices(picks))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX9-054"),
            "[Negamon]-text card added to hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ABBA"),
            "[Abbadomon]-name Digimon added to hand"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-VAN"),
            "the rest returned to the deck"
        );
    }

    // Inherited [All Turns] +1000 DP on the carrier.
    #[test]
    fn inherited_all_turns_dp_1000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-046", "T-HOST"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 1000);
        g.turn = 1; // [All Turns] → still applies on the opponent's turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 1000);
    }

    // Two copies of a real Abbadomon (EX9-055: [Abbadomon] name AND [Negamon] in text — it
    // satisfies BOTH slots) on top of the deck: "add as many as possible" (the Q1798-family
    // read) is a max matching of 2, one copy per slot. The one-card answer is an under-add
    // the engine must re-ask; the two-card answer must land both copies in hand.
    #[test]
    fn two_abbadomon_copies_force_both_adds() {
        static ABBA_REAL: CardDef = CardDef {
            number: "EX9-055",
            name: "アバドモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::UNIDENTIFIED],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ABBA_REAL, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX9-046".into()];
        // Deck top→down: ABBA_REAL (offset 0), ABBA_REAL (offset 1), vanilla (offset 2).
        g.players[0].deck = vec!["T-VAN".into(), "EX9-055".into(), "EX9-055".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // One copy alone: both groups "look" satisfied, but two adds are
                        // possible — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-copy under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "EX9-055").count(),
            2,
            "both Abbadomon copies were added (one per slot)"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-VAN"),
            "the vanilla returned to the deck"
        );
    }
}
