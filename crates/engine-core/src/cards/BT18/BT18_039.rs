//! BT18-039 Mistymon（ミスティモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / digivolve Yellow 3 from Lv.4 /
//!   Ultimate / Virus / [Magic Warrior]·[Witchelny].
//! [Effect] ＜Barrier＞
//!   [On Play] [When Digivolving] By trashing your top security card, change 1 Digimon's original DP to
//!     6000 until the end of your opponent's turn.
//! [Inherited] [All Turns] [Once Per Turn] When your security stack is removed from, this Digimon may unsuspend.
//! [Security] (none)
//! Q&A:
//!   Q2961 — "change original DP" REPLACES the printed base DP shown on the target card with 6000.
//!   Q2962 — a +DP buff still stacks on the new 6000 base (added values don't touch original DP).
//!   Q2963 — re-applying the change overrides to the most recent value.
//!   Q2964 — a Digimon WITHOUT DP can't be affected (effects that change info can't change info the
//!     card never had) → exclude DP-less candidates.
//!
//! References: §15-7, §16-25.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_039::TARGET_PICK;
use crate::decision::prompt::catalog::bt18_039::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_039::UNSUSPEND_GATE;

/// Field Digimon (both sides) that currently HAVE DP (Q2964: a DP-less Digimon can't be changed).
/// The printed `dp` is not the test — §15-12-1 makes DP granted to a DP-less card its ORIGINAL DP,
/// so a [Mother Eater] treated as 16000 is exactly the kind of card this effect can rewrite.
fn dp_digimon_candidates(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::any_digimon())
        .into_iter()
        .filter(|iid| ctx.game.has_dp(ctx.registry, iid))
        .collect()
}

const PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        if ctx.game.security_len(p) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: who currently has DP is read on the post-cost board (Q2964).
            let cands = dp_digimon_candidates(ctx);
            let mut ops: Vec<Op> = Vec::new();
            if let Some(iid) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &TARGET_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::SetBaseDp {
                    iid,
                    value: 6000,
                    // "Until the end of your opponent's turn" — `until_their_turn_end` resolves it whether this
                    // fires on the controller's turn (→ the opponent's NEXT turn) or the opponent's own turn.
                    duration: until_their_turn_end(ctx),
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

fn inherited_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack"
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
    number: "BT18-039",
    name: "ミスティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAGIC_WARRIOR, crate::TypeTrait::WITCHELNY],
    properties: &[Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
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
                "[On Play] [When Digivolving] By trashing your top security card, change 1 Digimon's original DP to 6000 until the end of of your opponent's turn.",
                "【登場時】【進化時】自分のセキュリティを上から1枚破棄することで、相手のターン終了まで、デジモン1体の元々のDPを6000に変更する。",
                "【登場時】【進化時】從我方安全區最上面廢除1張卡片，並在對方回合結束前，1隻數碼寶貝的原始DP值變更成6000。",
                "【登场时】【进化时】可丢弃我方安防区最上方的1张卡牌，直到对方的回合结束为止，将1只数码宝贝原本的DP变更为6000。",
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
                stages: &PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A field Digi-Egg (§4-3-1 a Digimon on the field) with NO printed DP — the shape that only
    // has DP when something grants it.
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };
    // A host on top of Mistymon → its inherited security-removed box is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] trashes the controller's top security (drives SecurityRemoved on p0).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-ST",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_barrier() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT18-039"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "printed ＜Barrier＞"
        );
    }

    // [On Play]: trash top security → change an 11000 opp Digimon's original DP to 6000.
    #[test]
    fn on_play_changes_original_dp_to_6000() {
        let reg = Registry::new(vec![&CARD, &BIG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-039".into()];
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        g.players[1].battle.push(inst(10, &["T-BIG"])); // 11000 DP target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the trash cost
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed (cost)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000,
            "the 11000 DP target's original DP was changed to 6000 (Q2961)"
        );
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve.
    #[test]
    fn when_digivolving_changes_original_dp_to_6000() {
        let reg = Registry::new(vec![&CARD, &SRC, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT18-039".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[0].security = vec![SecCard::down("T-SRC".into())];
        g.players[1].battle.push(inst(10, &["T-BIG"])); // 11000 DP target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed (cost)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000,
            "the 11000 DP target's original DP was changed to 6000"
        );
    }

    // Q2964 excludes a Digimon with NO DP — but a card treated as having DP HAS DP (§15-12-1), so
    // it is a legal target for "change its original DP", and a DP-less card in the same board is
    // still excluded. Reading the printed `dp` here drops the treated one from the candidate list
    // silently: with it as the only Digimon on the field the whole box evaporates without even
    // asking, since `cands.is_empty()` returns `Outcome::Nothing`.
    // REVERT-PROOF: filter on `d.dp.is_some()` instead of `has_dp` and the treated card is missing
    // from `offered`.
    #[test]
    fn a_card_with_dp_only_by_a_grant_is_still_a_legal_target() {
        let reg = Registry::new(vec![&CARD, &BIG, &PLAIN, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-039".into()];
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        // iid 10: no printed DP, treated as 16000. iid 11: no printed DP and no grant.
        let mut treated = inst(10, &["T-EGG"]);
        treated.buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 16000 },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(treated);
        g.players[1].battle.push(inst(11, &["T-EGG"]));
        let mut e = Engine::new(g, &reg);
        let mut offered: Vec<crate::Iid> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),     // pay the security-trash cost
                Answer::Iids(vec![10]), // the treated card
            ],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    offered = options.clone();
                }
            },
        );
        assert!(
            offered.contains(&10),
            "the treated card has DP, so it is a target: {offered:?}"
        );
        assert!(
            !offered.contains(&11),
            "the genuinely DP-less one still is not (Q2964): {offered:?}"
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            6000,
            "and its original DP was changed, beating the 16000 grant"
        );
    }

    // Inherited [All Turns]: when a card is removed from the controller's security, the carrier may unsuspend.
    #[test]
    fn inherited_may_unsuspend_on_security_removed() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC_TRASHER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Mistymon buried under a host, SUSPENDED → inherited box live.
        let mut carrier = inst(1, &["BT18-039", "T-HOST"]);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        g.players[0].battle.push(inst(2, &["T-ST"])); // the security-trasher
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            "the carrier unsuspended after security was removed"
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
                .push(self_gate_instance(1, &["BT18-039", "ST3-11"], suspended));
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
                        assert_eq!(decision.prompt.inherited_from.as_deref(), Some("BT18-039"));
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
