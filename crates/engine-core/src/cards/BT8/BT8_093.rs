//! BT8-093 Yukio Oikawa（及川悠紀夫） — Purple Tamer, play cost 3.
//! Effect: [All Turns] When one of your Digimon with [Myotismon] in its name is deleted, you may
//!           suspend this Tamer to gain 1 memory.
//!         [End of Opponent's Turn] If this Tamer is suspended, you may delete this Tamer to play 1
//!           [MaloMyotismon] from your trash without paying its memory cost.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::bt8_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_093::DELETE_GATE;
use crate::decision::prompt::catalog::bt8_093::MALO_PICK;
use crate::decision::prompt::catalog::bt8_093::SUSPEND_GATE;

const ON_MYOTISMON_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.matches_name(&query::PRINTED_1))
        }) {
            return false;
        }

        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

/// The trash indices of name-exact [MaloMyotismon] cards (the play candidates).
fn malo_trash_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let p = ctx.controller;
    ctx.game
        .trash(p)
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            ctx.registry
                .get(c)
                .filter(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && crate::card_query::catalog::bt8_093::NAME_EXACT_1.matches(d)
                })
                .map(|_| (i, c.clone()))
        })
        .collect()
}

static END_OF_OPPONENT_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        if !is_suspended(ctx.game, me) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the trash is read after the cost was paid — this Tamer is in it now.
            let cands = malo_trash_candidates(ctx);
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((trash_idx, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 1, 1, &MALO_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Trash,
                index: trash_idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT8-093",
    name: "及川悠紀夫",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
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
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent's Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent's Turn] If this Tamer is suspended, you may delete this Tamer to play 1 [MaloMyotismon] from your trash without paying its memory cost.",
                "【相手のターン終了時】このテイマーがレスト状態のとき、このテイマーを消滅させることで、自分のトラッシュから、「ベリアルヴァンデモン」1枚をコストを支払わずに登場できる。",
                "【對方回合結束時】此馴獸師為休息狀態時，使此馴獸師休息，從我方廢卡區中，1張「貝利亞吸血魔獸」不需耗費消耗值即可登場。",
                "【对方的回合结束时】当此驯兽师处于休息状态时，可消灭此驯兽师，并可以从我方的废弃区中，不支付费用登场1张“贝利亚吸血魔兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Digimon with [Myotismon] in its name is deleted, you may suspend this Tamer to gain 1 memory.",
                "【お互いのターン】名称に「ヴァンデモン」を含む自分のデジモンが消滅したとき、このテイマーをレストさせることで、メモリー+1。",
                "【雙方回合】我方名稱包含「吸血魔獸」的數碼寶貝消滅時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当我方名称中包含“吸血魔兽”的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_MYOTISMON_DELETED_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_OPPONENT_TURN_STAGES,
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

    // A Digimon whose name contains "Myotismon" (the deletion subject).
    static MYOTISMON: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A name-exact MaloMyotismon (the trash play target).
    static MALO: CardDef = CardDef {
        number: "T-MALO",
        name: "ベリアルヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // An attacker that deletes the Myotismon in battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0]: your Myotismon is deleted in battle → suspend Yukio, gain 1 memory.
    #[test]
    fn myotismon_deletion_lets_yukio_suspend_for_memory() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &BIG]);
        let mut g = Game::new();
        g.turn = 0; // your turn: your Myotismon attacks a bigger suspended Digimon and loses
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-093"], false)); // Yukio (unsuspended)
        let mut atk = inst(2, &["T-MYO"], false); // your Myotismon (7000)
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-BIG"], true)); // a bigger suspended defender (12000)
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // suspend Yukio to gain memory
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "Yukio offered its gate when your Myotismon was deleted"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Myotismon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Yukio suspended"
        );
        assert_eq!(crate::memory_from(c, 0), mem_before + 1, "+1 memory");
    }

    // effect[1]: at the end of the opponent's turn, a suspended Yukio may delete itself to play a
    // MaloMyotismon from trash for free.
    #[test]
    fn end_of_opponent_turn_deletes_self_to_play_malo() {
        let reg = Registry::new(vec![&CARD, &MALO]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn — its end fires [End of Opponent's Turn] for p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0; // §6-6-4: turn does not end → no handover, isolates the box
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-093"], true)); // Yukio (SUSPENDED)
        g.players[0].trash = vec!["T-MALO".into()]; // a MaloMyotismon in the trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // delete Yukio to play MaloMyotismon
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the [End of Opponent's Turn] box offered its gate"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Yukio deleted itself as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MALO")),
            "MaloMyotismon was played from the trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MALO"),
            "MaloMyotismon left the trash"
        );
    }

    // effect[1] negative: an UNSUSPENDED Yukio does not offer the box (needs to be suspended).
    #[test]
    fn end_of_opponent_turn_unsuspended_yukio_no_offer() {
        let reg = Registry::new(vec![&CARD, &MALO]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-093"], false)); // UNSUSPENDED
        g.players[0].trash = vec!["T-MALO".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "an unsuspended Yukio does not offer the [End of Opponent's Turn] box"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Yukio still on field"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].security = vec!["BT8-093".into()];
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
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-093")),
            "Yukio was played from security for free"
        );
    }

    // §15-7-5 (ruling 99): the delete cost is payable, so the gate is offered even with no
    // [MaloMyotismon] in the trash. Opting in really deletes the Tamer, the play half finds nothing,
    // and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_delete_gate_is_offered_with_no_malo_in_trash() {
        let reg = Registry::new(vec![&CARD, &MALO]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-093"], true)); // SUSPENDED Yukio
        // the trash holds no [MaloMyotismon]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELETE_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELETE_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — Yukio deleted itself"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
