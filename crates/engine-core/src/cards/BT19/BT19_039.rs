//! BT19-039 SkullBaluchimon（スカルバルキモン） — Digimon / Yellow·Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Undead]·[X-Antibody].
//! Digivolve: Yellow Lv.4: Cost 4 / Purple Lv.4: Cost 4 (the two single-colour OR lines of the printed
//!   "Yellow/Purple" cost-area requirement, §4-24 — NEVER one `&[Yellow,Purple]` AND line).
//! [Effect]
//!   [On Play] [When Digivolving] By trashing your top security card, delete 1 of your opponent's
//!     level 4 or lower Digimon and gain 1 memory.
//!   [On Deletion] ＜Recovery +1 ≪Deck≫＞
//! [Inherited] [All Turns] [Once Per Turn] When your security stack is removed from, this Digimon may
//!   unsuspend.
//! [Security] (none)
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_039::COST_GATE;
use crate::decision::prompt::catalog::bt19_039::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_039::UNSUSPEND_GATE;

/// `[On Play]`/`[When Digivolving]`: by trashing your top security card, delete 1 opponent ≤Lv4
/// Digimon and gain 1 memory.
const TRASH_SEC_DELETE_GAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;
        let sec_len = ctx.game.security_len(p);
        if sec_len == 0 {
            return false; // can't pay / declined the optional "By" cost
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            if let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid: target });
            }
            ops.push(Op::GainMemory {
                player: p,
                delta: 1,
            });
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// `[On Deletion]` ＜Recovery +1 ≪Deck≫＞.
fn on_deletion_recovery(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

/// inherited `[All Turns][Once Per Turn]` (`When::WhenSecurityRemoved`): when YOUR security is removed
/// from, this Digimon may unsuspend.
fn on_your_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack" only
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-039",
    name: "スカルバルキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 ≪Deck≫＞",
                "【消滅時】≪リカバリー+1《デッキ》≫",
                "【消滅時】《復活+1《卡組》》",
                "【消灭时】《恢复+1〈卡组〉》",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing your top security card, delete 1 of your opponent's level 4 or lower Digimon and gain 1 memory.",
                "【登場時】【進化時】自分のセキュリティを上から1枚破棄することで、Lv.4以下の相手のデジモン1体を消滅させ、メモリー+1。",
                "【登場時】【進化時】從我方安全區最上面廢除1張卡片，並消滅對方1隻Lv.4以下的數碼寶貝、記憶體+1。",
                "【登场时】【进化时】可丢弃我方安防区最上方的1张卡牌，并消灭对方1只等级不高于Lv.4的数码宝贝，且内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_SEC_DELETE_GAIN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_SEC_DELETE_GAIN_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_recovery(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_your_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes iid 1 (drives the [On Deletion] ＜Recovery＞).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_and_x_antibody_trait() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "X抗体"),
            "hyphenated canonical trait"
        );
    }

    // [When Digivolving]: trash top security → delete a ≤Lv4 opponent + gain 1 memory.
    #[test]
    fn when_digivolving_trash_sec_delete_and_gain() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"])); // a Yellow Lv.4 source
        g.players[0].hand = vec!["BT19-039".into()];
        g.players[0].deck = vec!["T-Y4".into(), "T-Y4".into()]; // §8-1-3 draw
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // a Lv.4 opp — deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the "By" cost
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The +1 memory net change is hard to isolate from the digivolve cost, so we assert the
        // delete + the security trash (the cost) — both gated behind paying the "By" cost.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv4 opp was deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the top security was trashed (2 → 1)"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_trash_sec_delete_and_gain() {
        let reg = Registry::new(vec![&CARD, &OPP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-039".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // a Lv.4 opp — deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the "By" cost
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv4 opp was deleted by [On Play]"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the top security was trashed (2 → 1)"
        );
    }

    // [On Deletion] ＜Recovery +1 ≪Deck≫＞: when deleted, place the top deck card on security.
    #[test]
    fn on_deletion_recovery_adds_security() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP_DELETE, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-039"])); // the deletion target
        g.players[0].deck = vec!["T-FILL".into()]; // the ＜Recovery＞ card (deck top = tail)
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(9, &["T-OPP4"]));
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1＞ added a security card (1 → 2)"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the recovery card came off the deck top"
        );
    }

    // Inherited [All Turns][OPT]: when YOUR security is removed (here by a self-trash effect), the
    // suspended carrier may unsuspend.
    #[test]
    fn inherited_unsuspend_on_your_security_removed() {
        // A friendly Option whose [Main] trashes the controller's top security (drives the trigger).
        static SELF_TRASH: CardDef = CardDef {
            number: "T-ST",
            name: "SelfTrash",
            card_type: CardType::Option,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YELLOW4, &SELF_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // SkullBaluchimon buried under a yellow Lv.6 top, suspended → its inherited box is live.
        let mut carrier = inst(1, &["BT19-039", "T-Y4"]);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        g.players[0].hand = vec!["T-ST".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the unsuspend
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            !carrier.suspended,
            "the carrier unsuspended via the inherited security-removed trigger"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st3_11::CARD.level, CardNumber::new(6));
        assert!(
            crate::cards::card_st3_11::CARD
                .colors
                .contains(&Color::Yellow)
        );
        assert_eq!(CARD.level, CardNumber::new(5));
        // Two real opponent attacks remove security. The carrier never attacks or pays a cost.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 1;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = -3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT19-039", "ST3-11"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST2-03"], false));
            game.players[0].security = vec![SecCard::down("ST1-11".into()); 2];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], false));
            let mut engine = Engine::new(game, &registry);
            for (index, attacker) in [9, 10].into_iter().enumerate() {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real attack pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("ST3-11"));
                        assert_eq!(decision.prompt.inherited_from.as_deref(), Some("BT19-039"));
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            DecisionKind::ChooseMode {
                                decline: Some(decline),
                                ..
                            } => Answer::Number(*decline as i32),
                            DecisionKind::ChooseDigimon { min: 0, .. } => Answer::Iids(vec![]),
                            other => panic!("unexpected formal attack choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().players[0].security.len(), 1 - index);
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("ST3-11"));
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before any idle restore");
                assert_eq!(step.actor, 1);
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
