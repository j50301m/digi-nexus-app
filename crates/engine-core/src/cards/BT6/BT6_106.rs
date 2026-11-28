//! BT6-106 Iron-Fisted Onslaught（鉄拳制裁） — Black Option, play cost 8.
//! Effect: [Main] Delete all of your opponent's Digimon with the highest play cost.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` / `[Security]` (shared body): find the MAXIMUM current play cost among the opponent's
//!   field Digimon, then delete EVERY opponent Digimon tied at that maximum (Q1491: all ties are
//!   deleted; mandatory, no pick). Play cost is the CURRENT value (— a `Modifier::PlayCost`
//!   on the instance folds in). A Digimon with NO play cost is not in the comparison at all (ruling
//!   56 / Q843, Q6025): it is never "the highest play cost" and, when the opponent has only
//!   cost-less Digimon, nothing is deleted. Routed through the ONE operation-3 helper
//!   (`extreme_play_cost_iids`). The mirror of BT6-095's lowest-DP body.

use crate::cards::prelude::*;

fn delete_highest_play_cost(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let ops = Simultaneous::Delete {
        targets: extreme_play_cost_iids(ctx, opps, Extreme::Highest)
            .into_iter()
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT6-106",
    name: "鉄拳制裁",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(8),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete all of your opponent's Digimon with the highest play cost.",
                "【メイン】最も登場コストが高い相手のデジモン全てを消滅させる。",
                "【主要】消滅對方全數登場消耗值最高的數碼寶貝。",
                "【主要】消灭对方所有登场费用最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_highest_play_cost(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_highest_play_cost(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EXPENSIVE: CardDef = CardDef {
        number: "T-EXP",
        name: "Expmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // §4-22 colour source: a black Digimon for p0 so this black Option can be USED. Its play
    // cost (4) is irrelevant — the body only inspects the OPPONENT's Digimon.
    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_cards_have_no_play_cost_for_highest_cost_deletion() {
        let duals: Vec<_> = crate::cards::all_cards()
            .iter()
            .filter(|card| card.dual.is_some())
            .copied()
            .collect();
        assert!(!duals.is_empty());
        for dual in duals {
            let reg = Registry::new(vec![&CARD, &CHEAP, &BLACK, dual]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 10;
            g.players[0].hand = vec!["BT6-106".into()];
            g.players[0].battle.push(stack_of(1, &["T-BLK"]));
            g.players[1].battle.push(stack_of(20, &[dual.number]));
            g.players[1].battle.push(stack_of(21, &["T-CHEAP"]));
            let mut e = Engine::new(g, &reg);
            let mut step = crate::state_selection_test_support::input(
                &mut e,
                &reg,
                Ok(Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                }),
            );
            for _ in 0..8 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let decision = e.decision().expect("optional protection");
                let choice = match &decision.kind {
                    DecisionKind::Optional { .. } => Answer::Optional(None),
                    DecisionKind::YesNo => Answer::Bool(false),
                    _ => panic!("unexpected protection choice: {decision:?}"),
                };
                step = crate::state_selection_test_support::answer(&mut e, &reg, choice);
            }
            assert_eq!(
                step,
                StepResult::Idle,
                "{}: {:?}",
                dual.number,
                e.decision()
            );
            assert!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 20),
                "{} has no play cost, so it cannot be highest",
                dual.number
            );
            assert!(
                !e.committed().players[1].battle.iter().any(|i| i.iid == 21),
                "the cost-3 Digimon is the only one with a play cost"
            );
        }
    }

    // Q1491: delete ALL opponent Digimon tied at the highest play cost (no pick).
    #[test]
    fn main_deletes_all_highest_play_cost_ties() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &EXPENSIVE, &BLACK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].hand = vec!["BT6-106".into()];
        g.players[0].battle.push(stack_of(1, &["T-BLK"])); // black colour source for §4-22
        g.players[1].battle.push(stack_of(20, &["T-EXP"])); // cost 12 (tied highest)
        g.players[1].battle.push(stack_of(21, &["T-EXP"])); // cost 12 (tied highest)
        g.players[1].battle.push(stack_of(22, &["T-CHEAP"])); // cost 3 (survives)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "highest-cost tie deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "highest-cost tie deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 22),
            "the cheap one survives"
        );
    }

    // Regression: "the highest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). A printed-12 under a −10 buff costs 2 NOW,
    // so the printed-3 is the highest and is deleted instead. (The printed read deleted the 12.)
    #[test]
    fn main_deletes_the_digimon_whose_current_cost_is_highest() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &EXPENSIVE, &BLACK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].hand = vec!["BT6-106".into()];
        g.players[0].battle.push(stack_of(1, &["T-BLK"]));
        let mut exp = stack_of(20, &["T-EXP"]); // printed 12
        exp.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-10),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(exp);
        g.players[1].battle.push(stack_of(22, &["T-CHEAP"])); // printed 3
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "cost 12 − 10 = 2 NOW is not the highest ⇒ survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 22),
            "the printed-3 is the highest NOW ⇒ deleted"
        );
    }

    // effect[1] [Security]: activates the same delete-highest-play-cost body off a security
    // check — deletes the attacker (the defender's sole opponent Digimon, trivially the max).
    #[test]
    fn security_deletes_the_attacker() {
        let reg = Registry::new(vec![&CARD, &CHEAP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-CHEAP"]));
        g.players[0].security = vec!["BT6-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker was deleted via [Security]"
        );
    }

    // No opponent Digimon → nothing happens (no panic). A black colour source lets the Option
    // actually be USED, so this exercises the real "no opponent" branch (not a §4-22 no-op).
    #[test]
    fn main_no_opponent_digimon_is_noop() {
        let reg = Registry::new(vec![&CARD, &BLACK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].hand = vec!["BT6-106".into()];
        g.players[0].battle.push(stack_of(1, &["T-BLK"])); // black colour source for §4-22
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
    }
}
