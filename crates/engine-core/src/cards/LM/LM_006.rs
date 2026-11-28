//! LM-006 Cthyllamon（クティーラモン） — Blue/Purple Digimon, Lv.6, DP11000, play11.
//! Mega / Virus / Fairy. Digivolve: Blue Lv.5 cost3 or Purple Lv.5 cost3.
//! ［トラッシュ］【メイン】自分のテイマー1体をデッキの下に戻すことで、このカードを、戻したテイマーの登場コスト分、支払う登場コストをマイナスして登場させる。
//! 【登場時】【進化時】相手のデジモン1体の進化元を下から3枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン全てはアタックできない。
//! Q3996: the no-digivolution attack restriction stops applying when digivolution cards are gained.
//! Inherited: none. Security: none.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_006::*;

static RETURN_AND_PLAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
        may_decline: true,
        candidates: |ctx| {
            ctx.game
                .battle(ctx.controller)
                .filter(|i| {
                    ctx.game
                        .live_top(ctx.registry, &i.iid())
                        .is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid())
                .collect()
        },
        prompt: &RETURN,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let Some(tamer) = paid.field_target(0) else {
            return Ok(Outcome::Nothing);
        };
        let Some(returned) = paid.applied().departed_card(tamer) else {
            return Ok(Outcome::Nothing);
        };
        let Some(index) = ctx.source_trash_index() else {
            return Ok(Outcome::Nothing);
        };
        // An absent reference supplies no discount; it does not cancel the play.
        let payment =
            Payment::printed_cost_reduced_by(returned.play_cost()).unwrap_or(Payment::FULL);
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: ctx.controller,
            zone: Zone::Trash,
            index,
            payment,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

fn lock_sourceless(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        max_level: None,
        suspended: None,
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Attack),
        max_digivolution_cards: Some(0),
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH)? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::TrashBottomDigivolution {
                iid,
                count: Declared::Fixed(3),
            }],
            |ctx, _| lock_sourceless(ctx),
        )),
        None => lock_sourceless(ctx),
    }
}

