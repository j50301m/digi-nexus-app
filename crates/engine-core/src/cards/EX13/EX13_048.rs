//! EX13-048 Kotemon / コテモン — digimon; black; Lv.3; DP 2000; play cost 3.
//! Form: Rookie; Attribute: Data; Traits: 爬虫類型.
//! Digivolve: [{"colors": ["black"], "cost": 0, "level": 2}].
//! effect (en): [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Knightmon] in its text and 1 card with [Knightmon] in its name among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your other Digimon with [Knightmon] in its text, it doesn't leave.
//! security_effect (en): none
//! effect (ja): 【登場時】自分のデッキの上から3枚オープンする。その中の「ナイトモン」の記述があるカード1枚と名称に「ナイトモン」を含むカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、「ナイトモン」の記述がある他の自分のデジモン1体を消滅させることで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「騎士獸」的卡片和1張名稱包含「騎士獸」的卡片加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅我方1隻其他有記載「騎士獸」的數碼寶貝，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“骑士兽”的卡牌和1张名称中包含“骑士兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方另1只记述有“骑士兽”的数码宝贝，并使此数码宝贝不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7369.
use crate::card_query::catalog::ex13_048 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_048::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |c| query::TEXT.matches(c));
            let second = revealed_offsets_where(&cards, |c| query::NAME.matches(c));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &cards,
                vec![
                    RevealRoleSpec {
                        label: FIRST.clone(),
                        groups: vec![RevealGroup::selection(
                            &FIRST,
                            joint_first_role_cands(&first, &second),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: SECOND.clone(),
                        groups: vec![RevealGroup::selection(&SECOND, second, (1, 1))],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut chosen = sets.into_iter().flatten().collect::<Vec<_>>();
            chosen.sort_unstable();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
static PREVENT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me&&m.by_player!=Some(ctx.controller))))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().exclude(ctx.self_iid.clone()))
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .is_some_and(|d| query::KNIGHT_TEXT.matches(&d))
                    })
                    .collect()
            },
            read: None,
            prompt: &FEE,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-048",
    name: "コテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::REPTILE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Knightmon] in its text and 1 card with [Knightmon] in its name among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ナイトモン」の記述があるカード1枚と名称に「ナイトモン」を含むカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「騎士獸」的卡片和1張名稱包含「騎士獸」的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“骑士兽”的卡牌和1张名称中包含“骑士兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your other Digimon with [Knightmon] in its text, it doesn't leave.",
                "【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、「ナイトモン」の記述がある他の自分のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅我方1隻其他有記載「騎士獸」的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方另1只记述有“骑士兽”的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static HOST: CardDef = body("T541-SUKA-HOST", "Host", 6);
    static VICTIM: CardDef = body("T541-SUKA-VICTIM", "ダークナイトモン", 4);
    static WRONG: CardDef = body("T541-SUKA-WRONG", "Other", 4);
    static IMMUNE: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::DeletionByEffects)],
            },
        }],
        ..body("T541-SUKA-IMMUNE", "ダークナイトモン", 4)
    };
    static DRIVER: CardDef = CardDef {
        number: "T541-SUKA-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::any_digimon().min_level(6))
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::ReturnToHand { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_non_own_leave_can_pay_only_another_own_knight_text_digimon() {
        let registry = Registry::new(vec![
            &CARD, &HOST, &VICTIM, &WRONG, &IMMUNE, &DRIVER, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for other_side in [false, true] {
                    for target in [&VICTIM, &WRONG, &IMMUNE] {
                        for accept in [false, true] {
                            let actor = if opponent { 1 - seat } else { seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                vec![CARD.number.into(), HOST.number.into()],
                            )];
                            let owner = if other_side { 1 - seat } else { seat };
                            game.players[owner]
                                .battle
                                .push(Instance::new(2, vec![target.number.into()]));
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![DRIVER.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let kept =
                                opponent && !other_side && target.number == VICTIM.number && accept;
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 1),
                                kept,
                                "seat={seat} opponent={opponent} other_side={other_side} target={} accept={accept}; events={:?}",
                                target.number,
                                engine.completed_steps()
                            );
                            assert_eq!(
                                engine.committed().players[owner]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 2),
                                !kept
                            );
                        }
                    }
                }
            }
        }
    }

    static FIRST_ONLY: CardDef = CardDef {
        number: "BT18-058",
        name: "コテモン",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static SECOND_ONLY: CardDef = CardDef {
        ..body("T541-REVEAL-SECOND", "ナイトモン", 3)
    };
    static BOTH: CardDef = CardDef {
        ..body("T541-REVEAL-BOTH", "ナイトモン", 3)
    };
    #[test]
    fn a_real_reveal_fills_both_printed_roles_without_reusing_a_physical_card() {
        let registry = Registry::new(vec![&CARD, &FIRST_ONLY, &SECOND_ONLY, &BOTH, &FILL, &SEC]);
        let cases = [
            ([&FIRST_ONLY, &SECOND_ONLY, &FILL], 2),
            ([&BOTH, &FIRST_ONLY, &FILL], 2),
            ([&BOTH, &FILL, &FILL], 1),
            ([&FILL, &FILL, &FILL], 0),
        ];
        for seat in 0..2 {
            for (cards, count) in cases {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[seat].deck =
                    cards.into_iter().rev().map(|c| c.number.into()).collect();
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert_eq!(engine.committed().players[seat].hand.len(), count);
                assert_eq!(engine.committed().players[seat].deck.len(), 3 - count);
            }
        }
    }
}
