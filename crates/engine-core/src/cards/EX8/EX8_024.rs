//! EX8-024 MegaSeadramon（メガシードラモン） — Digimon / Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data /
//!   [Aquatic]/[DS].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[DS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your Digimon unsuspends.
//!   [When Attacking] [Once Per Turn] If you have 1 or more memory, 1 of your opponent's Digimon
//!     can't suspend until the end of their turn.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] By placing 1 of your other Digimon as this Digimon's bottom
//!     digivolution card, this Digimon unsuspends.
//! [Security] (none)
//!
//! References: Q3891, §15-7, §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_024::NO_SUSPEND_PICK;
use crate::decision::prompt::catalog::ex8_024::PLACE_GATE;
use crate::decision::prompt::catalog::ex8_024::PLACE_PICK;
use crate::decision::prompt::catalog::ex8_024::UNSUSPEND_PICK;

/// `[On Play][When Digivolving]`: 1 of your Digimon unsuspends.
fn unsuspend_one_of_yours(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::your_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
        .first()
    {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: iid.clone() }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[When Attacking][OPT]`: if you have 1+ memory, 1 opponent Digimon can't suspend until their turn ends.
fn when_attacking_lock_suspend(ctx: &Ctx) -> RunResult {
    // Q3891: your controller-relative memory must be ≥ 1.
    if crate::memory_from(ctx.game, ctx.controller) < 1 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &NO_SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

/// Inherited `[When Attacking][OPT]`: by placing 1 of your OTHER Digimon as this Digimon's bottom
/// digivolution card, this Digimon unsuspends.
static INHERITED_PLACE_THEN_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        prompt: &PLACE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX8-024",
    name: "メガシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DS] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::DS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your Digimon unsuspends.",
                "【登場時】【進化時】自分のデジモン1体をアクティブにする。",
                "【登場時】【進化時】將我方1隻數碼寶貝置為活動狀態。",
                "【登场时】【进化时】将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 of your other Digimon as this Digimon's bottom digivolution card, this Digimon unsuspends.",
                "【アタック時】[ターンに1回]他の自分のデジモン1体をこのデジモンの進化元の下に置くことで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］將我方1隻其他的數碼寶貝放置在此數碼寶貝的進化元最下面，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可将我方另1只数码宝贝置于此数码宝贝的进化源最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If you have 1 or more memory, 1 of your opponent's Digimon can't suspend until the end of their turn.",
                "【アタック時】[ターンに1回]メモリーが1以上なら、相手のターン終了まで、相手のデジモン1体はレストできない。",
                "【攻擊時】［每回合1次］若記憶體在1以上，在對方回合結束前，對方1隻數碼寶貝無法休息。",
                "【攻击时】[每回合1次]若内存值为1或更多，则直到对方的回合结束为止，对方的1只数码宝贝无法转换为休息状态。",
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
                run: |ctx| unsuspend_one_of_yours(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_one_of_yours(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_lock_suspend(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PLACE_THEN_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A blue Lv.6 host so MegaSeadramon's inherited box is live (buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g
    }

    // [When Attacking][OPT]: memory ≥ 1 → 1 opponent Digimon can't suspend. Revert-proof: the memory
    // gate + the Restrict target.
    #[test]
    fn when_attacking_locks_opp_suspend_with_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.memory = 2; // p0's turn → controller-relative memory = 2 ≥ 1
        g.players[0].battle.push(inst(1, &["EX8-024"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let answers = [Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-024".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        );
        match when_attacking_lock_suspend(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::Restrict {
                        iid: expected_instance_0,
                        restriction: Restriction::Suspend,
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                "locks the chosen opponent Digimon from suspending, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Revert-proof for the memory gate: 0 memory → the [When Attacking] effect does nothing.
    #[test]
    fn when_attacking_no_lock_without_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.memory = 0; // controller-relative memory = 0 < 1
        g.players[0].battle.push(inst(1, &["EX8-024"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-024".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &no,
            0,
        );
        assert!(
            matches!(
                when_attacking_lock_suspend(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no lock at 0 memory (Q3891 gate)"
        );
    }

    // [On Play]: 1 of your Digimon unsuspends (hard play from hand; unsuspends a suspended friendly).
    #[test]
    fn on_play_unsuspends_your_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX8-024".into()];
        g.players[0].battle.push(inst(5, &["T-MINE"], true)); // a suspended friendly
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .unwrap()
                .suspended,
            "the chosen friendly Digimon unsuspended"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same unsuspend body on the
    // digivolve trigger.
    #[test]
    fn when_digivolving_unsuspends_your_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-MINE"], false)); // Blue Lv.4 → the printed line only
        g.players[0].battle.push(inst(2, &["T-MINE"], true)); // a suspended friendly
        g.players[0].hand = vec!["EX8-024".into()];
        g.players[0].deck = vec!["T-MINE".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the chosen friendly Digimon unsuspended"
        );
    }

    // Box coverage: effect[2], the PRINTED `[When Attacking][OPT]` — driven through
    // `Engine` (the siblings build a `Ctx` by hand), so the Restrict actually lands on the board.
    #[test]
    fn when_attacking_through_engine_locks_opp_suspend() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = base_game();
        g.memory = 2; // Q3891 gate: controller-relative memory ≥ 1
        g.players[0].battle.push(inst(1, &["EX8-024"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend))),
            "the chosen opponent Digimon can't suspend"
        );
    }

    // Inherited [When Attacking][OPT]: pay by placing another Digimon under → unsuspends self.
    #[test]
    fn inherited_place_other_under_and_unsuspend() {
        let reg = Registry::new(vec![&CARD, &HOST, &MINE, &FILL]);
        let mut g = base_game();
        g.memory = 5;
        g.next_iid = 20;
        // MegaSeadramon buried under a Lv.6 top → inherited box live; the top does the attacking.
        g.players[0]
            .battle
            .push(inst(1, &["EX8-024", "T-HOST"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // the placed source
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(!host.suspended, "unsuspended by the paid cost");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-MINE"),
            "the other Digimon became the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed source left the field"
        );
    }
}
