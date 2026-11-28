//! BT26-023 Mojyamon / モジャモン — digimon; blue; Lv.4; DP 4000; play cost 4.
//! Form: 成熟期; Attribute: ワクチン種; Traits: 珍獣型 / DM / Ver.4.
//! Digivolve: [{"colors": ["blue"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2
//! ＜Training＞ ＜Jamming＞[On Play] [When Attacking] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck.
//! inherited_effect (en): [When Attacking] If your hand has 7 or fewer cards, ＜Draw 1＞.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DM」を持つLv.3:コスト2
//! ≪トレーニング≫≪ジャミング≫【登場時】【アタック時】自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、Lv.4以下の相手のデジモン1体をデッキの下に戻す。
//! inherited_effect (ja): 【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DM」特徵Lv.3:消耗值2《鍛鍊》《干擾》【登場時】【攻擊時】將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，並將對方1隻Lv.4以下的數碼寶貝放回卡組下面。
//! inherited_effect (zh-Hant): 【攻擊時】若我方手牌在7張卡片以下，《1抽》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DM”特征的Lv.3：费用2
//! 《训练》《干扰》
//! 【登场时】【攻击时】可将我方1张手牌正面朝下置于此数码宝贝进化源最下方，并将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。
//! inherited_effect (zh-Hans): 【攻击时】若我方持有的手牌不多于7张，则《抽1张卡》。
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_023::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
        host: CostPlacementHost::This,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &TARGET)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }])
            }))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-023",
    name: "モジャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::RARE_ANIMAL, TypeTrait::DM, TypeTrait::VER_4],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["DM"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-training",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Training＞", "≪トレーニング≫", "《鍛鍊》", "《训练》"),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Jamming＞", "≪ジャミング≫", "《干擾》", "《干扰》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck.",
                "【登場時】【アタック時】自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、Lv.4以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【攻擊時】將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，並將對方1隻Lv.4以下的數碼寶貝放回卡組下面。",
                "【登场时】【攻击时】可将我方1张手牌正面朝下置于此数码宝贝进化源最下方，并将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If your hand has 7 or fewer cards, ＜Draw 1＞.",
                "【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(When::Main, TRAINING_BOX),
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
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.game.hand_len(ctx.controller) <= 7 {
                        Outcome::Sequence(vec![Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            },
        ),
    ],
    properties: &[Property::Jamming],
    main_in_breeding: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-023-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-023-HOST",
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
        number: "T538-023-DELETE",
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

    static LOW: CardDef = CardDef {
        number: "T538-023-LOW",
        name: "Low",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    static BOSS: CardDef = CardDef {
        number: "T538-023-BOSS",
        name: "Boss",
        card_type: CardType::Digimon,
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        ..CardDef::EMPTY
    };
    #[test]
    fn play_and_attack_place_hand_face_down_at_bottom_before_returning_level_four() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &LOW, &BOSS]);
        for seat in 0..2 {
            for attack in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    if attack {
                        g.players[seat].battle = vec![Instance::new(
                            1,
                            vec![HOST.number.into(), CARD.number.into()],
                        )];
                        g.players[seat].hand = vec![FILL.number.into()];
                    } else {
                        g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                    }
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![LOW.number.into()]),
                        Instance::new(21, vec![HOST.number.into()]),
                    ];
                    let mut e = Engine::new(g, &r);
                    let a = if attack {
                        Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let step = input(&mut e, &r, Ok(a));
                    finish(&mut e, &r, step, accept);
                    assert_eq!(e.committed().players[seat].hand.len(), usize::from(!accept));
                    let carrier = &e.committed().players[seat].battle[0];
                    assert_eq!(carrier.face_down_ids().len(), usize::from(accept));
                    if accept {
                        assert_eq!(
                            carrier.stack_bottom().map(String::as_str),
                            Some(FILL.number)
                        );
                    }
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
    fn training_works_on_field_and_breeding_and_inherited_draw_uses_hand_limit() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &LOW, &BOSS]);
        for seat in 0..2 {
            for breeding in [false, true] {
                let mut g = setup(seat);
                if breeding {
                    g.players[seat].breeding = vec![Instance::new(1, vec![CARD.number.into()])];
                } else {
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                }
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                finish(&mut e, &r, step, true);
                let carrier = if breeding {
                    &e.committed().players[seat].breeding[0]
                } else {
                    &e.committed().players[seat].battle[0]
                };
                assert!(carrier.suspended);
                assert_eq!(carrier.face_down_ids(), vec![FILL.number.to_string()]);
                assert_eq!(e.committed().players[seat].deck.len(), 11);
            }
            for hand in [7, 8] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), HOST.number.into()],
                )];
                g.players[seat].hand = vec![FILL.number.into(); hand];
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
                assert_eq!(e.committed().players[seat].hand.len(), 8);
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    if hand == 7 { 11 } else { 12 }
                );
            }
        }
    }
    #[test]
    fn top_jamming_survives_a_security_boss_without_any_payment() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &LOW, &BOSS]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].security = vec![SecCard::down(BOSS.number.into()); 5];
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
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
        }
    }
}
