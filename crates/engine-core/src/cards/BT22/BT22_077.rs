//! BT22-077 Dianamon（ディアナモン） — Digimon / Purple·Blue / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Shaman]/[Olympos XII]/[Night Claw]/[CS].
//! Digivolve: Purple/Blue Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Night Claw]/[Light Fang]/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Iceclad＞ ＜Blocker＞
//!   [When Digivolving] If this Digimon's stack has 2 or more same-level cards, trash any 4
//!     digivolution cards from your opponent's Digimon. Then, return 1 of your opponent's Digimon with
//!     1 or fewer digivolution cards to the bottom of the deck.
//!   [End of Your Turn] [Once Per Turn] 1 of your Digimon may unsuspend.
//! [Inherited]
//!   [End of Your Turn] [Once Per Turn] 1 of your Digimon may unsuspend.
//! [Security] (none)
//! Q&A: Q4941 — "2 or more same-level cards" = 2+ cards sharing a level among ALL stacked cards.
//!   Q4942 — the "Then" (return) processes EVEN IF the "if ≥2 same-level" condition is NOT met.
//!   Q6247 — the inherited box only triggers once this card is ACTUALLY a digivolution card at the
//!   End-of-Your-Turn timing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_077::RETURN_PICK;
use crate::decision::prompt::catalog::bt22_077::TRASH_PICK;
use crate::decision::prompt::catalog::bt22_077::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt22_077::UNSUSPEND_PICK;

/// Whether `iid`'s stack has 2+ cards sharing a level among ALL stacked cards (top included, Q4941).
fn stack_has_two_same_level(ctx: &Ctx, iid: Iid) -> bool {
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// Number of digivolution cards under `iid` (stack height minus the top).
fn dvc_count(ctx: &Ctx, iid: Iid) -> usize {
    ctx.game
        .instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

/// `[When Digivolving]`: (if ≥2 same-level) trash any 4 opponent digivolution cards, then return 1
/// opponent Digimon with ≤1 dvc (post-trash) to the deck bottom.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    if stack_has_two_same_level(ctx, me) {
        // "trash any 4 digivolution cards from your opponent's Digimon" — one pick across them.
        ops = trash_any_n_dv_under_opponent(ctx, 4, &TRASH_PICK)?;
    }
    if ops.is_empty() {
        return_one_source_or_less(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            return_one_source_or_less(ctx)
        }))
    }
}

