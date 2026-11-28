//! BT22-101 Kyoko Kuremi（暮海杏子） — Tamer / Black·Yellow / play cost 5 / [CS].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When any of your level 4 or higher [CS] trait Digimon are deleted, by suspending this
//!     Tamer, return 1 [CS] trait Digimon card from your trash to the hand.
//!   [Your Turn] [Once Per Turn] When this Tamer unsuspends, if you don't have [Alphamon], this Tamer
//!     may digivolve into [Alphamon] in the hand with the digivolution cost reduced by 2.
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4976 the [Your Turn] digivolve must MEET [Alphamon]'s digivolution requirements (its
//!   "[Kyoko Kuremi]: Cost 5 / while ≤3 security" line).
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::bt22_101 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_101::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt22_101::RETURN_GATE;
use crate::decision::prompt::catalog::bt22_101::RETURN_PICK;

use crate::decision::prompt::catalog::bt22_101::DIGIVOLVE_PICK;

/// `[Start of Your Turn]`: if memory ≤2, set it to 3.
fn start_of_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// A [CS]-trait Digimon CARD (the trash-return predicate).
fn cs_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt22_101::TRAIT_EXACT_CS.matches(&d)
}

/// `[All Turns]` `When::OnAnyDeletion`: when a Lv4+ [CS] Digimon of yours is deleted, by suspending
/// this Tamer, return 1 [CS] Digimon card from your trash to the hand.
/// The [CS] Digimon cards in the controller's trash, with their trash indices.
fn cs_return_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(cs_digimon_card))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

const ON_CS_DELETED_RETURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.as_ref().is_some_and(|f| {
                    f.is_digimon
                        && f.level().matches(|l| l >= 4)
                        && f.matches_trait(&query::TRAIT_EXACT_CS)
                })
        }) {
            return false;
        }
        // §15-7-2: the "by suspending this Tamer" cost is payable only if it is unsuspended and able.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether the trash holds a [CS] Digimon to return is the benefit's business — it is
        // read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let cands = cs_return_candidates(ctx);
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(idx, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
                .first()
                .and_then(|&j| cands.get(j))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: ctx.controller,
                zone: CardZone::Trash,
                indices: vec![idx],
            }]))
        }),
    }),
};

