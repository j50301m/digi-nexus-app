//! BT3-086 Arukenimon（アルケニモン） — Purple Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Dark Animal], Virus.
//! Digivolve: Purple or Green Lv.4: Cost 3.
//! Effect: [When Attacking] You may pay 3 memory to play 1 [MaloMyotismon] from your hand without
//!         paying its memory cost. Then, delete this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2843, §15-7, §15-7-5, §2-3-1-2, §4-1.

use crate::card_query::catalog::bt3_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_086::PAY_GATE;
use crate::decision::prompt::catalog::bt3_086::PLAY_PICK;

/// The [MaloMyotismon] cards in the controller's hand, by hand index.
fn hand_malomyotismon(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect()
}

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 3 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-8-3-7: the hand is read after the memory was paid.
            let cands = hand_malomyotismon(ctx);
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let picked = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).copied());
            // Ruling 61 / Q2843: "Then," is its own processing, so the self-delete runs even when
            // the play half found nothing to play.
            let mut ops = Vec::new();
            if let Some(hand_idx) = picked {
                ops.push(Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Hand,
                    index: hand_idx,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
            ops.push(Op::Delete { iid: me }); // "Then, delete this Digimon."
            Ok(Outcome::Sequence(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT3-086",
    name: "アルケニモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may pay 3 memory to play 1 [MaloMyotismon] from your hand without paying its memory cost. Then, delete this Digimon.",
            "【アタック時】メモリーを-3することで、自分の手札から、「ベリアルヴァンデモン」1枚をコストを支払わず登場させる。その後、このデジモンを消滅させる。",
            "【攻擊時】記憶體-3，從我方手牌中，1張「貝利亞吸血魔獸」不需耗費消耗值即可登場。之後，消滅此數碼寶貝。",
            "【攻击时】可将内存值-3，并从我方的手牌中不支付费用登场1张“贝利亚吸血魔兽”。此后，消灭此数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] + pay 3: MaloMyotismon enters from hand for free, 3 memory is paid, and
    // Arukenimon deletes itself.
    #[test]
    fn pay_three_plays_malo_and_deletes_self() {
        let reg = Registry::new(vec![&CARD, &MALO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["BT3-086"])];
        g.players[0].hand = vec!["T-MALO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MALO")),
            "MaloMyotismon was played for free"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Arukenimon deleted itself"
        );
        // 5 − 3 (pay) = 2 (the security-attack / turn handover may move memory further, but the
        // 3 paid by THIS effect lowers it by at least 3 from the pre-effect 5).
        assert!(c.memory <= 2, "3 memory was paid");
    }

    // §15-7-5: with room to pay 3 memory, the gate is offered with no
    // [MaloMyotismon] in hand — the play half then finds nothing. The 3 memory is really paid, and
    // no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_pay_gate_is_offered_with_no_malomyotismon_in_hand() {
        let reg = Registry::new(vec![&CARD, &MALO]);
        let board = || {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 5;
            g.next_iid = 20;
            g.players[0].battle = vec![inst(1, &["BT3-086"])];
            g.players[0].hand = vec![]; // no MaloMyotismon
            g.players[1].security = vec!["T-MALO".into()];
            g
        };
        // Declining: the reference memory for this board.
        let mut declined = Engine::new(board(), &reg);
        let mut r = declined.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = declined.answer_choice(Answer::Bool(false));
        }
        let baseline = declined.committed().memory;

        let mut e = Engine::new(board(), &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the memory cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            baseline - 3,
            "the 3 memory really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Ruling 61 / Q2843: "Then," is separate processing — with the 3 memory paid and no
    // [MaloMyotismon] in the hand to play, the self-delete still runs. The security card here is a
    // plain Option, so nothing else could delete Arukenimon: revert the rider and it survives.
    #[test]
    fn the_then_delete_runs_with_nothing_to_play() {
        // An Option with no [Security] box: the §13 check just trashes it — no battle.
        static SEC_OPT: CardDef = CardDef {
            number: "T-SECOPT",
            name: "Secopt",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MALO, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["BT3-086"])];
        g.players[0].hand = vec![]; // no MaloMyotismon in hand
        g.players[1].security = vec!["T-SECOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&PAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate was offered");
        let c = e.committed();
        assert_eq!(c.memory, 2, "the 3 memory really was paid (5 → 2)");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the \"Then,\" self-delete ran even though nothing was played"
        );
    }
}
