//! EX13-006 Dorimon / ドリモン — Digi-Egg; black; Lv.2; no DP or play cost.
//! Form: In-Training; traits: レッサー型, X抗体, クロニクル.
//! Inherited (en): [End of Your Turn] [Once Per Turn] By paying 1 cost, 1 of your Digimon with the [X Antibody] or [Chronicle] trait may unsuspend.
//! Inherited (ja): 【自分のターン終了時】[ターン1回]1コスト支払うことで、特徴「X抗体」/「クロニクル」を持つ自分のデジモン1体をアクティブにできる。
//! Inherited (zh-Hant): 【我方回合結束時】［每回合1次］耗費消耗值1，我方1隻擁有「X抗體」/「編年史」特徵的數碼寶貝可置為活動狀態。
//! Inherited (zh-Hans): 【我方的回合结束时】[每回合1次]可支付1费用，并可以将我方1只拥有“X抗体”/“Chronicle”特征的数码宝贝转换为活跃状态。
//! Effect: none. Security: none. Digivolve requirements: none.
use crate::card_query::catalog::ex13_006 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_006::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::PayMemory { amount: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let ids = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid).is_some_and(|card| {
                    query::X_ANTIBODY.matches(&card) || query::CHRONICLE.matches(&card)
                })
            })
            .collect();
        Ok(Outcome::Sequence(
            ctx.pick_from_iids_or_none_prompt(ids, 1, &UNSUSPEND)?
                .into_iter()
                .map(|iid| Op::Unsuspend { iid })
                .collect(),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX13-006",
    name: "ドリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[
        TypeTrait::LESSER,
        TypeTrait::X_ANTIBODY,
        TypeTrait::CHRONICLE,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn] [Once Per Turn]",
            "【自分のターン終了時】[ターン1回]",
            "【我方回合結束時】［每回合1次］",
            "【我方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Your Turn] [Once Per Turn] By paying 1 cost, 1 of your Digimon with the [X Antibody] or [Chronicle] trait may unsuspend.",
            "【自分のターン終了時】[ターン1回]1コスト支払うことで、特徴「X抗体」/「クロニクル」を持つ自分のデジモン1体をアクティブにできる。",
            "【我方回合結束時】［每回合1次］耗費消耗值1，我方1隻擁有「X抗體」/「編年史」特徵的數碼寶貝可置為活動狀態。",
            "【我方的回合结束时】[每回合1次]可支付1费用，并可以将我方1只拥有“X抗体”/“Chronicle”特征的数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::EndOfTurn,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &PAY,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(options.len() as i32)
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static HOST: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T540-006-HOST", "Host", 3)
    };
    static X: CardDef = CardDef {
        number: "T540-006-X",
        traits: &[TypeTrait::X_ANTIBODY],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..HOST
    };
    static CHRONICLE: CardDef = CardDef {
        number: "T540-006-CHRONICLE",
        traits: &[TypeTrait::CHRONICLE],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..HOST
    };
    #[test]
    fn actual_end_turn_pays_one_before_unsuspending_a_qualified_ally_and_can_pay_without_one() {
        let registry = Registry::new(vec![&CARD, &HOST, &X, &CHRONICLE, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for target in [&X, &CHRONICLE, &HOST] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].battle = vec![
                            Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), HOST.number.into()]
                                } else {
                                    vec![HOST.number.into()]
                                },
                            )
                            .with_suspended(true),
                            Instance::new(2, vec![target.number.into()]).with_suspended(true),
                        ];
                        if !inherited {
                            game.players[seat].breeding =
                                vec![Instance::new(3, vec![CARD.number.into()])];
                        }
                        let mut engine = Engine::new(game, &registry);
                        let step = input(&mut engine, &registry, Ok(Action::Pass));
                        finish(&mut engine, &registry, step, accept);
                        let paid = inherited && accept;
                        let unsuspended = paid && target.number != HOST.number;
                        assert_eq!(
                            engine.committed().players[seat].battle[1].suspended,
                            !unsuspended
                        );
                        assert!(engine.committed().players[seat].battle[0].suspended);
                        assert_eq!(
                            engine.committed().memory,
                            (3 + i32::from(paid)) * if seat == 0 { -1 } else { 1 }
                        );
                        assert_eq!(engine.committed().turn, 1 - seat);
                    }
                }
            }
        }
    }
}