/// N4 `[Your Turn][Once Per Turn]` `When::WhenUnsuspended` (self): when this Tamer unsuspends, if you
/// don't control [Alphamon], it may digivolve into [Alphamon] in hand for the cost reduced by 2.
fn on_unsuspend_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Tamer unsuspends"
    }
    // "if you don't have [Alphamon]" — no controlled field [Alphamon].
    if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::NAME_EXACT_ALPHAMON)
    }) {
        return Ok(Outcome::Nothing);
    }
    // Q4976 requires this Hand card's actual source condition, not a fixed security forecast.
    let candidates = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 2 },
        |d| d.matches_name(&query::NAME_EXACT_ALPHAMON),
    );
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let options = candidates.iter().map(|(_, card)| card.clone()).collect();
        let Some(&(hand_index, _)) = ctx
            .pick_from_cards_prompt(options, 1, 1, &DIGIVOLVE_PICK)?
            .first()
            .and_then(|&position| candidates.get(position))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt22_101::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-101",
    name: "暮海杏子",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Yellow],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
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
                "[All Turns] When any of your level 4 or higher [CS] trait Digimon are deleted, by suspending this Tamer, return 1 [CS] trait Digimon card from your trash to the hand.",
                "【お互いのターン】特徴に「CS」を持つLv.4以上の自分のデジモンが消滅したとき、このテイマーをレストさせることで、自分のトラッシュから、特徴に「CS」を持つデジモンカード1枚を手札に戻す。",
                "【雙方回合】我方擁有「CS」特徵Lv.4以上的數碼寶貝消滅時，使此馴獸師休息，從我方廢卡區中，將1張擁有「CS」特徵的數碼寶貝卡放回手牌。",
                "【双方的回合】当我方拥有“CS”特征且Lv.4或更高等级的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并从我方的废弃区中，将1张拥有“CS”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Tamer unsuspends, if you don't have [Alphamon], this Tamer may digivolve into [Alphamon] in the hand with the digivolution cost reduced by 2.",
                "【自分のターン】[ターンに1回]このテイマーがアクティブになったとき、自分の「アルファモン」がいないなら、このテイマーを手札の「アルファモン」に支払う進化コスト-2で進化できる。",
                "【我方回合】［每回合1次］此馴獸師為活動狀態時，若場上不存在我方的「阿爾法獸」，此馴獸師可以耗費進化消耗值-2進化成手牌中的「阿爾法獸」。",
                "【我方的回合】[每回合1次]当此驯兽师转换为活跃状态时，若我方的场上不存在“阿尔法兽”，则可以将此驯兽师以需支付的进化费用-2进化成手牌中的“阿尔法兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_set_memory(ctx),
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_CS_DELETED_RETURN_STAGES,
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_unsuspend_digivolve(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_063::CARD as ALPHAMON;

    // A Lv4+ [CS] Digimon whose deletion drives the return box (also a valid trash-return target).
    static CS4: CardDef = CardDef {
        number: "T-CS4",
        name: "Cs4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::CS],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        ctx.self_iid
                            .clone()
                            .clone()
                            .into_iter()
                            .map(|iid| crate::OpData::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data() {
        assert!(test_base_traits(&CARD).any(|t| t == "CS"));
        assert_eq!(CARD.play_cost, 5);
    }

    // [All Turns]: when a Lv4+ [CS] Digimon is deleted, suspend Kyoko to return a [CS] Digimon from trash.
    #[test]
    fn returns_cs_from_trash_on_cs_deleted() {
        let reg = Registry::new(vec![&CARD, &CS4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-101"], false)); // Kyoko (unsuspended)
        g.players[0].battle.push(inst(2, &["T-CS4"], false)); // a Lv4 [CS] that self-deletes
        g.players[0].trash = vec!["T-CS4".into()]; // a [CS] Digimon in the trash to return
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Kyoko paid the suspend cost"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CS4"),
            "a [CS] Digimon returned from trash to hand"
        );
    }

    // §15-7-5: with an empty trash there is nothing to return, but the suspend is still offered —
    // suspending this Tamer is itself worth doing. The trigger is a §4-21 TOKEN, so its own
    // deletion leaves the GAME and does not stock the trash it is about to be read from.
    #[test]
    fn the_return_gate_is_offered_with_an_empty_trash() {
        static CS4_TOKEN: CardDef = CardDef {
            number: "T-CS4T",
            name: "Cs4tokenmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(0),
            traits: &[crate::TypeTrait::CS],
            token: true,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(
                            ctx.self_iid
                                .clone()
                                .clone()
                                .into_iter()
                                .map(|iid| crate::OpData::Delete { iid })
                                .collect(),
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CS4, &CS4_TOKEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-101"], false));
        g.players[0].battle.push(inst(2, &["T-CS4T"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&RETURN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to return");
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "§4-21: the token left the game, so the benefit really had nothing to read"
        );
        assert!(c.players[0].hand.is_empty(), "and nothing came back");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Kyoko suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // N4 [Your Turn]: passing to your turn unsuspends Kyoko → she digivolves into [Alphamon] (−2).
    #[test]
    fn unsuspend_digivolves_into_alphamon() {
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &LV5]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; passing runs p0's unsuspend phase
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -1; // p1 side, so p1's turn doesn't auto-end before the Pass
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-101"], true)); // Kyoko SUSPENDED
        g.players[0].hand = vec!["BT22-063".into()]; // Alphamon in hand
        g.players[0].deck = vec!["T-L5".into(); 5]; // §8-1-3 draw
        g.players[0].security = vec!["T-L5".into(); 3]; // ≤3 → the [Kyoko Kuremi] line is available
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end p1's turn → p0's unsuspend unsuspends Kyoko
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&DIGIVOLVE_GATE)))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("BT22-063"),
            "Kyoko unsuspended and digivolved into Alphamon"
        );
    }

    #[test]
    fn unsuspend_initial_pool_uses_actual_alphamon_line_payment_and_hand_slot() {
        static EXPENSIVE: CardDef = CardDef {
            number: "T-BT22-ALPHAMON14",
            name: "アルファモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            conditional_digivolve_from: &[ConditionalDigivolveFrom {
                kind: DigivolveLineKind::Condition,
                from_name: Some("暮海杏子"),
                from_name_contains: None,
                from_pred: None,
                cost: 14,
                condition: |_| true,
            }],
            ..CardDef::EMPTY
        };
        static DRIVER: CardDef = CardDef {
            number: "T-BT22-UNSUSPEND",
            name: "Unsuspend driver",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &EXPENSIVE, &DRIVER, &LV5]);
        for security_count in [3, 4] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 0;
            g.next_iid = 20;
            g.players[0].battle = vec![
                inst(1, &[CARD.number], true),
                inst(2, &[DRIVER.number], false),
            ];
            g.players[0].hand = vec![EXPENSIVE.number.into(), ALPHAMON.number.into()];
            g.players[0].security = vec![LV5.number.into(); security_count];
            g.players[0].deck = vec![LV5.number.into(); 5];
            g.players[1].deck = vec![LV5.number.into(); 5];
            let mut e = Engine::new(g, &reg);
            let step = e.act(Action::ActivateMain { iid: 2 });
            if security_count == 4 {
                assert_eq!(step, StepResult::Idle);
                assert!(!e.committed().players[0].battle[0].suspended);
                assert_eq!(
                    e.committed().players[0].hand,
                    [EXPENSIVE.number, ALPHAMON.number]
                );
                assert_eq!(e.committed().memory, 0);
                continue;
            }
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(
                e.decision().unwrap().prompt.processing_label.as_ref().or(e
                    .decision()
                    .unwrap()
                    .prompt
                    .label
                    .as_ref()),
                Some(DIGIVOLVE_GATE.text())
            );
            assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
            let mut declined = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                declined.answer_choice(Answer::Bool(false)),
                StepResult::Idle
            );
            assert!(!declined.committed().players[0].battle[0].suspended);
            assert_eq!(
                declined.committed().players[0].battle[0].stack(),
                &[CARD.number]
            );
            assert_eq!(
                declined.committed().players[0].hand,
                [EXPENSIVE.number, ALPHAMON.number]
            );
            assert_eq!(declined.committed().memory, 0);
            assert_eq!(declined.committed().next_digivolve_discount, 0);
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(DIGIVOLVE_PICK.text())
            );
            let DecisionKind::ChooseCards { options, .. } =
                e.decision().unwrap().kind.selection_kind()
            else {
                panic!("expected payable Alphamon Hand pick");
            };
            assert_eq!(options, &vec![ALPHAMON.number.to_string()]);
            let mut restored = Engine::restore(e.snapshot(), &reg);
            for engine in [&mut e, &mut restored] {
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![0])),
                    StepResult::Idle
                );
                assert_eq!(
                    engine.committed().players[0].battle[0].stack(),
                    &[CARD.number, ALPHAMON.number]
                );
                assert_eq!(
                    engine.committed().players[0]
                        .hand
                        .first()
                        .map(|card| card.as_str()),
                    Some(EXPENSIVE.number)
                );
                assert_eq!(engine.committed().memory, -3);
                assert_eq!(engine.committed().next_digivolve_discount, 0);
            }
            assert_eq!(
                serde_json::to_value(e.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
        }
    }

    // [Start of Your Turn] (effect index 0) with low memory: set to 3.
    #[test]
    fn start_of_turn_sets_memory_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-101"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3);
    }

    // [Security] (effect index 3): a checked Kyoko is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-L5"], false)); // attacker
        g.players[0].security = vec!["BT22-101".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-101".to_string()]),
            "Kyoko entered the field as a Tamer from security"
        );
    }
}
