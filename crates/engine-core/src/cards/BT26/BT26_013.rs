//! BT26-013 Musyamon / ムシャモン — digimon; red / purple; Lv.4; DP 5000; play cost 4.
//! Form: 成熟期; Attribute: ウィルス種; Traits: 魔人型 / シャンバラ / TB / TS.
//! Digivolve: [{"colors": ["red", "purple"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Shambala]/[TS] trait: Cost 2
//! ＜Blocker＞[On Play] [On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's Digimon with 6000 DP or less.
//! inherited_effect (en): [Your Turn] This Digimon gets +2000 DP.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「シャンバラ」/「TS」を持つLv.3:コスト2
//! ≪ブロッカー≫【登場時】【消滅時】自分の手札1枚を破棄することで、DP6000以下の相手のデジモン1体を消滅させる。
//! inherited_effect (ja): 【自分のターン】このデジモンをDP+2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「香巴拉」/「TS」特徵Lv.3:消耗值2《格擋》【登場時】【消滅時】廢除我方手牌1張，並消滅對方1隻DP值6000以下的數碼寶貝。
//! inherited_effect (zh-Hant): 【我方回合】此數碼寶貝的DP值+2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“香巴拉”/“TS”特征的Lv.3：费用2
//! 《阻挡者》
//! 【登场时】【消灭时】可丢弃我方的1张手牌，并消灭对方1只DP不高于6000的数码宝贝。
//! inherited_effect (zh-Hans): 【我方的回合】此数码宝贝的DP+2000。
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_013::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_dp(6000), false, &TARGET)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-013",
    name: "ムシャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::WIZARD,
        TypeTrait::SHAMBALA,
        TypeTrait::TB,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ", "TS"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【登場時】【消滅時】自分の手札1枚を破棄することで、DP6000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【消滅時】廢除我方手牌1張，並消滅對方1隻DP值6000以下的數碼寶貝。",
                "【登场时】【消灭时】可丢弃我方的1张手牌，并消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
    ],
    properties: &[Property::Blocker],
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
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-013-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-013-HOST",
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
        number: "T538-013-DELETE",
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

    static TARGET: CardDef = CardDef {
        number: "T538-013-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_and_deletion_require_hand_payment_then_delete_the_six_thousand_target() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TARGET]);
        for seat in 0..2 {
            for deletion in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(if deletion { 1 - seat } else { seat });
                    g.players[seat].hand = if deletion {
                        vec![FILL.number.into()]
                    } else {
                        vec![CARD.number.into(), FILL.number.into()]
                    };
                    if deletion {
                        g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    }
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![TARGET.number.into()]),
                        Instance::new(21, vec![HOST.number.into()]),
                    ];
                    if deletion {
                        g.players[1 - seat]
                            .battle
                            .push(Instance::new(30, vec![DELETE.number.into()]));
                    }
                    let mut e = Engine::new(g, &r);
                    let action = if deletion {
                        Action::ActivateMain { iid: 30 }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .any(|card| card.as_str() == FILL.number),
                        accept
                    );
                    assert_eq!(e.committed().players[seat].hand.len(), usize::from(!accept));
                    assert_eq!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20),
                        !accept
                    );
                    assert!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 21)
                    );
                }
            }
        }
    }
    #[test]
    fn inherited_dp_and_top_blocker_use_their_separate_roles() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TARGET]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                Instance::new(2, vec![CARD.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 11000);
            assert!(!crate::has_keyword(e.game(), &r, 1, Property::Blocker));
            assert!(crate::has_keyword(e.game(), &r, 2, Property::Blocker));
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 9000);
        }
    }
    #[test]
    fn printed_top_blocker_pays_suspension_and_retargets_but_under_role_does_not_block() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            for top in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    if top {
                        vec![CARD.number.into()]
                    } else {
                        vec![CARD.number.into(), HOST.number.into()]
                    },
                )];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                if top {
                    assert_eq!(step, StepResult::AwaitDecision);
                    let d = e.decision().expect("actual block window");
                    assert_eq!(d.chooser, seat);
                    assert_eq!(d.prompt.intent, PickIntent::Block);
                    assert_eq!(answer(&mut e, &r, Answer::Iids(vec![1])), StepResult::Idle);
                } else {
                    assert_eq!(step, StepResult::Idle);
                }
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if top { 5 } else { 4 }
                );
                assert_eq!(
                    e.committed().players[seat].battle[0].suspended,
                    top,
                    "actual blocking paid suspension"
                );
                assert_eq!(
                    e.events()
                        .iter()
                        .any(|ev| matches!(ev, ClientEvent::Blocked { .. })),
                    top,
                    "the battle really retargeted to the blocker"
                );
            }
        }
    }
}
