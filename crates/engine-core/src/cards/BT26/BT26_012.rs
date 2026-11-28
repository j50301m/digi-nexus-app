//! BT26-012 Manekimon / マネキモン — digimon; red / yellow; Lv.4; DP 6000; play cost 5.
//! Form: 成熟期; Attribute: ワクチン種; Traits: パペット型 / シャンバラ / TB.
//! Digivolve: [{"colors": ["red", "yellow"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Shambala] trait: Cost 2
//! [Main] [Once Per Turn] You may play or use 1 [TB] trait card from your hand with the cost reduced by 2.
//! inherited_effect (en): [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「シャンバラ」を持つLv.3:コスト2
//! 【メイン】[ターン1回]自分の手札から、特徴「TB」を持つカード1枚を支払うコスト-2で登場/使用できる。
//! inherited_effect (ja): 【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「香巴拉」特徵Lv.3:消耗值2【主要】［每回合1次］從我方手牌中，1張擁有「TB」特徵的卡片耗費消耗值-2即可登場/使用。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“香巴拉”特征的Lv.3：费用2
//! 【主要】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场/使用1张拥有“TB”特征的卡牌。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。
//! security_effect (zh-Hans): none
//! Q&A: Q6966, Q6967, Q6968.
use crate::card_query::catalog::bt26_012 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_012::*;
fn play(ctx: &ActivationCtx) -> RunResult {
    let mut ops = vec![];
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        |d| query::TB.matches(&d),
        2,
        &GATE,
        &PLAY,
    )?;
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-012",
    name: "マネキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::PUPPET, TypeTrait::SHAMBALA, TypeTrait::TB],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] You may play or use 1 [TB] trait card from your hand with the cost reduced by 2.",
                "【メイン】[ターン1回]自分の手札から、特徴「TB」を持つカード1枚を支払うコスト-2で登場/使用できる。",
                "【主要】［每回合1次］從我方手牌中，1張擁有「TB」特徵的卡片耗費消耗值-2即可登場/使用。",
                "【主要】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场/使用1张拥有“TB”特征的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: play,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::ModifyDp {
                                iid,
                                delta: -2000,
                                duration: Duration::ThisTurn,
                            }])
                        }))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-012-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-012-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-012-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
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

    static OPTION: CardDef = CardDef {
        number: "T538-012-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::TB],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    #[test]
    fn main_can_play_or_use_one_hand_card_at_two_less_cost() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &OPTION]);
        for seat in 0..2 {
            for option in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand =
                        vec![if option { OPTION.number } else { HOST.number }.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                    finish(&mut e, &r, step, accept);
                    let payment = if !accept {
                        0
                    } else if option {
                        1
                    } else {
                        3
                    };
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            10 - payment
                        } else {
                            -10 + payment
                        }
                    );
                    assert_eq!(e.committed().players[seat].hand.len(), usize::from(!accept));
                    assert_eq!(
                        e.committed().players[seat].battle.len(),
                        if accept && !option { 2 } else { 1 }
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .any(|card| card.as_str() == OPTION.number),
                        accept && option
                    );
                }
            }
        }
    }
    #[test]
    fn inherited_attack_reduces_opposing_dp_until_turn_end() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &OPTION]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 20), 7000);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 20), 9000);
        }
    }
}
