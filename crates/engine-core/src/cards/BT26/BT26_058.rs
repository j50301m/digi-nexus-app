//! BT26-058 HiAndromon / ハイアンドロモン — digimon; black / yellow; Lv.6; DP 12000; play cost 12.
//! Form: 究極体; Attribute: ワクチン種; Traits: サイボーグ型 / CS.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3
//! ＜Reboot＞ ＜Blocker＞[When Digivolving] [When Attacking] [Once Per Turn] Your opponent's Digimon effects don't affect 1 of your [CS] trait Digimon until their turn ends.[All Turns] When any of your [CS] trait Digimon would leave the battle area, by placing this Digimon's top stacked card as its bottom digivolution card, they don't leave.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「CS」を持つLv.5:コスト3
//! ≪再起動≫≪ブロッカー≫【進化時】【アタック時】[ターン1回]相手のターン終了まで、特徴「CS」を持つ自分のデジモン1体は相手のデジモンの効果を受けない。【お互いのターン】特徴「CS」を持つ自分のデジモンがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、離れない。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「CS」特徵Lv.5:消耗值3《再起動》《格擋》【進化時】【攻擊時】［每回合1次］在對方回合結束前，我方1隻擁有「CS」特徵的數碼寶貝不受對方數碼寶貝的效果影響。【雙方回合】我方擁有「CS」特徵的數碼寶貝即將離開戰鬥區時，將1張疊放在此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，即不會離開。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“CS”特征的Lv.5：费用3
//! 《重启》《阻挡者》
//! 【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，我方1只拥有“CS”特征的数码宝贝不受到对方数码宝贝的效果影响。
//! 【双方的回合】当我方拥有“CS”特征的数码宝贝将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于此数码宝贝的进化源最下方，并使其不会离开。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7067, Q7068, Q7069, Q7070, Q7071, Q7072, Q7073.
use crate::card_query::catalog::bt26_058 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_058::*;
fn protect(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(
            Filter::your_digimon().with_trait(&query::IMMUNE_CS),
            false,
            &TARGET,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![iid],
                immunity: Immunity::OpponentDigimonEffects,
                duration: until_their_turn_end(ctx),
            }])
        }))
}
static LEAVERS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let ids = members
            .iter()
            .filter(|m| {
                m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller && d.is_digimon && d.matches_trait(&query::KEEP_CS)
                })
            })
            .map(|m| m.iid.clone())
            .collect::<Vec<_>>();
        Ok((!ids.is_empty()).then_some(ids))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&CYCLE),
        payment: CostPlan::One(CostPart::CycleTopToBottom {
            host: CostPlacementHost::This,
        }),
        benefit: &EffectStage::Replace(|_, s| Replace::PreventLeaves {
            targets: s.captured().clone(),
        }),
    }),
);
static KEEP: EffectStage = LEAVERS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT26-058",
    name: "ハイアンドロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::CYBORG, TypeTrait::CS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
            traits: &["CS"],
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
                "＜Reboot＞ ＜Blocker＞",
                "≪再起動≫≪ブロッカー≫",
                "《再起動》《格擋》",
                "《重启》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Your opponent's Digimon effects don't affect 1 of your [CS] trait Digimon until their turn ends.",
                "【進化時】【アタック時】[ターン1回]相手のターン終了まで、特徴「CS」を持つ自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【進化時】【攻擊時】［每回合1次］在對方回合結束前，我方1隻擁有「CS」特徵的數碼寶貝不受對方數碼寶貝的效果影響。",
                "【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，我方1只拥有“CS”特征的数码宝贝不受到对方数码宝贝的效果影响。",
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
                "[All Turns] When any of your [CS] trait Digimon would leave the battle area, by placing this Digimon's top stacked card as its bottom digivolution card, they don't leave.",
                "【お互いのターン】特徴「CS」を持つ自分のデジモンがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、離れない。",
                "【雙方回合】我方擁有「CS」特徵的數碼寶貝即將離開戰鬥區時，將1張疊放在此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，即不會離開。",
                "【双方的回合】当我方拥有“CS”特征的数码宝贝将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于此数码宝贝的进化源最下方，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| protect(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &KEEP,
            },
        ),
    ],
    properties: &[Property::Reboot, Property::Blocker],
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
        ..body("T539-058-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::CS],
        ..body("T539-058-HOST", 5, 7000)
    };
    static ALLY: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::CS],
        ..body("T539-058-ALLY", 4, 4000)
    };
    static DELETER: CardDef = CardDef {
        number: "T539-058-DELETE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(
                        Simultaneous::Delete {
                            targets: vec![ctx.game.test_reference(1), ctx.game.test_reference(2)],
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DIGIMON_DELETE: CardDef = CardDef {
        effects: DELETER.effects,
        ..body("T539-058-DIGIMONDELETE", 3, 3000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-058-SEC",
        card_type: CardType::Tamer,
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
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
    fn one_actual_top_cycle_protects_all_matching_leavers_in_the_simultaneous_batch() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &ALLY, &DELETER, &SEC]);
        for seat in 0..2 {
            for stacked in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(1 - seat);
                    g.players[seat].battle = vec![
                        Instance::new(
                            1,
                            if stacked {
                                vec![HOST.number.into(), CARD.number.into()]
                            } else {
                                vec![CARD.number.into()]
                            },
                        ),
                        Instance::new(2, vec![ALLY.number.into()]),
                    ];
                    g.players[1 - seat].battle =
                        vec![Instance::new(20, vec![DELETER.number.into()])];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut e, &r, step, accept);
                    let kept = stacked && accept;
                    assert_eq!(
                        e.committed().players[seat].battle.len(),
                        if kept { 2 } else { 0 }
                    );
                    if kept {
                        let h = e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap();
                        assert_eq!(
                            h.stack(),
                            vec![CARD.number.to_owned(), HOST.number.to_owned()]
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn real_evolution_grants_digimon_immunity_until_the_opponents_turn_ends() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &ALLY, &DIGIMON_DELETE, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![HOST.number.into()]),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![DIGIMON_DELETE.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(
                crate::collect_modifiers(e.game(), &r, 1)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
            );
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, false);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2)
            );
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert!(
                !crate::collect_modifiers(e.game(), &r, 1)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
            );
        }
    }
    #[test]
    fn printed_reboot_and_blocker_use_real_opponent_turn_actions() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle =
                vec![Instance::new(1, vec![CARD.number.into()]).with_suspended(true)];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert!(!e.committed().players[seat].battle[0].suspended);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(e.decision().unwrap().prompt.intent, PickIntent::Block);
            let step = answer(&mut e, &r, Answer::Iids(vec![1]));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].security.len(), 5);
            assert!(e.committed().players[seat].battle[0].suspended);
        }
    }
}