fn return_one_source_or_less(ctx: &Ctx) -> RunResult {
    // Q4942: this step is independent of the pair condition and actual trash success.
    let mut ops = Vec::new();
    let cands = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| dvc_count(ctx, iid.clone()) <= 1)
        .collect();
    if let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::ReturnToDeckBottom { iid, top: false });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[End of Your Turn][OPT]` (top + inherited): 1 of your Digimon may unsuspend.
fn end_of_turn_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::your_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-077",
    name: "ディアナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Night Claw]/[Light Fang]/[CS]: Cost 3 (OR = 3 lines).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::NIGHT_CLAW,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Iceclad, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon may unsuspend.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン1体をアクティブにできる。",
                "【我方回合結束時】［每回合1次］我方1隻數碼寶貝可置為活動狀態。",
                "【我方的回合结束时】[每回合1次]可以将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon may unsuspend.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン1体をアクティブにできる。",
                "【我方回合結束時】［每回合1次］我方1隻數碼寶貝可置為活動狀態。",
                "【我方的回合结束时】[每回合1次]可以将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If this Digimon's stack has 2 or more same-level cards, trash any 4 digivolution cards from your opponent's Digimon. Then, return 1 of your opponent's Digimon with 1 or fewer digivolution cards to the bottom of the deck.",
                "【進化時】このデジモンにLv.の同じカードが2枚以上重ねられているなら、相手のデジモンの進化元を選んで4枚破棄する。その後、進化元枚数が1枚以下の相手のデジモン1体をデッキの下に戻す。",
                "【進化時】若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，選擇並廢除4張對方數碼寶貝的進化元卡。之後，將對方1隻進化元卡張數在1張以下的數碼寶貝放回卡組下面。",
                "【进化时】若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则选择并丢弃对方数码宝贝的4张进化源。此后，将对方1只进化源张数不多于1张的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_may_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NC5: CardDef = CardDef {
        number: "T-NC5",
        name: "NC5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UN",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn has_iceclad_and_blocker() {
        assert!(CARD.properties.contains(&Property::Iceclad));
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [When Digivolving]: with ≥2 same-level, trash 4 opp dvc, then return an opp Digimon (now ≤1 dvc).
    #[test]
    fn digivolving_trashes_four_and_returns() {
        let reg = Registry::new(vec![&CARD, &NC5, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 60;
        // Source with two Lv.5 under-cards → result stack has ≥2 same-level.
        g.players[0]
            .battle
            .push(inst(1, &["T-NC5", "T-NC5"], false));
        g.players[0].hand = vec!["BT22-077".into()];
        g.players[0].deck = vec!["T-NC5".into(); 3];
        // Opponent Digimon with 4 dvc → trash all 4 → 0 dvc → eligible for the return.
        g.players[1]
            .battle
            .push(inst(20, &["T-UN", "T-UN", "T-UN", "T-UN", "T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // trash the 4 under-cards (positions 0..4 into the pool of 4).
                    let picks: Vec<usize> = (0..options.len().min(4)).collect();
                    e.answer_choice(Answer::Indices(picks))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    assert_eq!(e.game().players[1].battle[0].stack(), vec!["T-OPP"]);
                    assert_eq!(e.game().players[1].trash, vec!["T-UN".to_string(); 4]);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent Digimon returned to deck"
        );
    }

    // [End of Your Turn]: a suspended friendly Digimon may unsuspend.
    #[test]
    fn end_of_turn_unsuspends() {
        let reg = Registry::new(vec![&CARD, &NC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-077"], false));
        g.players[0].battle.push(inst(2, &["T-NC5"], true)); // a suspended friendly Digimon
        let mut e = Engine::new(g, &reg);
        // Pass to reach the end of the turn → [End of Your Turn] fires.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the friendly Digimon unsuspended"
        );
    }

    // Inherited [End of Your Turn] (effect index 2): with Dianamon buried, a suspended friendly
    // Digimon may still unsuspend.
    #[test]
    fn inherited_end_of_turn_unsuspends() {
        let reg = Registry::new(vec![&CARD, &NC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 60;
        // Dianamon buried under a top card — its inherited [End of Your Turn] box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT22-077", "T-NC5"], false));
        g.players[0].battle.push(inst(2, &["T-NC5"], true)); // a suspended friendly Digimon
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the friendly Digimon unsuspended"
        );
    }
    #[test]
    fn failed_trash_and_no_pair_still_use_actual_return_candidates() {
        let reg = Registry::new(vec![&CARD, &NC5, &OPP, &UNDER]);
        for pair in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 10;
            g.next_iid = 60;
            g.players[0].battle.push(inst(
                1,
                if pair {
                    &["T-NC5", "T-NC5"]
                } else {
                    &["T-NC5"]
                },
                false,
            ));
            g.players[0].hand = vec!["BT22-077".into()];
            g.players[0].deck = vec!["T-NC5".into(); 3];
            let mut protected = inst(20, &["T-UN", "T-UN", "T-UN", "T-UN", "T-OPP"], false);
            protected.buffs_mut().push(Buff::rule(
                BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
                crate::DurationData::ThisTurn,
            ));
            g.players[1].battle = vec![protected, inst(21, &["T-OPP"], false)];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_return = false;
            for _ in 0..10 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChooseCards { options, .. } => {
                        assert!(pair);
                        assert_eq!(options.len(), 4);
                        e.answer_choice(Answer::Indices(vec![0, 1, 2, 3]))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        saw_return = true;
                        assert_eq!(d.prompt.label.as_ref(), Some(RETURN_PICK.text()));
                        assert_eq!(options, vec![21]);
                        assert_eq!(e.game().players[1].battle[0].stack().len(), 5);
                        assert!(e.game().players[1].trash.is_empty());
                        e.answer_choice(Answer::Iids(vec![21]))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert!(saw_return);
            assert_eq!(result, StepResult::Idle);
            assert_eq!(e.committed().players[1].battle.len(), 1);
            assert_eq!(e.committed().players[1].battle[0].iid, 20);
            assert_eq!(e.committed().players[1].deck, vec!["T-OPP".to_string()]);
        }
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_top_and_inherited_share_active_recipient_rules()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for inherited in [false, true] {
            for (rested, accept) in [(false, true), (true, true), (true, false)] {
                // Trusted snapshot: Examon's blue Lv.6 line accepts Dianamon when it carries the inherited box.
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.turn_count = 3;
                game.memory = 10;
                game.next_iid = 30;
                game.players[0].deck = vec!["ST1-03".into(); 4];
                game.players[1].deck = vec!["ST1-03".into(); 4];

                let stack = if inherited {
                    vec![CARD.number, "BT13-059"]
                } else {
                    vec![CARD.number]
                };
                game.players[0].battle = vec![
                    state_instance(1, &stack, false),
                    state_instance(2, &["ST1-03"], rested),
                    state_instance(3, &["ST1-03"], true),
                    state_instance(4, &["BT1-089"], true),
                ];
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    state_input(&mut engine, &registry, Ok(Action::Pass)),
                    StepResult::AwaitDecision
                );
                let d = engine.decision().ok_or("Dianamon end-of-turn selection")?;
                let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() else {
                    return Err("own optional selection".into());
                };
                assert_eq!(options, &vec![1, 2, 3]);
                assert_eq!(
                    state_selection_answer(
                        &mut engine,
                        &registry,
                        if accept {
                            Answer::Iids(vec![2])
                        } else {
                            Answer::Optional(None)
                        }
                    )?,
                    StepResult::Idle
                );
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .map(|i| i.suspended),
                    Some(rested && !accept)
                );
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 3)
                        .map(|i| i.suspended),
                    Some(true)
                );
                let step = engine.completed_steps().first().ok_or("completed pass")?;
                assert_eq!(step.events.iter().filter(|event| matches!(event, ClientEvent::EffectActivated { source, inherited_from, .. }
                    if source.card.as_deref() == Some(CARD.number) || inherited_from.as_ref().is_some_and(|donor| donor.card.as_deref() == Some(CARD.number)))).count(), usize::from(accept));
            }
        }
        Ok(())
    }
}
