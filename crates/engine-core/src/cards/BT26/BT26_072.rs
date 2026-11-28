//! BT26-072 Peckmon / ペックモン — digimon; purple; Lv.4; DP 5000; play cost 4.
//! Form: 成熟期; Attribute: ワクチン種; Traits: 鳥型 / セイバーズ.
//! Digivolve: [{"colors": ["purple"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DATA SQUAD] trait: Cost 2
//! ＜Blocker＞[On Play] [When Digivolving] By trashing 1 card in your hand or placing it face down under any of your [Keenan Crier]s, delete 1 of your opponent's level 4 or lower Digimon.
//! inherited_effect (en): [On Deletion] Your opponent trashes 1 card in their hand.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.3:コスト2
//! ≪ブロッカー≫【登場時】【進化時】自分の手札1枚を破棄するか自分の「イクト」の下に裏向きで置くことで、Lv.4以下の相手のデジモン1体を消滅させる。
//! inherited_effect (ja): 【消滅時】相手は自身の手札1枚を破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.3:消耗值2《格擋》【登場時】【進化時】廢除我方手牌1張或將我方1張手牌背面朝上放置在我方的「郁人」下面，並消滅對方1隻Lv.4以下的數碼寶貝。
//! inherited_effect (zh-Hant): 【消滅時】對方廢除自身手牌1張。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.3：费用2
//! 《阻挡者》
//! 【登场时】【进化时】可将我方的1张手牌丢弃或正面朝下置于我方场上的“郁人”下方，并消灭对方1只等级不高于Lv.4的数码宝贝。
//! inherited_effect (zh-Hans): 【消灭时】对方丢弃其1张手牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7094, Q7095, Q7096, Q7097.
use crate::card_query::catalog::bt26_072 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_072::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::Either {
        first: (
            &TRASH,
            AlternativeCost::TrashHand {
                accept: |_, _| true,
            },
        ),
        second: (
            &STORE,
            AlternativeCost::PlaceOwnHandFacedownUnder {
                destinations: |ctx| {
                    ctx.game
                        .battle(ctx.controller)
                        .filter(|i| {
                            top_card_def(ctx.game, ctx.registry, &i.iid())
                                .is_some_and(|d| d.is_tamer_card() && query::KEENAN.matches(&d))
                        })
                        .map(|i| i.iid())
                        .collect()
                },
            },
        ),
        prompt: &PAYMENT,
    },
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});
fn discard(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    let indices = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPPONENT)?;
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opp,
        indices,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-072",
    name: "ペックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::AVIAN, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "blocker",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand or placing it face down under any of your [Keenan Crier]s, delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】自分の手札1枚を破棄するか自分の「イクト」の下に裏向きで置くことで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】廢除我方手牌1張或將我方1張手牌背面朝上放置在我方的「郁人」下面，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】可将我方的1张手牌丢弃或正面朝下置于我方场上的“郁人”下方，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Your opponent trashes 1 card in their hand.",
                "【消滅時】相手は自身の手札1枚を破棄する。",
                "【消滅時】對方廢除自身手牌1張。",
                "【消灭时】对方丢弃其1张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlayOrDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| discard(ctx),
            },
        ),
    ],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-072-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-072-BLUE", 5, 7000)
    };
    static KEENAN: CardDef = CardDef {
        number: "T539-072-KEENAN",
        name: "イクト",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static OLD: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-072-OLD", 3, 1000)
    };
    static LOW: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-072-LOW", 4, 4000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-072-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-072-ENEMY", 5, 10000)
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        store: bool,
    ) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::ChooseGrouped { combos, .. } = d.kind.selection_kind() {
                Answer::Indices(
                    combos
                        .iter()
                        .find(|c| c.len() == if store { 2 } else { 1 })
                        .expect("offered payment route")
                        .clone(),
                )
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn on_play_and_evolution_pay_either_route_and_store_below_existing_hidden_cards() {
        let r = Registry::new(vec![&CARD, &FILL, &OLD, &BLUE, &LOW, &KEENAN, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for store in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                        g.players[seat].battle = vec![
                            Instance::new(2, vec![KEENAN.number.into()])
                                .with_stored_facedown(vec![OLD.number.into()]),
                        ];
                        if evolve {
                            g.players[seat]
                                .battle
                                .push(Instance::new(1, vec![FILL.number.into()]))
                        }
                        g.players[1 - seat].battle = vec![
                            Instance::new(20, vec![LOW.number.into()]),
                            Instance::new(21, vec![BLUE.number.into()]),
                        ];
                        let mut e = Engine::new(g, &r);
                        let a = if evolve {
                            Action::Digivolve {
                                player: seat,
                                hand_idx: 0,
                                target: 1,
                            }
                        } else {
                            Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }
                        };
                        let step = input(&mut e, &r, Ok(a));
                        finish(&mut e, &r, step, accept, store);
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
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            1 + usize::from(evolve) - usize::from(accept)
                        );
                        let hidden = e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap()
                            .stored_facedown();
                        let expected: Vec<CardId> = if accept && store {
                            vec![OLD.number.into(), FILL.number.into()]
                        } else {
                            vec![OLD.number.into()]
                        };
                        assert_eq!(hidden, expected);
                        if accept && store {
                            assert_eq!(
                                e.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 2)
                                    .unwrap()
                                    .stack_bottom()
                                    .map(String::as_str),
                                Some(FILL.number)
                            );
                        }
                        assert_eq!(
                            e.committed().players[seat].trash.len(),
                            usize::from(accept && !store)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn inherited_deletion_makes_opponent_choose_without_printed_blocker_leaking_to_host() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &ENEMY, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    if buried {
                        vec![CARD.number.into(), BLUE.number.into()]
                    } else {
                        vec![CARD.number.into()]
                    },
                )];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
                g.players[1 - seat].hand = vec![FILL.number.into(), BLUE.number.into()];
                assert_eq!(crate::has_keyword(&g, &r, 1, Property::Blocker), !buried);
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(20),
                    }),
                );
                let mut seen = false;
                for _ in 0..48 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if d.prompt.label.as_ref() == Some(OPPONENT.text()) {
                        assert_eq!(d.chooser, 1 - seat);
                        seen = true;
                        Answer::Indices(vec![1])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(seen, buried);
                assert!(e.committed().players[seat].battle.is_empty());
                assert_eq!(
                    e.committed().players[1 - seat].hand.len(),
                    2 - usize::from(buried)
                );
                if buried {
                    assert_eq!(
                        e.committed().players[1 - seat].trash,
                        vec![BLUE.number.to_owned()]
                    )
                }
            }
        }
    }
    #[test]
    fn printed_blocker_really_intercepts_an_attack_and_is_absent_when_buried_or_suspended() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for owner in 0..2 {
            for mode in ["printed", "buried", "suspended", "declined"] {
                let turn = 1 - owner;
                let mut g = setup(turn);
                let pile = if mode == "buried" {
                    vec![CARD.number.into(), FILL.number.into()]
                } else {
                    vec![CARD.number.into()]
                };
                g.players[owner].battle =
                    vec![Instance::new(1, pile).with_suspended(mode == "suspended")];
                g.players[turn].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                let mut offered = false;
                for _ in 0..48 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if d.prompt.intent == PickIntent::Block {
                        offered = true;
                        assert_eq!(d.chooser, owner);
                        let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind()
                        else {
                            panic!("actual blocker chooser")
                        };
                        assert!(options.contains(&1));
                        Answer::Iids(if mode == "printed" { vec![1] } else { vec![] })
                    } else if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
                let blocked = mode == "printed";
                assert_eq!(offered, mode == "printed" || mode == "declined");
                assert_eq!(
                    e.committed().players[owner].security.len(),
                    if blocked { 5 } else { 4 }
                );
                assert_eq!(
                    e.committed().players[turn]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20),
                    !blocked
                );
                assert_eq!(
                    e.committed().players[owner]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended,
                    blocked || mode == "suspended"
                );
            }
        }
    }
}
