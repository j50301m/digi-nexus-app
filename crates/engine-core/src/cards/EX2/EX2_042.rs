//! EX2-042 Mephistomon（メフィスモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Fallen Angel].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   [On Play] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 2 cards in your hand.
//! [Inherited]
//!   [When Attacking][Once Per Turn] You may trash 1 card in your hand to gain 1 memory.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - box0 `[On Play]`: ＜Draw 2＞ is step 1; the trash then picks out of the hand that draw produced
//!   (§3-1-2-2-1: the deck is private, so its top cards are not candidates before they are drawn).
//!   Trash `min(2, hand)` (do-what-you-can when the hand is small).
//! - inherited `[When Attacking][Once Per Turn]`: labeled "you may [pay] to [gain]" gate → trash 1
//!   hand card (`Op::TrashFromHand`) + `Op::GainMemory { 1 }`. Empty hand → no prompt.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_042::INHERITED_GATE;
use crate::decision::prompt::catalog::ex2_042::INHERITED_PICK;
use crate::decision::prompt::catalog::ex2_042::TRASH_TWO_PROMPT;

/// `[On Play]`: ＜Draw 2＞, then trash 2 cards in the hand that draw produced.
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            let trash_n = 2.min(hand.len());
            if trash_n == 0 {
                return Ok(Outcome::Nothing);
            }
            let picks =
                ctx.pick_from_cards_prompt(hand, trash_n as u8, trash_n as u8, &TRASH_TWO_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: picks,
            }]))
        },
    ))
}

/// Inherited `[When Attacking][Once Per Turn]`: trash 1 hand card to gain 1 memory.
const INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand = ctx.game.own_hand().len();
        if hand == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&INHERITED_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &INHERITED_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-042",
    name: "メフィスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[
        EffectText {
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
                "[On Play] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 2 cards in your hand.",
                "【登場時】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、自分の手札を2枚破棄する。",
                "【登場時】《2抽》（從我方的卡組中抽取2張卡片）。之後，廢除我方手牌2張。",
                "【登场时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，丢弃我方的2张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] You may trash 1 card in your hand to gain 1 memory.",
                "【アタック時】［ターンに1回］自分の手札を1枚破棄することで、メモリー+1。",
                "【攻擊時】［每回合1次］廢除我方手牌1張，記憶體+1。",
                "【攻击时】[每回合1次]可丢弃我方的1张手牌，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST6: CardDef = CardDef {
        number: "T-HOST6",
        name: "Host6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: draw 2 then trash 2 (net hand size unchanged; deck down 2).
    #[test]
    fn on_play_draws_two_trashes_two() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-042".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Post-play hand: [T-FILL(0), draw1(1), draw2(2)] → trash the two drawn (indices 1,2).
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "drew 2 off the deck");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "hand: 1 remaining after -1 played +2 drawn -2 trashed"
        );
        assert_eq!(c.players[0].trash.len(), 2, "2 cards trashed");
    }

    // Inherited [When Attacking][OPT]: trash 1 hand card, gain 1 memory.
    #[test]
    fn inherited_trashes_hand_for_memory() {
        let reg = Registry::new(vec![&CARD, &FILL, &HOST6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-042", "T-HOST6"])); // Mephistomon buried, box live
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].security = vec!["S0".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // gate yes
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // trash the card
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory");
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "hand card trashed"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand ＜Draw 2＞ produced. An empty hand over
    // a stocked deck has nothing to trash — the cards about to be drawn are not candidates.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX2-042".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = on_play(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }
}
