//! BT14-046 Togemon（トゲモン） — Digimon / Green / Lv.4 / DP 3000 / play 4 / digivolve Green 2 from Lv.3
//!   / Champion / Data
//! Traits: Vegetation
//! [Effect]
//!   [Your Turn][Once Per Turn] When you would play a green Tamer card from your hand, by suspending
//!     1 of your green Digimon, reduce the play cost by 3.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green Tamer, reduce
//!     the digivolution cost by 1.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_046::DISCOUNT_GATE;
use crate::decision::prompt::catalog::bt14_046::INHERITED_GATE;
use crate::decision::prompt::catalog::bt14_046::SUSPEND_PICK;

static WOULD_PLAY_GREEN_TAMER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller
            || !own_play_matches(ctx, Some(PlayedFrom::Hand), |d| {
                d.printed_card_type() == CardType::Tamer
                    && d.printed_colors().contains(&Color::Green)
            })
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DISCOUNT_GATE),
        payment: CostPlan::One(CostPart::SuspendField {
            may_decline: false,
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Green)),
            prompt: &SUSPEND_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(3)),
    }),
};

fn inherited_would_digivolve_discount(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    if !controls_green_tamer(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&INHERITED_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-046",
    name: "トゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you would play a green Tamer card from your hand, by suspending 1 of your green Digimon, reduce the play cost by 3.",
                "【自分のターン】［ターンに1回］自分の手札から、緑のテイマーカードが登場するとき、緑の自分のデジモン1体をレストさせることで、支払う登場コスト-3。",
                "【我方回合】［每回合1次］從我方手牌中，綠色馴獸師卡登場時，使我方1隻綠色數碼寶貝休息，耗費登場消耗值-3。",
                "【我方的回合】[每回合1次]当将要从我方的手牌中登场绿色驯兽师卡牌时，可将我方的1只绿色数码宝贝转换为休息状态，并使需支付的登场费用-3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】［ターンに1回］このデジモンが進化するとき、緑の自分のテイマーがいるなら、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化時，若場上存在我方綠色馴獸師，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化时，若我方的场上存在绿色驯兽师，则需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_PLAY_GREEN_TAMER_STAGES,
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_digivolve_discount(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn]: playing a green Tamer for 4, suspend Togemon to reduce its cost by 3 → pay 1.
    #[test]
    fn would_play_green_tamer_reduces_cost_by_3() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-046"], false)); // a green Digimon to suspend
        g.players[0].hand = vec!["T-GTMR".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Togemon suspended (cost)"
        );
        // play cost 4 − 3 = 1 paid (memory 5 → 4).
        assert_eq!(
            crate::memory_from(c, 0),
            before - 1,
            "the green Tamer cost only 1 (4 − 3)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GTMR")),
            "the green Tamer was played"
        );
    }

    static TOP3_46: CardDef = CardDef {
        number: "T-TOP346",
        name: "Top346",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NEXT4_46: CardDef = CardDef {
        number: "T-NEXT446",
        name: "Next446",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // inherited [Your Turn][OPT] `When::WouldDigivolve`: Togemon must be BURIED. With a green Tamer
    // in play, digivolving the carrier further gets -1 cost.
    #[test]
    fn inherited_would_digivolve_discounts_with_green_tamer() {
        let reg = Registry::new(vec![&CARD, &TOP3_46, &NEXT4_46, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT14-046", "T-TOP346"], false));
        g.players[0].battle.push(inst(2, &["T-GTMR"], false));
        g.players[0].hand = vec!["T-NEXT446".into()];
        g.players[0].deck = vec!["T-TOP346".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 1,
            "printed line cost 2, minus the green-Tamer discount 1 = 1 paid"
        );
    }
}
