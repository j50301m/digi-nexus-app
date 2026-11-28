//! BT26-006 Monimon / モニモン — digi-egg; purple; Lv.2; DP None; play cost None.
//! Form: 幼年期; Attribute: None; Traits: ブラウン型 / バグラ軍.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [When Attacking] [Once Per Turn] By trashing any 2 digivolution cards from your [Bagra Army] trait Digimon, you may play or use 1 [Bagra Army] trait card from your hand with the cost reduced by 2.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【アタック時】[ターン1回]特徴「バグラ軍」を持つ自分のデジモンの進化元を選んで2枚破棄することで、自分の手札から、特徴「バグラ軍」を持つカード1枚を支払うコスト-2で登場/使用できる。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］選擇並廢除2張我方擁有「巴古拉軍」特徵的數碼寶貝進化元卡，從我方手牌中，1張擁有「巴古拉軍」特徵的卡片耗費消耗值-2即可登場/使用。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]可选择我方拥有“巴格拉军”特征的数码宝贝的2张进化源丢弃，并可以从我方的手牌中，以需支付的费用-2登场/使用1张拥有“巴格拉军”特征的卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q6959, Q6960, Q6961.
use crate::card_query::catalog::bt26_006 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_006::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon().with_trait(&query::BAGRA_ARMY)),
        accept: None,
        count: CostCardCount::Exact(2),
        prompt: &UNDER,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops = vec![];
        play_or_use_discounted_step(
            ctx,
            &mut ops,
            PlayUsePermission::PlayOrUse,
            |d| query::BAGRA_ARMY.matches(&d),
            2,
            &PLAY,
        )?;
        Ok(ops_or_nothing(ops))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-006",
    name: "モニモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::CRT, TypeTrait::BAGRA_ARMY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By trashing any 2 digivolution cards from your [Bagra Army] trait Digimon, you may play or use 1 [Bagra Army] trait card from your hand with the cost reduced by 2.",
            "【アタック時】[ターン1回]特徴「バグラ軍」を持つ自分のデジモンの進化元を選んで2枚破棄することで、自分の手札から、特徴「バグラ軍」を持つカード1枚を支払うコスト-2で登場/使用できる。",
            "【攻擊時】［每回合1次］選擇並廢除2張我方擁有「巴古拉軍」特徵的數碼寶貝進化元卡，從我方手牌中，1張擁有「巴古拉軍」特徵的卡片耗費消耗值-2即可登場/使用。",
            "【攻击时】[每回合1次]可选择我方拥有“巴格拉军”特征的数码宝贝的2张进化源丢弃，并可以从我方的手牌中，以需支付的费用-2登场/使用1张拥有“巴格拉军”特征的卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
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
    static FILL: CardDef = CardDef {
        number: "T538-006-F",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-006-H",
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
        number: "T538-006-T",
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
    fn attack_requires_two_sources_and_pays_printed_play_cost_minus_two() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TAMER]);
        for seat in 0..2 {
            for sources in [1, 2] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    let mut stack = vec![CARD.number.into()];
                    if sources == 2 {
                        stack.push(FILL.number.into());
                    }
                    stack.push(HOST.number.into());
                    g.players[seat].battle = vec![Instance::new(1, stack)];
                    g.players[seat].hand = vec![HOST.number.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut e, &r, step, accept);
                    let paid = accept && sources == 2;
                    assert_eq!(e.committed().players[seat].hand.len(), usize::from(!paid));
                    assert_eq!(
                        e.committed().players[seat].battle.len(),
                        if paid { 2 } else { 1 }
                    );
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            if paid { 7 } else { 10 }
                        } else if paid {
                            -7
                        } else {
                            -10
                        }
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .expect("carrier")
                            .stack()
                            .len()
                            .saturating_sub(1),
                        if paid { 0 } else { sources }
                    );
                }
            }
        }
    }
    static USE_OPTION: CardDef = CardDef {
        number: "T538-006-USE-OPTION",
        name: "Use partner",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::BAGRA_ARMY],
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
    static USE_DUAL: CardDef = CardDef {
        number: "T538-006-USE-DUAL",
        name: "Dual partner",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        traits: &[TypeTrait::BAGRA_ARMY],
        dual: Some(DualSide {
            name: "Dual option partner",
            colors: &[Color::Purple],
            use_cost: CardNumber::new(6),
            option_effect: &[Effect::option_use(EffectProgram {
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
        }),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_benefit_uses_ordinary_and_dual_option_faces_with_discounted_payment() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &USE_OPTION, &USE_DUAL]);
        for seat in 0..2 {
            for dual in [false, true] {
                let partner = if dual { &USE_DUAL } else { &USE_OPTION };
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                    Instance::new(2, vec![FILL.number.into(), HOST.number.into()]),
                ];
                g.players[seat].hand = vec![partner.number.into()];
                let action = Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                };
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, true);
                let total_paid = (if dual { 6 } else { 5 } - 2) - 1;
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        10 - total_paid
                    } else {
                        -10 + total_paid
                    },
                    "actual Option-side payment then GainMemory1; no Digimon-side play cost"
                );
                assert!(
                    e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c.as_str() == partner.number),
                    "the Option completed and went to the trash"
                );
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == partner.number)),
                    "a DUAL benefit used its Option face"
                );
                assert!(e.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated{source,timing,..} if source.card.as_deref()==Some(partner.number) && *timing==Some(EffectTiming::Main))));
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .map(|i| i.stack().len())
                        .sum::<usize>(),
                    2,
                    "actual fee takes one source from each of the two hosts"
                );
            }
        }
    }
    static TRASH_CANARY: CardDef = CardDef {
        number: "T538-006-TRASH-CANARY",
        name: "Trashed source canary",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        traits: &[TypeTrait::BAGRA_ARMY],
        effects: &[Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn xros_finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        consume_attacker: bool,
        reuse_source: bool,
    ) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual source/Xros choice");
            let a=match d.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect{..}=>Answer::Number(0),
            DecisionKind::ChooseMaterials{options,zones,locations,..} if d.prompt.label.as_ref()==Some(crate::decision::prompt::catalog::engine_sim_xros_link::XROS_OPTIONAL_MATERIALS.text()) || d.prompt.label.as_ref()==Some(crate::decision::prompt::catalog::engine_sim_xros_link::XROS_MATERIALS.text())=>{
                let chosen:Vec<usize>=(0..options.len()).filter(|ix|if reuse_source {zones.get(*ix)==Some(&CardZone::Trash)&&options[*ix]==TRASH_CANARY.number}else{consume_attacker&&locations.get(*ix).and_then(Option::as_ref).is_some_and(|p|p.iid==1)}).collect();
                Answer::Indices(chosen)
            },
            _=>crate::card_test_choices::first_complete_selection(&d.kind),
        };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle, "remaining {:?}", e.decision());
    }
    #[test]
    fn q6960_actual_discounted_digixros_consuming_the_attacker_cancels_the_attack() {
        let all = crate::card_registry();
        let xros = all.get("EX10-034").expect("formal Bagra DigiXros");
        let r = Registry::new(vec![&CARD, &FILL, &HOST, xros]);
        for seat in 0..2 {
            for consume in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), FILL.number.into(), HOST.number.into()],
                )];
                g.players[seat].hand = vec![xros.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                xros_finish(&mut e, &r, step, consume, false);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    !consume
                );
                let played = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(String::as_str) == Some(xros.number))
                    .expect("actual formal Xros play");
                assert_eq!(
                    played
                        .stack()
                        .iter()
                        .filter(|c| c.as_str() == HOST.number)
                        .count(),
                    usize::from(consume)
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if consume { 5 } else { 4 },
                    "Q6960 the missing attacker cannot check security"
                );
            }
        }
    }
    #[test]
    fn q6961_actual_tamer_reusing_the_just_trashed_source_cancels_its_pending_draw() {
        let all = crate::card_registry();
        let xros = all.get("EX10-034").expect("formal Bagra Xros");
        let tamer = all
            .get("EX10-064")
            .expect("formal trash material permission");
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TRASH_CANARY, xros, tamer]);
        for seat in 0..2 {
            for reuse in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(
                        1,
                        vec![
                            CARD.number.into(),
                            TRASH_CANARY.number.into(),
                            HOST.number.into(),
                        ],
                    ),
                    Instance::new(10, vec![tamer.number.into()]),
                ];
                g.players[seat].hand = vec![xros.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                xros_finish(&mut e, &r, step, false, reuse);
                assert_eq!(
                    e.committed().players[seat].hand.len(),
                    usize::from(!reuse),
                    "the queued synthetic partner draw is cancelled only when its original card leaves trash before resolution"
                );
                assert_eq!(
                    e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c.as_str() == TRASH_CANARY.number),
                    !reuse
                );
                let played = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(String::as_str) == Some(xros.number))
                    .expect("formal Xros play");
                assert_eq!(
                    played
                        .stack()
                        .iter()
                        .any(|c| c.as_str() == TRASH_CANARY.number),
                    reuse
                );
            }
        }
    }
}
