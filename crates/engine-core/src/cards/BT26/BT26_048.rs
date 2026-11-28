//! BT26-048 BloomLordmon / ブルムロードモン — digimon; green / yellow; Lv.6; DP 12000; play cost 12.
//! Form: 究極体; Attribute: ワクチン種; Traits: 妖精型 / DM / Ver.4.
//! Digivolve: [{"colors": ["green", "yellow"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[DM] trait: Cost 3
//! ＜Alliance＞ ＜Vortex＞[When Digivolving] [When Attacking] By trashing any of your Digimon's bottom face-down digivolution card, you may play 1 6000 DP or lower [Ver.4] trait Digimon card from your hand without paying the cost.[All Turns] When effects trash face-down digivolution cards from your Digimon, 1 of your opponent's Digimon gets -6000 DP for the turn.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DM」を持つLv.5:コスト3
//! ≪連携≫≪ヴォルテクス≫【進化時】【アタック時】自分のデジモンの裏向きの進化元を下から1枚破棄することで、自分の手札から、特徴「Ver.4」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場できる。【お互いのターン】自分のデジモンの裏向きの進化元が効果で破棄されたとき、ターン終了まで、相手のデジモン1体をDP-6000。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DM」特徵Lv.5:消耗值3《聯手》《渦旋》【進化時】【攻擊時】從下面廢除我方數碼寶貝背面朝上的進化元卡1張，從我方手牌中，1張擁有「Ver.4」特徵DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。【雙方回合】我方數碼寶貝背面朝上的進化元因效果被廢除時，在回合結束前，對方1隻數碼寶貝的DP值-6000。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DM”特征的Lv.5：费用3
//! 《联协》《旋风》
//! 【进化时】【攻击时】可丢弃我方数码宝贝正面朝下的进化源中最下方的1张，并可以从我方的手牌中，不支付费用登场1张拥有“Ver.4”特征且DP不高于6000的数码宝贝卡牌。
//! 【双方的回合】当我方数码宝贝正面朝下的进化源因效果被丢弃时，直到回合结束为止，对方1只数码宝贝的DP-6000。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7050, Q7051.
use crate::card_query::catalog::bt26_048 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_048::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashBottomFacedown {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| facedown_digivolution_count(ctx.game, iid) > 0)
                    .collect()
            },
            prompt: &HOST,
            auto_single: false,
        },
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops = vec![];
        play_or_use_free(
            ctx,
            &mut ops,
            PlayUsePermission::PlayOnly,
            |d| d.is_digimon_card() && d.printed_dp().at_most(6000) && query::VER4.matches(&d),
            &PLAY,
        )?;
        Ok(ops_or_nothing(ops))
    }),
});
fn trigger(ctx: &Ctx) -> bool {
    ctx.event.placements().iter().any(|p| {
        p.trashed_facedown_digivolution()
            .is_some_and(|(_, owner)| owner == ctx.controller)
    })
}
fn debuff(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -6000,
                duration: Duration::ThisTurn,
            }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-048",
    name: "ブルムロードモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::FAIRY, TypeTrait::DM, TypeTrait::VER_4],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["DM"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Alliance＞ ＜Vortex＞",
                "≪連携≫≪ヴォルテクス≫",
                "《聯手》《渦旋》",
                "《联协》《旋风》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By trashing any of your Digimon's bottom face-down digivolution card, you may play 1 6000 DP or lower [Ver.4] trait Digimon card from your hand without paying the cost.",
                "【進化時】【アタック時】自分のデジモンの裏向きの進化元を下から1枚破棄することで、自分の手札から、特徴「Ver.4」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【進化時】【攻擊時】從下面廢除我方數碼寶貝背面朝上的進化元卡1張，從我方手牌中，1張擁有「Ver.4」特徵DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】可丢弃我方数码宝贝正面朝下的进化源中最下方的1张，并可以从我方的手牌中，不支付费用登场1张拥有“Ver.4”特征且DP不高于6000的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When effects trash face-down digivolution cards from your Digimon, 1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【お互いのターン】自分のデジモンの裏向きの進化元が効果で破棄されたとき、ターン終了まで、相手のデジモン1体をDP-6000。",
                "【雙方回合】我方數碼寶貝背面朝上的進化元因效果被廢除時，在回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【双方的回合】当我方数码宝贝正面朝下的进化源因效果被丢弃时，直到回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::CardPlacedInZone,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trigger)),
                run: |ctx| debuff(ctx),
            },
        ),
    ],
    properties: &[Property::Alliance, Property::Vortex],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-048-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-048-HOST",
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
        number: "T538-048-DELETE",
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
            let choice = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if d.prompt.label.as_ref()
                == Some(crate::decision::prompt::catalog::engine_sim_attack::ALLIANCE_ALLY.text())
                || d.prompt.intent == PickIntent::Block
            {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static VER4: CardDef = CardDef {
        number: "T538-048-VER4",
        name: "Ver4",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::DM, TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    static OVER: CardDef = CardDef {
        number: "T538-048-OVER",
        name: "Over",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-048-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(2),
        traits: &[TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T538-048-BIG",
        name: "Big",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        dp: CardNumber::new(20000),
        ..CardDef::EMPTY
    };
    static TRASH: CardDef = CardDef {
        number: "T538-048-TRASH",
        name: "Trash",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        dp: CardNumber::new(20000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                        iid: ctx.game.test_reference(1),
                        count: Declared::Fixed(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &VER4, &OVER, &TAMER, &BIG, &TRASH,
        ])
    }
    #[test]
    fn attack_pays_a_bottom_facedown_source_before_free_play_and_triggers_its_debuff() {
        let r = registry();
        for seat in 0..2 {
            for valid in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()])
                            .with_facedown_digivolution(vec![FILL.number.into()]),
                    ];
                    g.players[seat].hand = vec![
                        if valid { VER4.number } else { OVER.number }.into(),
                        TAMER.number.into(),
                    ];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![BIG.number.into()])];
                    g.players[1 - seat].security = vec![SecCard::down(TAMER.number.into()); 5];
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
                    assert_eq!(
                        e.committed().players[seat].battle.len(),
                        1 + usize::from(valid && accept)
                    );
                    assert_eq!(
                        e.committed().players[seat].battle[0].face_down_ids().len(),
                        usize::from(!accept)
                    );
                    assert_eq!(
                        crate::effective_dp(e.game(), &r, 20),
                        if accept { 14000 } else { 20000 }
                    );
                    assert_eq!(e.committed().memory, if seat == 0 { 10 } else { -10 });
                }
            }
        }
    }
    #[test]
    fn either_actors_effect_trash_can_trigger_own_facedown_debuff_and_faceup_does_not() {
        let r = registry();
        for seat in 0..2 {
            for actor in 0..2 {
                for down in [false, true] {
                    let mut g = setup(actor);
                    g.players[seat].battle = vec![if down {
                        Instance::new(1, vec![CARD.number.into()])
                            .with_facedown_digivolution(vec![FILL.number.into()])
                    } else {
                        Instance::new(1, vec![FILL.number.into(), CARD.number.into()])
                    }];
                    g.players[1 - seat].battle = vec![Instance::new(21, vec![BIG.number.into()])];
                    g.players[actor]
                        .battle
                        .push(Instance::new(20, vec![TRASH.number.into()]));
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut e, &r, step, true);
                    assert_eq!(
                        crate::effective_dp(e.game(), &r, 21),
                        if down { 14000 } else { 20000 }
                    );
                }
            }
        }
    }
    #[test]
    fn separate_facedown_trash_events_have_no_once_limit() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()])
                    .with_facedown_digivolution(vec![FILL.number.into(), FILL.number.into()]),
            ];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![TRASH.number.into()])];
            let mut e = Engine::new(g, &r);
            for expected in [14000, 8000] {
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                finish(&mut e, &r, step, true);
                assert_eq!(crate::effective_dp(e.game(), &r, 20), expected);
            }
        }
    }
    #[test]
    fn printed_alliance_pays_another_digimon_and_checks_two_security() {
        let r = Registry::new(vec![&CARD, &FILL, &VER4]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![VER4.number.into()]).with_played_this_turn(true),
            ];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            for _ in 0..12 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("actual Alliance");
                let requested = match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                        Answer::Iids(vec![2])
                    }
                    _ => crate::card_test_choices::first_complete_selection(&d.kind),
                };
                step = answer(&mut e, &r, requested);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("Alliance ally")
                    .suspended
            );
        }
    }
    #[test]
    fn printed_vortex_attacks_on_the_turn_it_was_played() {
        let r = Registry::new(vec![&CARD, &FILL]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle =
                vec![Instance::new(1, vec![CARD.number.into()]).with_played_this_turn(true)];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![FILL.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::Pass));
            for _ in 0..12 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("actual Vortex");
                let requested = match d.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                        Answer::Iids(vec![20])
                    }
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    _ => crate::card_test_choices::first_complete_selection(&d.kind),
                };
                step = answer(&mut e, &r, requested);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert!(e.committed().players[seat].battle[0].suspended);
            assert_eq!(e.committed().turn, 1 - seat);
        }
    }
}
