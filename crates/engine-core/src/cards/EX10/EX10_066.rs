//! EX10-066 Akihiro Kurata（倉田明宏） — Tamer / Purple / play cost 4.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [End of Your Turn] If you have 6 or fewer cards in your hand, by placing this Tamer as the bottom
//!     digivolution card of any of your Digimon with [Belphemon] in their names, that Digimon may
//!     digivolve into a Digimon card with [Belphemon] in its name in the trash without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.

use crate::card_query::catalog::ex10_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_066::HOST_PICK;
use crate::decision::prompt::catalog::ex10_066::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_066::TARGET_PICK;

/// A Digimon card whose name contains [Belphemon].
fn belphemon_name(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// Trash [Belphemon]-name Digimon targets (the free digivolve destination), with trash indices.
fn belphemon_trash_targets(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex10_066::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &belphemon_name,
    )
    .into_iter()
    .filter_map(|index| {
        ctx.game
            .trash(ctx.controller)
            .get(index)
            .cloned()
            .map(|card| (index, card))
    })
    .collect()
}

/// effect[1] `[End of Your Turn]`: with ≤6 hand cards, place this Tamer as a [Belphemon] host's bottom
/// dv card and digivolve that host into a trash [Belphemon]-name Digimon for free.
static END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller && ctx.game.hand_len(ctx.controller) <= 6,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
            accept: |d| d.matches_name(&query::NAME_CONTAINS_1),
            prompt: &HOST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let p = ctx.controller;
            let Some(host) = input.paid().and_then(|p| p.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            // §15-7-2 / §15-8-3-7: the trash is read, and chosen from, on the post-cost board.
            let targets = belphemon_trash_targets(ctx, host.clone());
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = targets.iter().map(|(_, c)| c.clone()).collect();
            let Some((trash_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &TARGET_PICK)?
                .first()
                .and_then(|&j| targets.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                // "that Digimon may digivolve into a [Belphemon]-name in the trash WITHOUT paying the cost".
                Op::EffectDigivolveFromTrash {
                    controller: p,
                    target: host,
                    trash_index,
                    payment: Payment::WithoutPaying,
                    requirements: crate::effect_evolution::catalog::ex10_066::RESPECT.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-066",
    name: "倉田明宏",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If you have 6 or fewer cards in your hand, by placing this Tamer as the bottom digivolution card of any of your Digimon with [Belphemon] in their names, that Digimon may digivolve into a Digimon card with [Belphemon] in its name in the trash without paying the cost.",
                "【自分のターン終了時】自分の手札が6枚以下なら、このテイマーを名称に「ベルフェモン」を含む自分のデジモンの進化元の下に置くことで、そのデジモンをトラッシュの名称に「ベルフェモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【我方回合結束時】若我方手牌6張以下時，將此馴獸師放置在我方名稱含有「貝爾菲獸」的數碼寶貝的進化元下面，該數碼寶貝不需耗費消耗值即可進化成廢卡區中名稱包含「貝爾菲獸」的數碼寶貝卡。",
                "【我方的回合结束时】若我方持有的手牌不多于6张，则可将此驯兽师置于我方名称中包含“贝尔菲兽”的数码宝贝进化源最下方，并可以不支付费用将该数码宝贝进化成废弃区中的名称中包含“贝尔菲兽”的数码宝贝卡牌。",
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
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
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

    // A [Belphemon]-name host Digimon on the field.
    static BELPH_HOST: CardDef = CardDef {
        number: "T-BELH",
        name: "ベルフェモン：スリープモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A [Belphemon]-name Digimon in the trash (the free digivolve target).
    static BELPH_RAGE: CardDef = CardDef {
        number: "T-BELR",
        name: "ベルフェモン：レイジモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            name_exact: Some("ベルフェモン：スリープモード"),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-[Belphemon] Digimon (never a host or target).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.play_cost, 4);
        assert_eq!(CARD.colors, &[Color::Purple]);
        assert_eq!(CARD.effects.len(), 3);
        assert!(
            CARD.effects
                .iter()
                .any(|e| matches!(e.when, When::EndOfTurn))
        );
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["EX10-066"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // box #1 [End of Your Turn] (real drive): ending your turn buries this Tamer under the
    // [Belphemon] host, which then digivolves into the trash [Belphemon] for free.
    #[test]
    fn end_of_turn_real_places_tamer_and_digivolves_free() {
        let reg = Registry::new(vec![&CARD, &BELPH_HOST, &BELPH_RAGE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main; // advancing out of Main ends your turn
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-066"])); // the Tamer (the placed source)
        g.players[0].battle.push(stack_of(2, &["T-BELH"])); // a [Belphemon] host
        g.players[0].trash = vec!["T-BELR".into()]; // a [Belphemon] in trash (idx 0)
        g.players[0].deck = vec!["T-FOE".into(); 3];
        g.players[1].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer left the field (it became a digivolution card)"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Belphemon] host");
        assert_eq!(
            host.stack(),
            vec![
                "EX10-066".to_string(),
                "T-BELH".to_string(),
                "T-BELR".to_string()
            ],
            "the Tamer sits at the BOTTOM and the trash [Belphemon] became the new top"
        );
        assert!(c.players[0].trash.is_empty(), "it left the trash");
    }

    #[test]
    fn real_belphemon_targets_respect_their_evolution_lines_after_payment() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt13_091::CARD,
            &crate::cards::card_bt13_088::CARD,
            &FOE,
        ]);
        for (target, eligible) in [("BT13-088", true), ("BT13-091", false)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 3;
            g.next_iid = 100;
            g.players[0].battle.push(stack_of(1, &["EX10-066"]));
            g.players[0].battle.push(stack_of(2, &["BT13-091"]));
            g.players[0].trash = vec![target.into()];
            g.players[0].deck = vec!["T-FOE".into(); 3];
            g.players[1].deck = vec!["T-FOE".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut offered = false;
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChooseCards { options, .. } => {
                        assert!(eligible, "an incompatible real target must not be offered");
                        assert_eq!(options, vec![target.to_string()]);
                        offered = true;
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(offered, eligible);
            let c = e.committed();
            let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
            let expected = if eligible {
                vec!["EX10-066", "BT13-091", target]
            } else {
                vec!["EX10-066", "BT13-091"]
            };
            assert_eq!(host.stack(), expected);
            assert_eq!(c.players[0].trash.len(), usize::from(!eligible));
            assert_eq!(
                c.memory, 3,
                "placing the Tamer and free evolution pay no memory"
            );
        }
    }

    #[test]
    fn paid_place_stays_under_when_the_free_digivolve_is_declined() {
        let reg = Registry::new(vec![&CARD, &BELPH_HOST, &BELPH_RAGE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-066"]));
        g.players[0].battle.push(stack_of(2, &["T-BELH"]));
        g.players[0].trash = vec!["T-BELR".into()];
        g.players[0].deck = vec!["T-FOE".into(); 3];
        g.players[1].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(host.stack(), ["EX10-066", "T-BELH"]);
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-BELR".to_string())
        );
        assert_eq!(c.memory, 3, "the declined free digivolve pays no memory");
    }

    // [End of Your Turn] direct body: ≤6 hand + a [Belphemon] host + a [Belphemon] in trash → place
    // this Tamer under the host and digivolve it into the trash [Belphemon] for free. Revert-proof:
    // both the place-under (source=this Tamer) and the free trash-digivolve ops must be emitted.
    #[test]
    fn end_of_turn_places_tamer_and_digivolves_free() {
        let reg = Registry::new(vec![&CARD, &BELPH_HOST, &BELPH_RAGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-066"])); // the Tamer (the placed source)
        g.players[0].battle.push(stack_of(2, &["T-BELH"])); // a [Belphemon] host
        g.players[0].trash = vec!["T-BELR".into()]; // a [Belphemon] in trash (idx 0)
        // hand empty (≤6)
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-066".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::PlaceUnderAsDigivolution { source: 1, host: 2 }
            )),
            "places THIS Tamer under the [Belphemon] host, got {ops:?}"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::EffectDigivolveFromTrash {
                    controller: 0,
                    target: 2,
                    payment: Payment::WithoutPaying,
                    ..
                }
            )),
            "digivolves the host into a trash [Belphemon] for free, got {ops:?}"
        );
    }

    // [End of Your Turn] negative: 7 cards in hand → the whole clause is gated off (revert-proof gate).
    #[test]
    fn end_of_turn_hand_over_six_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BELPH_HOST, &BELPH_RAGE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-066"]));
        g.players[0].battle.push(stack_of(2, &["T-BELH"]));
        g.players[0].trash = vec!["T-BELR".into()];
        g.players[0].hand = vec!["T-PLN".into(); 7]; // 7 cards > 6
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-066".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[1].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [End of Your Turn] negative: no [Belphemon] host → nothing (the Tamer is not placed for no value).
    #[test]
    fn end_of_turn_no_host_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &BELPH_RAGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-066"]));
        g.players[0].battle.push(stack_of(2, &["T-PLN"])); // NOT a [Belphemon]
        g.players[0].trash = vec!["T-BELR".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-066".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[1].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // §15-7-5: no [Belphemon] in the trash to digivolve into, yet the gate is still offered — and
    // saying yes really places this Tamer under the host.
    #[test]
    fn the_place_gate_is_offered_with_no_trash_belphemon() {
        let reg = Registry::new(vec![&CARD, &BELPH_HOST, &BELPH_RAGE, &PLAIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main; // advancing out of Main ends your turn
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-066"]));
        g.players[0].battle.push(stack_of(2, &["T-BELH"]));
        g.players[0].trash = vec!["T-PLN".into()]; // nothing [Belphemon] in the trash
        g.players[0].deck = vec!["T-FOE".into(); 3];
        g.players[1].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLACE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLACE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — the Tamer left the field"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["EX10-066".to_string(), "T-BELH".to_string()]),
            "it is the host's bottom digivolution card, and nothing digivolved on top"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FOE"]));
        g.players[0].security = vec!["EX10-066".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-066")),
            "the Tamer played from security for free"
        );
    }
}
