//! BT11-100 Megalo Spark（メガロスパーク） — Yellow Option, play cost 5.
//! Effect: When you would use this card, if you have a yellow Tamer in play, reduce the cost by 1.
//!         [Main] 1 of your opponent's Digimon gets -8000 DP until the end of their turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//! - `play_cost_mods`: −1 use cost while the controller has a yellow Tamer in play.
//! - `[Main]` / `[Security]` share ONE run: 1 opponent Digimon gets −8000 DP until the end of their
//!   turn (`Op::ModifyDp{ delta: -8000 }`, `until_their_turn_end`). A §17 rule check then deletes it
//!   if this brought its effective DP to 0 (handled by the engine, not here). No opponent Digimon →
//!   nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_100::DP_PICK;

/// `play_cost_mods`: −1 while the controller has a yellow Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
    });
    if has { 1 } else { 0 }
}

fn main_megalo(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -8000,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-100",
    name: "メガロスパーク",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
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
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] 1 of your opponent's Digimon gets -8000 DP until the end of their turn.",
                "【メイン】次の相手のターン終了まで、相手のデジモン1体をDP-8000。",
                "【主要】在下一個對方回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【主要】直到下个对方的回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_megalo(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_megalo(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        ..CardDef::EMPTY
    };
    static YEL_DIGI: CardDef = CardDef {
        number: "T-YD",
        name: "Yellmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn cost_reduced_with_yellow_tamer() {
        let reg = Registry::new(vec![&CARD, &YEL_TAMER, &YEL_DIGI]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, "T-YD")); // a yellow Digimon, not a Tamer
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(2, "T-YT"));
        assert_eq!(reduction(&g), 1, "yellow Tamer → −1");
    }

    // [Main]: -8000 DP to the chosen opponent Digimon until end of their turn (10000 → 2000 survives).
    #[test]
    fn main_reduces_dp_8000() {
        let reg = Registry::new(vec![&CARD, &YEL_DIGI, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-100".into()];
        g.players[0].battle.push(inst(1, "T-YD")); // §4-22 colour source
        g.players[1].battle.push(inst(10, "T-FOE")); // 10000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "10000 − 8000 = 2000"
        );
    }

    // [Main]: -8000 DP brings a 4000-DP Digimon to 0 → §17 rule check deletes it.
    #[test]
    fn main_dp_to_zero_deletes() {
        let reg = Registry::new(vec![&CARD, &YEL_DIGI, &SMALL]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-100".into()];
        g.players[0].battle.push(inst(1, "T-YD"));
        g.players[1].battle.push(inst(10, "T-SM")); // 4000 − 8000 ≤ 0 → deleted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "reduced to 0 DP → deleted (§17)"
        );
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &YEL_DIGI, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-YD")); // p1 attacker
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[0].security = vec!["BT11-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // On the opponent's (p1's) turn, the duration is ThisTurn; the DP drop applies now.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "[Security] ran the [Main] -8000 DP"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real `UseOption` — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_TAMER: CardDef = CardDef {
            number: "T-CTAM",
            name: "Cost Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COST_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-100".into()];
        // Also the §4-22 colour source. No other card is on either board, so the `[Main]` effect
        // finds no target and the only thing this test can be measuring is the cost.
        g.players[0].battle.push(inst(1, "T-CTAM"));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (5 - 1), "printed 5 − 1 paid");
    }
    // Regression: "a yellow Tamer in play" is the Tamer's CURRENT colour. A
    // printed-white Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer, so
    // the use cost drops by 1 — asserted on memory after a real `UseOption`. (The printed read
    // answered "white" and charged the full 5.)
    #[test]
    fn use_cost_is_reduced_by_a_tamer_that_is_yellow_only_by_effect() {
        static OFF_TAMER: CardDef = CardDef {
            number: "T-OTAM",
            name: "Off-colour Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OFF_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-100".into()];
        // The recoloured Tamer is also the §4-22 colour source (the Use gate reads effective
        // colours), so the only thing this test can be measuring is the card's own reduction.
        let mut tamer = inst(1, "T-OTAM");
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            10 - (5 - 1),
            "the Tamer is yellow NOW ⇒ printed 5 − 1 paid"
        );
    }
}
