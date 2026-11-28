//! P-095 Pause Plug-In P（無効化プラグインP） — option / yellow / play 5.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: none.
//! Digivolve: [].
//! Effect (en): While you have a Tamer, you may use this card without meeting its color requirements.[Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gets -6000 DP and that Digimon's [When Digivolving] effects don't activate.
//! Effect (ja): 自分のテイマーがいる間、このカードは色条件を無視できる。
//! 【メイン】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-6000。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): [Security] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, add this card to the hand.
//! Security (ja): 【セキュリティ】ターン終了まで、相手のデジモン1体をDP-6000。その後、このカードを手札に加える。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_095::*;

fn main(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: duration.clone(),
        },
        Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration,
        },
    ]))
}
fn security(ctx: &Ctx) -> RunResult {
    let mut ops = vec![];
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECURITY_TARGET)?
    {
        ops.push(Op::ModifyDp {
            iid,
            delta: -6000,
            duration: Duration::ThisTurn,
        });
    }
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}
pub static CARD: CardDef = CardDef {
    number: "P-095",
    name: "無効化プラグインP",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
    color_waiver: Some(tamer_color_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "While you have a Tamer, you may use this card without meeting its color requirements.\n[Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gets -6000 DP and that Digimon's [When Digivolving] effects don't activate.",
                "自分のテイマーがいる間、このカードは色条件を無視できる。\n【メイン】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-6000。",
                "場上存在我方馴獸師時，可無視顏色條件使用此張卡片。\n【主要】在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP值-6000。",
                "我方的场上存在驯兽师期间，此卡牌可以无视颜色条件。\n【主要】直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, add this card to the hand.",
                "【セキュリティ】ターン終了まで、相手のデジモン1体をDP-6000。その後、このカードを手札に加える。",
                "【安全區】在回合結束前，對方1隻數碼寶貝的DP值-6000。之後，將這張卡片加入手牌。",
                "【安防】直到回合结束为止，对方1只数码宝贝的DP-6000。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SHARED: CardDef = CardDef {
        number: "T535-SHARED",
        name: "Shared",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(10),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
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
    static OBSERVER: CardDef = CardDef {
        number: "T535-OBSERVER",
        name: "Observer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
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
    const COST: EffectStage = EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TARGET),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TARGET,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 3,
            }]))
        }),
    });
    static COST_TARGET: CardDef = CardDef {
        number: "T535-COST",
        name: "Cost",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(10),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &COST,
            },
        )],
        ..CardDef::EMPTY
    };
    static INVOKER: CardDef = CardDef {
        number: "T535-INVOKER",
        name: "Invoker",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::your_digimon())
                            .into_iter()
                            .take(1)
                            .map(|target_iid| Op::ActivateEffectBox {
                                target_iid,
                                invocation: EffectInvocation::default(),
                                when: When::WhenDigivolving,
                                include_under: false,
                                only_bottom: false,
                                only_top_under: false,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &INVOKER,
            &CARD,
            &FILL,
            &SOURCE,
            &TAMER,
            &SHARED,
            &OBSERVER,
            &COST_TARGET,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn compare_run(left: &Engine<'_>, right: &Engine<'_>, r: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(right.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                left.event_log().project(EventViewer::Seat(seat)),
                right.event_log().project(EventViewer::Seat(seat))
            );
            let l: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let r: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(l, r);
        }
    }
    fn assert_projection(e: &Engine<'_>, r: &Registry) {
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        assert_eq!(e.decision(), restored.decision());
        if e.decision().is_some() {
            assert_eq!(
                serde_json::to_value(e.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            if e.decision().is_some() {
                assert_eq!(
                    e.event_log().project(EventViewer::Seat(seat)),
                    restored.event_log().project(EventViewer::Seat(seat))
                );
            }
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.game(), seat, r).unwrap())
                    .unwrap()
            );
        }
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert_projection(e, r);
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        compare_run(e, &restored, r);
        assert_projection(e, r);
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        // Compare the completed action before checking an idle restore's intentionally empty feed.
        assert_projection(e, r);
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "{a:?}"
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut twin = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare_run(e, &twin, r);
        result
    }

    fn apply_pause(r: &Registry) -> Game {
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[TAMER.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(2, &[SOURCE.number])];
        let mut e = Engine::new(g, r);
        let step = act(
            &mut e,
            r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        finish(&mut e, r, step);
        assert_eq!(e.committed().memory, 5);
        assert_eq!(crate::effective_dp(e.committed(), r, 2), 6000);
        e.committed().clone()
    }
    #[test]
    fn tamer_waiver_is_only_your_battle_area() {
        let r = registry();
        for zone in 0..4 {
            let mut g = base();
            g.players[0].hand = vec![CARD.number.into()];
            match zone {
                0 => g.players[0].battle = vec![inst(1, &[TAMER.number])],
                1 => g.players[1].battle = vec![inst(1, &[TAMER.number])],
                2 => g.players[0].breeding = vec![inst(1, &[TAMER.number])],
                _ => g.players[0].trash = vec![TAMER.number.into()],
            };
            assert_eq!(
                crate::legal_actions(&g, &r)
                    .unwrap()
                    .contains(&Action::UseOption {
                        player: 0,
                        hand_idx: 0
                    }),
                zone == 0
            );
        }
    }
    #[test]
    fn suppression_keeps_attack_half_and_other_card_observers_and_does_not_spend_opt() {
        let r = registry();
        let mut g = apply_pause(&r);
        g.turn = 1;
        g.memory = -10;
        g.players[1].hand = vec![SHARED.number.into()];
        g.players[1].battle.push(inst(3, &[OBSERVER.number]));
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 2,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(
            e.committed().players[1].hand.len(),
            2,
            "bonus plus observer; shared box is suppressed"
        );
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(
            e.committed().players[1].hand.len(),
            3,
            "attack half retains its once-per-turn use"
        );
    }
    #[test]
    fn suppression_happens_before_by_payment() {
        let r = registry();
        let mut g = apply_pause(&r);
        g.turn = 1;
        g.memory = -10;
        g.players[1].hand = vec![COST_TARGET.number.into(), FILL.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 2,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, -10);
        assert_eq!(e.committed().players[1].hand.len(), 2);
        assert!(e.committed().players[1].trash.is_empty());
    }
    #[test]
    fn security_debuff_returns_card_even_when_target_deleted() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -8;
        g.players[1].battle = vec![inst(2, &[FILL.number])];
        g.players[0].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].hand, vec![CARD.number]);
        assert!(e.committed().players[1].battle.is_empty());
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-095");
        assert_eq!(CARD.name, "無効化プラグインP");
        assert_eq!(CARD.card_type, CardType::Option);
        assert_eq!(CARD.colors, &[Color::Yellow]);
        assert_eq!(CARD.play_cost, CardNumber::new(5));
        assert!(!CARD.level.exists());
        assert!(!CARD.dp.exists());
        assert_eq!(CARD.form.as_trait(), Form::Absent.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Absent.as_trait());
        assert!(CARD.traits.is_empty());
        assert!(CARD.digivolve.is_empty());
        assert_eq!(CARD.effect_texts.len(), 2);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert!(b.passive.is_empty());
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "security-1")
            .unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn externally_activating_a_suppressed_digivolving_box_also_stays_blocked() {
        let r = registry();
        let mut g = apply_pause(&r);
        g.turn = 1;
        g.memory = -10;
        g.players[1].hand = vec![SHARED.number.into()];
        g.players[1].battle.push(inst(3, &[INVOKER.number]));
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 2,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[1].hand.len(), 1);
        let step = act(&mut e, &r, Action::ActivateMain { iid: 3 });
        finish(&mut e, &r, step);
        assert_eq!(
            e.committed().players[1].hand.len(),
            1,
            "Q5753 also blocks borrowed activation"
        );
    }
    #[test]
    fn main_restriction_and_dp_reduction_expire_at_the_opponents_turn_end() {
        let r = registry();
        let g = apply_pause(&r);
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, step);
        assert_eq!(e.committed().turn, 1);
        assert_eq!(crate::effective_dp(e.committed(), &r, 2), 6000);
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            2,
            Restriction::WhenDigivolvingEffects
        ));
        let step = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, step);
        assert_eq!(e.committed().turn, 0);
        assert_eq!(crate::effective_dp(e.committed(), &r, 2), 12000);
        assert!(!crate::restriction_active(
            e.committed(),
            &r,
            2,
            Restriction::WhenDigivolvingEffects
        ));
    }
    #[test]
    fn latest_pause_plugin_control_keeps_both_effects_through_upcoming_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].battle = vec![witness::instance(1, &["BT1-085"])];
            game.players[owner].hand = vec!["P-095".into()];
            game.players[1 - owner].battle = vec![witness::instance(10, &["BT2-065"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::UseOption {
                        player: owner,
                        hand_idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 10), 5000);
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                10,
                Restriction::WhenDigivolvingEffects
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 10), 5000);
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                10,
                Restriction::WhenDigivolvingEffects
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 10), 11000);
            assert!(!crate::restriction_active(
                engine.game(),
                &registry,
                10,
                Restriction::WhenDigivolvingEffects
            ));
        }
    }
}
