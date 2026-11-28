//! P-245 カッキンモン — digi-egg; black; play None; Lv 2; DP None.
//! Form: In-Training; Attribute: None; Traits: 防具型.
//! Digivolve: [].
//! inherited_effect: 【お互いのターン終了時】[ターン1回]≪ブロッカー≫を持つ黒の自分のデジモン1体をレストさせることで、自分の手札が7枚以下なら、≪1ドロー≫。
//! Q&A: Q7479.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_245::*;

fn candidates(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon()
            .color(Color::Black)
            .has_keyword(Property::Blocker),
    )
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates,
        prompt: &HOST,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(if ctx.game.hand_len(ctx.controller) <= 7 {
            Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }])
        } else {
            Outcome::Nothing
        })
    }),
});

static INHERITED: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Inherited,
    uses_per_turn: 1,
    condition: None,
    stages: &PAY,
};
pub static CARD: CardDef = CardDef {
    number: "P-245",
    name: "カッキンモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::ARMOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0, 1],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of All Turns] [Once Per Turn]",
            "【お互いのターン終了時】[ターン1回]",
            "【雙方回合結束時】［每回合1次］",
            "【双方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of All Turns] [Once Per Turn] By suspending 1 of your black Digimon with ＜Blocker＞, if your hand has 7 or fewer cards, ＜Draw 1＞.",
            "【お互いのターン終了時】[ターン1回]≪ブロッカー≫を持つ黒の自分のデジモン1体をレストさせることで、自分の手札が7枚以下なら、≪1ドロー≫。",
            "【雙方回合結束時】［每回合1次］使我方1隻持有《格擋》黑色的數碼寶貝休息，若我方手牌在7張卡片以下，《1抽》。",
            "【双方的回合结束时】[每回合1次]可将我方1只拥有《阻挡者》效果的黑色数码宝贝转换为休息状态，且若我方持有的手牌不多于7张，则《抽1张卡》。",
        ),
    }],
    effects: &[
        INHERITED.at(When::EndOfTurn),
        INHERITED.at(When::EndOfOpponentTurn),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static BLOCKER: CardDef = CardDef {
        number: "T537-L-BLOCK",
        name: "BlackBlocker",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    #[test]
    fn both_turn_end_pays_black_blocker_fee_and_checks_hand_after_cost() {
        for turn in [0, 1] {
            for hand_len in [7, 8] {
                let r = Registry::new(vec![&CARD, &FILL, &BLOCKER]);
                let mut g = setup();
                g.turn = turn;
                g.memory = if turn == 0 { 9 } else { -9 };
                g.players[0].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), BLOCKER.number.into()],
                )];
                g.players[0].hand = vec![FILL.number.into(); hand_len];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::Pass));
                assert_eq!(step, StepResult::AwaitDecision);
                finish(&mut e, &r, step, true);
                assert!(e.committed().players[0].battle[0].suspended || e.committed().turn == 0);
                assert_eq!(
                    e.committed().players[0].hand.len(),
                    hand_len + usize::from(hand_len <= 7) + usize::from(turn == 1)
                );
            }
        }
    }
    #[test]
    fn resting_black_blocker_cannot_pay_the_fee() {
        let r = Registry::new(vec![&CARD, &FILL, &BLOCKER]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), BLOCKER.number.into()]).with_suspended(true),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        finish(&mut e, &r, step, true);
        assert!(e.committed().players[0].hand.is_empty());
    }
}