pub static CARD: CardDef = CardDef {
    number: "LM-006",
    name: "クティーラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::FAIRY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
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
                "[Trash] [Main]",
                "［トラッシュ］【メイン】",
                "［廢卡區］【主要】",
                "[废弃区]【主要】",
            )),
            text: PromptText::new(
                "[Trash] [Main] By returning 1 of your Tamers to the bottom of the deck, play this card with the play cost reduced by the play cost of the returned Tamer.",
                "［トラッシュ］【メイン】自分のテイマー1体をデッキの下に戻すことで、このカードを、戻したテイマーの登場コスト分、支払う登場コストをマイナスして登場させる。",
                "［廢卡區］【主要】將我方1隻馴獸師放回卡組下面，減去放回的馴獸師的登場消耗值，並耗費剩餘登場消耗值使這張卡片登場。",
                "[废弃区]【主要】可将我方场上的1张驯兽师放回到卡组最下方，并将此卡牌以需支付的登场费用中减去放回驯兽师的登场费用登场。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the bottom 3 digivolution cards of 1 of your opponent's Digimon. Then, until the end of their turn, none of their Digimon with no digivolution cards can attack.",
                "【登場時】【進化時】相手のデジモン1体の進化元を下から3枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン全てはアタックできない。",
                "【登場時】【進化時】從下面廢除對方1隻數碼寶貝的進化元卡3張。之後，在對方回合結束前，對方未持有進化元的數碼寶貝全數無法攻擊。",
                "【登场时】【进化时】丢弃对方1只数码宝贝最下方的3张进化源。此后，直到对方的回合结束为止，对方所有没有进化源的数码宝贝无法攻击。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_AND_PLAY,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    const TAMER: CardDef = CardDef {
        number: "T-LM6-TAMER",
        name: "Four-cost Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ZERO_TAMER: CardDef = CardDef {
        number: "T-LM6-ZERO",
        play_cost: CardNumber::new(0),
        ..TAMER
    };
    // Synthetic missing-cost Tamer isolates the absent-reference boundary.
    static ABSENT_TAMER: CardDef = CardDef {
        number: "T-LM6-ABSENT",
        play_cost: CardNumber::ABSENT,
        ..TAMER
    };
    static IMMUNE_TAMER: CardDef = CardDef {
        number: "T-LM6-IMMUNE",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::ReturnByEffects)],
            },
        }],
        ..TAMER
    };
    static WARD_TAMER: CardDef = CardDef {
        number: "T-LM6-WARD",
        effects: &[Effect::new(
            When::WouldLeave,
            EffectBox {
                active_at: EffectLocation::Top,
                turn: TurnScope::Always,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Event::WouldLeave { ref iid, .. } = ctx.event else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(if ctx.self_iid.as_ref() == Some(iid) {
                        Outcome::replace(Replace::PreventLeave)
                    } else {
                        Outcome::Nothing
                    })
                },
            },
        )],
        ..TAMER
    };
    const LOW: CardDef = CardDef {
        number: "T-LM6-LOW",
        name: "Low",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        properties: &[Property::Rush],
        ..CardDef::EMPTY
    };
    static SOURCE_A: CardDef = CardDef {
        number: "T-LM6-A",
        ..LOW
    };
    static SOURCE_B: CardDef = CardDef {
        number: "T-LM6-B",
        ..LOW
    };
    static SOURCE_C: CardDef = CardDef {
        number: "T-LM6-C",
        ..LOW
    };
    static CHAMPION: CardDef = CardDef {
        number: "T-LM6-CHAMPION",
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..LOW
    };
    const HOST: CardDef = CardDef {
        number: "T-LM6-HOST",
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..LOW
    };
    static PURPLE_HOST: CardDef = CardDef {
        number: "T-LM6-PURPLE-HOST",
        colors: &[Color::Purple],
        ..HOST
    };
    static RED_HOST: CardDef = CardDef {
        number: "T-LM6-RED-HOST",
        colors: &[Color::Red],
        ..HOST
    };
    static IMMUNE_DIGIMON: CardDef = CardDef {
        number: "T-LM6-IMMUNE-DIGIMON",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..LOW
    };
    static REMOVE: CardDef = CardDef {
        number: "T-LM6-REMOVE",
        name: "Remove opponent",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        color_waiver: Some(|_| true),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    Simultaneous::Delete {
                        targets: ctx.all_digimons(Filter::opponent_digimon()),
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    static STRIP: CardDef = CardDef {
        number: "T-LM6-STRIP",
        name: "Strip own sources",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        color_waiver: Some(|_| true),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .map(|iid| Op::TrashBottomDigivolution {
                            iid,
                            count: Declared::Fixed(3),
                        })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &TAMER,
            &ZERO_TAMER,
            &ABSENT_TAMER,
            &IMMUNE_TAMER,
            &WARD_TAMER,
            &LOW,
            &SOURCE_A,
            &SOURCE_B,
            &SOURCE_C,
            &CHAMPION,
            &HOST,
            &PURPLE_HOST,
            &RED_HOST,
            &IMMUNE_DIGIMON,
            &REMOVE,
            &STRIP,
            &crate::cards::card_bt8_071::CARD,
        ])
    }
    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.ensure_next_iid(100);
        for player in &mut game.players {
            player.deck = vec![LOW.number.into(); 20];
            player.security = vec![TAMER.number.into(); 5];
        }
        game
    }
    fn resume<'r>(engine: &mut Engine<'r>, reg: &'r Registry, answer: Answer) -> StepResult {
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), reg);
        engine.resume(answer)
    }
    fn finish<'r>(engine: &mut Engine<'r>, reg: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let kind = &engine.decision().unwrap().kind;
            let answer = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                let raw = match kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseDigimon {
                        options,
                        min,
                        max,
                        allow_none,
                    } => Answer::Iids(
                        options
                            .iter()
                            .take(if !accept && (*min == 0 || *allow_none) {
                                0
                            } else {
                                usize::from((*min).max(1).min(*max))
                            })
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(accept),
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    other => panic!("unexpected decision: {other:?}"),
                };
                kind.selected_answer(raw)
            };
            step = resume(engine, reg, answer);
        }
        panic!("decision did not finish");
    }
    fn act<'r>(engine: &mut Engine<'r>, reg: &'r Registry, action: Action, accept: bool) {
        assert!(
            crate::legal_actions(engine.committed(), reg)
                .unwrap()
                .contains(&action),
            "illegal action: {action:?}"
        );
        let step = engine.act(action);
        finish(engine, reg, step, accept);
    }
    fn locked(engine: &Engine<'_>, reg: &Registry, iid: crate::Iid) -> bool {
        crate::restriction_active(engine.committed(), reg, iid, Restriction::Attack)
    }
    fn can_attack(engine: &Engine<'_>, reg: &Registry, iid: crate::Iid) -> bool {
        crate::legal_actions(engine.committed(), reg)
            .unwrap()
            .contains(&Action::Attack {
                attacker: iid,
                target: crate::AttackTargetData::Player,
            })
    }

    #[test]
    fn trash_main_returns_the_chosen_tamer_and_plays_only_the_activating_physical_copy() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![TAMER.number.into()]));
        g.players[0].trash = vec![CARD.number.into(), CARD.number.into()];
        let mut engine = Engine::new(g, &reg);
        let before = serde_json::to_value(engine.committed()).unwrap();
        let untouched = before["players"][0]["trash"][0].clone();
        let source_cid = before["players"][0]["trash"][1]["identity"]["cid"]
            .as_u64()
            .unwrap();
        let tamer_cid = before["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"]
            .as_u64()
            .unwrap();
        assert_ne!(source_cid, untouched["identity"]["cid"].as_u64().unwrap());
        act(
            &mut engine,
            &reg,
            Action::ActivateTrashMain {
                player: 0,
                trash_idx: 1,
            },
            true,
        );
        assert_eq!(engine.committed().memory, 3);
        let after = serde_json::to_value(engine.committed()).unwrap();
        assert_eq!(after["players"][0]["trash"][0], untouched);
        assert_eq!(
            after["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"].as_u64(),
            Some(source_cid)
        );
        assert_eq!(
            after["players"][0]["deck"][0]["identity"]["cid"].as_u64(),
            Some(tamer_cid)
        );
        assert_eq!(engine.committed().players[0].battle.len(), 1);
    }
    #[test]
    fn zero_and_absent_tamer_costs_both_play_at_full_price_without_changing_missing_semantics() {
        let reg = registry();
        assert!(ZERO_TAMER.play_cost.equal_to(0));
        assert!(!ABSENT_TAMER.play_cost.exists());
        for tamer in [&ZERO_TAMER, &ABSENT_TAMER] {
            let mut g = game();
            g.players[0]
                .battle
                .push(Instance::new(1, vec![tamer.number.into()]));
            g.players[0].trash.push(CARD.number.into());
            let mut engine = Engine::new(g, &reg);
            act(
                &mut engine,
                &reg,
                Action::ActivateTrashMain {
                    player: 0,
                    trash_idx: 0,
                },
                true,
            );
            assert_eq!(engine.committed().memory, -1);
            assert!(engine.committed().players[0].trash.is_empty());
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
        }
    }
    #[test]
    fn current_departing_tamer_cost_is_frozen_before_its_field_buff_disappears() {
        let reg = registry();
        let mut g = game();
        let mut tamer = Instance::new(1, vec![TAMER.number.into()]);
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(2),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].trash.push(CARD.number.into());
        let mut engine = Engine::new(g, &reg);
        act(
            &mut engine,
            &reg,
            Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0,
            },
            true,
        );
        assert_eq!(
            engine.committed().memory,
            5,
            "11 minus departing cost 6, rather than printed cost 4"
        );
        assert_eq!(
            engine.committed().players[0]
                .deck
                .first()
                .map(|c| c.as_str()),
            Some(TAMER.number)
        );
    }
    #[test]
    fn psychemon_blocks_the_discount_but_not_the_return_or_full_price_play() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![TAMER.number.into()]));
        g.players[1]
            .battle
            .push(Instance::new(2, vec!["BT8-071".into()]));
        g.players[0].trash.push(CARD.number.into());
        let mut engine = Engine::new(g, &reg);
        act(
            &mut engine,
            &reg,
            Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0,
            },
            true,
        );
        assert_eq!(engine.committed().memory, -1);
        assert!(engine.committed().players[0].trash.is_empty());
        assert_eq!(
            engine.committed().players[0]
                .deck
                .first()
                .map(|c| c.as_str()),
            Some(TAMER.number)
        );
        assert!(locked(&engine, &reg, 2));
    }
    #[test]
    fn a_trash_play_lock_keeps_the_paid_return_but_charges_nothing_and_does_not_trigger_on_play() {
        let reg = registry();
        let mut g = game();
        g.cant_play_from_trash_by_effect = Some(0);
        g.players[0]
            .battle
            .push(Instance::new(1, vec![TAMER.number.into()]));
        g.players[0].trash.push(CARD.number.into());
        g.players[1].battle.push(Instance::new(
            2,
            vec![SOURCE_A.number.into(), LOW.number.into()],
        ));
        g.players[1]
            .battle
            .push(Instance::new(3, vec![LOW.number.into()]));
        let mut engine = Engine::new(g, &reg);
        let before = engine.committed().players[0].trash.clone();
        act(
            &mut engine,
            &reg,
            Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0,
            },
            true,
        );
        assert_eq!(engine.committed().memory, 10);
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(
            engine.committed().players[0]
                .deck
                .first()
                .map(|c| c.as_str()),
            Some(TAMER.number)
        );
        assert_eq!(engine.committed().players[0].trash, before);
        assert_eq!(engine.committed().players[1].battle[0].stack().len(), 2);
        assert!(!locked(&engine, &reg, 3));
    }

    #[test]
    fn declining_the_return_keeps_the_board_trash_and_memory() {
        let reg = registry();
        let mut g = game();
        g.players[0].trash.push(CARD.number.into());
        g.players[0]
            .battle
            .push(Instance::new(1, vec![TAMER.number.into()]));
        let mut engine = Engine::new(g, &reg);
        let before = engine.committed().clone();
        act(
            &mut engine,
            &reg,
            Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0,
            },
            false,
        );
        assert_eq!(engine.committed().memory, before.memory);
        assert_eq!(engine.committed().players[0].trash, before.players[0].trash);
        assert_eq!(engine.committed().players[0].deck, before.players[0].deck);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            before.players[0].battle[0].stack()
        );
    }
    #[test]
    fn a_prevented_return_does_not_play_or_charge_memory() {
        let reg = registry();
        let mut g = game();
        g.players[0].trash.push(CARD.number.into());
        g.players[0]
            .battle
            .push(Instance::new(1, vec![WARD_TAMER.number.into()]));
        let mut engine = Engine::new(g, &reg);
        act(
            &mut engine,
            &reg,
            Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0,
            },
            true,
        );
        assert_eq!(engine.committed().memory, 10);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(WARD_TAMER.number)
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
    }
    #[test]
    fn return_immune_tamer_is_not_offered_as_a_payable_target() {
        let reg = registry();
        let mut g = game();
        g.players[0].trash.push(CARD.number.into());
        g.players[0].battle = vec![
            Instance::new(1, vec![IMMUNE_TAMER.number.into()]),
            Instance::new(2, vec![TAMER.number.into()]),
        ];
        let mut engine = Engine::new(g, &reg);
        let action = Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        };
        assert!(
            crate::legal_actions(engine.committed(), &reg)
                .unwrap()
                .contains(&action)
        );
        let step = engine.act(action);
        assert_eq!(step, StepResult::AwaitDecision);
        match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &[2]),
            other => panic!("unexpected decision: {other:?}"),
        }
        finish(&mut engine, &reg, step, true);
        assert_eq!(engine.committed().memory, 3);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
    }
    #[test]
    fn on_play_trashes_the_bottom_three_or_all_if_fewer_and_locks_only_sourceless_digimon() {
        let reg = registry();
        for count in [0usize, 2, 3, 4] {
            let mut g = game();
            g.players[0].hand.push(CARD.number.into());
            let sources = [
                SOURCE_A.number,
                SOURCE_B.number,
                SOURCE_C.number,
                LOW.number,
            ];
            let mut stack: Vec<String> = sources[..count].iter().map(|n| (*n).into()).collect();
            stack.push(HOST.number.into());
            g.players[1].battle.push(Instance::new(2, stack));
            g.players[1]
                .battle
                .push(Instance::new(3, vec![LOW.number.into()]));
            let mut engine = Engine::new(g, &reg);
            act(
                &mut engine,
                &reg,
                Action::PlayFromHand { player: 0, idx: 0 },
                true,
            );
            assert_eq!(
                engine.committed().players[1].battle[0].stack().len(),
                1 + count.saturating_sub(3)
            );
            let actual: Vec<_> = engine.committed().players[1]
                .trash
                .iter()
                .map(|c| c.as_str())
                .collect();
            assert_eq!(actual, sources[..count.min(3)]);
            assert_eq!(locked(&engine, &reg, 2), count <= 3);
            assert!(locked(&engine, &reg, 3));
            assert!(!locked(&engine, &reg, 100));
        }
    }
    #[test]
    fn digivolving_registers_the_same_bottom_trash_and_lock_effect() {
        let reg = registry();
        for host in [&HOST, &PURPLE_HOST] {
            let mut g = game();
            g.players[0].hand.push(CARD.number.into());
            g.players[0]
                .battle
                .push(Instance::new(1, vec![host.number.into()]));
            g.players[1].battle.push(Instance::new(
                2,
                vec![SOURCE_A.number.into(), LOW.number.into()],
            ));
            let mut engine = Engine::new(g, &reg);
            act(
                &mut engine,
                &reg,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                true,
            );
            assert_eq!(engine.committed().memory, 7);
            assert!(locked(&engine, &reg, 2));
            assert_eq!(engine.committed().players[1].battle[0].stack().len(), 1);
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
        }
    }
    #[test]
    fn neither_blue_nor_purple_level_five_is_not_a_legal_evolution_source() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand.push(CARD.number.into());
        g.players[0]
            .battle
            .push(Instance::new(1, vec![RED_HOST.number.into()]));
        let engine = Engine::new(g, &reg);
        assert!(
            !crate::legal_actions(engine.committed(), &reg)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
    }
    #[test]
    fn empty_initial_field_still_locks_later_arrivals_after_cthyllamon_leaves_until_expiry() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand.push(CARD.number.into());
        g.players[1].hand = vec![REMOVE.number.into(), LOW.number.into()];
        let mut engine = Engine::new(g, &reg);
        act(
            &mut engine,
            &reg,
            Action::PlayFromHand { player: 0, idx: 0 },
            true,
        );
        assert_eq!(engine.committed().turn, 1);
        act(
            &mut engine,
            &reg,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            true,
        );
        assert!(engine.committed().players[0].battle.is_empty());
        act(
            &mut engine,
            &reg,
            Action::PlayFromHand { player: 1, idx: 0 },
            true,
        );
        let iid = engine.committed().players[1].battle[0].iid;
        assert!(locked(&engine, &reg, iid));
        assert!(!can_attack(&engine, &reg, iid));
        act(&mut engine, &reg, Action::Pass, true);
        assert!(!locked(&engine, &reg, iid));
        act(&mut engine, &reg, Action::Pass, true);
        assert!(can_attack(&engine, &reg, iid));
    }
    #[test]
    fn q3996_gaining_sources_enables_attack_and_losing_them_reactivates_the_same_lock() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand.push(CARD.number.into());
        g.players[1]
            .battle
            .push(Instance::new(2, vec![LOW.number.into()]));
        g.players[1].hand = vec![CHAMPION.number.into(), STRIP.number.into()];
        let mut engine = Engine::new(g, &reg);
        act(
            &mut engine,
            &reg,
            Action::PlayFromHand { player: 0, idx: 0 },
            true,
        );
        assert!(locked(&engine, &reg, 2));
        assert!(!can_attack(&engine, &reg, 2));
        act(
            &mut engine,
            &reg,
            Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 2,
            },
            true,
        );
        assert!(!locked(&engine, &reg, 2));
        assert!(can_attack(&engine, &reg, 2));
        act(
            &mut engine,
            &reg,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            true,
        );
        assert!(locked(&engine, &reg, 2));
        assert!(!can_attack(&engine, &reg, 2));
    }
    #[test]
    fn digimon_immunity_blocks_both_source_trashing_and_attack_restriction() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand.push(CARD.number.into());
        g.players[1].battle = vec![
            Instance::new(
                2,
                vec![SOURCE_A.number.into(), IMMUNE_DIGIMON.number.into()],
            ),
            Instance::new(3, vec![IMMUNE_DIGIMON.number.into()]),
        ];
        let mut engine = Engine::new(g, &reg);
        act(
            &mut engine,
            &reg,
            Action::PlayFromHand { player: 0, idx: 0 },
            true,
        );
        assert_eq!(engine.committed().players[1].battle[0].stack().len(), 2);
        assert!(!locked(&engine, &reg, 2));
        assert!(!locked(&engine, &reg, 3));
        assert!(can_attack(&engine, &reg, 3));
    }
}
