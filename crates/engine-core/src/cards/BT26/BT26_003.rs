//! BT26-003 Kyaromon / キャロモン — digi-egg; black; Lv.2; DP None; play cost None.
//! Form: 幼年期; Attribute: None; Traits: レッサー型 / グローイングドーン / ビートブレイク.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by trashing the bottom face-down card from under any of your Tamers, change the attack target to 1 of your [Glowing Dawn] trait Digimon.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、アタックの対象を特徴「グローイングドーン」を持つ自分のデジモン1体に変更する。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【對方回合】［每回合1次］對方數碼寶貝攻擊時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將攻擊對象變更為我方1隻擁有「灼熱黎明」特徵的數碼寶貝。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将攻击对象变更为我方1只拥有“光辉黎明”特征的数码宝贝。
//! security_effect (zh-Hans): none
//! Q&A: Q6952, Q6953.
use crate::card_query::catalog::bt26_003 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_003::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(
                Filter::your_digimon().with_trait(&query::GLOWING_DAWN),
                false,
                &TARGET,
            )?
            .map_or(Outcome::Nothing, |target| {
                Outcome::Sequence(vec![Op::SwitchAttackTarget {
                    target: AttackTarget::Digimon(target),
                }])
            }))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-003",
    name: "キャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[
        TypeTrait::LESSER,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn] [Once Per Turn]",
            "【相手のターン】[ターン1回]",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by trashing the bottom face-down card from under any of your Tamers, change the attack target to 1 of your [Glowing Dawn] trait Digimon.",
            "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、アタックの対象を特徴「グローイングドーン」を持つ自分のデジモン1体に変更する。",
            "【對方回合】［每回合1次］對方數碼寶貝攻擊時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將攻擊對象變更為我方1隻擁有「灼熱黎明」特徵的數碼寶貝。",
            "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将攻击对象变更为我方1只拥有“光辉黎明”特征的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenOpponentAttacks,
        StagedEffectBox {
            turn: TurnScope::OpponentTurn,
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
    static FILL: CardDef = CardDef {
        number: "T538-003-F",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-003-H",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[
            TypeTrait::GLOWING_DAWN,
            TypeTrait::BAGRA_ARMY,
            TypeTrait::TS,
        ],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-003-T",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::GLOWING_DAWN, TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty(), "{:?}", e.refusals());
    }

    #[test]
    fn paid_redirect_and_pay_without_a_target_follow_q6953() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TAMER]);
        for seat in 0..2 {
            for accept in [false, true] {
                for target in [false, true] {
                    let mut g = setup(1 - seat);
                    g.players[seat].security = vec![SecCard::down(TAMER.number.into()); 5];
                    g.players[seat].battle.push(Instance::new(
                        1,
                        vec![CARD.number.into(), FILL.number.into()],
                    ));
                    if target {
                        g.players[seat]
                            .battle
                            .push(Instance::new(3, vec![HOST.number.into()]));
                    }
                    let mut t = Instance::new(10, vec![TAMER.number.into()]);
                    t.stack_mut().insert(0, StackCard::down(FILL.number.into()));
                    g.players[seat].battle.push(t);
                    g.players[1 - seat]
                        .battle
                        .push(Instance::new(20, vec![FILL.number.into()]));
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 20,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut e, &r, step, accept);
                    let paid = e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 10)
                        .expect("Tamer")
                        .stack()
                        .len()
                        .saturating_sub(1)
                        == 0;
                    assert_eq!(paid, accept);
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        if accept && target { 5 } else { 4 }
                    );
                    assert_eq!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20),
                        !(accept && target)
                    );
                }
            }
        }
    }
}
