//! BT11-101 Holy Sunshine（ホーリーサンシャイン） — Yellow Option, play cost 8.
//! Effect: When you would use this card, if you have a yellow Tamer in play, reduce the cost by 1.
//!         [Main] Until the end of your opponent's turn, 3 of your opponent's Digimon get -5000 DP and
//!           gain ＜Security Attack -1＞.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q2131, §17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_101::PICK;

/// `play_cost_mods`: −1 while the controller has a yellow Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
    });
    if has { 1 } else { 0 }
}

fn main_holy(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon();
    let eligible = ctx.all_digimons(filter.clone()).len();
    if eligible == 0 {
        return Ok(Outcome::Nothing);
    }
    // "3 of your opponent's Digimon" = mandatory as-possible: pick exactly min(3, eligible).
    let n = 3.min(eligible) as u8;
    let chosen = ctx.pick_digimons_prompt(filter, n, n, &PICK)?;
    let dur = until_their_turn_end(ctx);
    let mut ops = Simultaneous::ModifyDp {
        targets: chosen.clone(),
        delta: -5000,
        duration: dur.clone(),
    }
    .into_ops();
    ops.push(Op::GrantKeyword {
        targets: chosen,
        keyword: Kw::SecurityAttack(-1),
        duration: dur,
    });
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT11-101",
    name: "ホーリーサンシャイン",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(8),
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
                "[Main] Until the end of your opponent's turn, 3 of your opponent's Digimon get -5000 DP and gain ＜Security Attack -1＞.",
                "【メイン】次の相手のターン終了まで、相手のデジモン3体をDP-5000し、≪セキュリティアタック-1≫を与える。",
                "【主要】在下一個對方回合結束前，對方3隻數碼寶貝DP值-5000，且造成《安全區攻擊-1》。",
                "【主要】直到下个对方的回合结束为止，对方3只数码宝贝的DP-5000，并给与那些数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_holy(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_holy(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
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
        let reg = Registry::new(vec![&CARD, &YEL_TAMER]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, "T-YT"));
        assert_eq!(reduction(&g), 1);
    }

    // [Main]: 2 eligible → both get -5000 DP AND ＜Security Attack -1＞ (count capped at available).
    #[test]
    fn main_applies_dp_and_secattack_to_all_chosen() {
        let reg = Registry::new(vec![&CARD, &YEL_DIGI, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-101".into()];
        g.players[0].battle.push(inst(1, "T-YD")); // §4-22 colour
        g.players[1].battle.push(inst(10, "T-FOE")); // 8000
        g.players[1].battle.push(inst(11, "T-FOE")); // 8000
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
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    assert_eq!(max, 2, "only 2 eligible → exactly 2 (as-possible)");
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        for iid in [10, 11] {
            assert_eq!(
                crate::effective_dp(c, &reg, iid),
                3000,
                "8000 − 5000 = 3000"
            );
            assert!(
                crate::has_keyword(c, &reg, iid, Property::SecurityAttack(-1)),
                "Sec-Attack -1 granted"
            );
        }
    }

    // [Main]: with 4 eligible, exactly 3 are chosen.
    #[test]
    fn main_caps_at_three() {
        let reg = Registry::new(vec![&CARD, &YEL_DIGI, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-101".into()];
        g.players[0].battle.push(inst(1, "T-YD"));
        for iid in 10..14 {
            g.players[1].battle.push(inst(iid, "T-FOE"));
        }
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
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    assert_eq!(max, 3, "capped at 3 even with 4 eligible");
                    e.answer_choice(Answer::Iids(options.into_iter().take(3).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let affected = (10..14)
            .filter(|&iid| crate::has_keyword(c, &reg, iid, Property::SecurityAttack(-1)))
            .count();
        assert_eq!(affected, 3, "exactly 3 affected");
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
        g.players[1].battle.push(inst(1, "T-YD")); // p1 attacker (also an opponent Digimon for the [Main])
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[0].security = vec!["BT11-101".into()];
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
                // "3 of your opponent's Digimon" is mandatory-as-possible: with the attacker (iid 1)
                // ALSO a live opponent Digimon, 2 are eligible → the pick is exactly 2; answer with all.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "[Security] ran the [Main]"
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
        g.players[0].hand = vec!["BT11-101".into()];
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
        assert_eq!(e.committed().memory, 10 - (8 - 1), "printed 8 − 1 paid");
    }
    // Regression: "a yellow Tamer in play" is the Tamer's CURRENT colour. A
    // printed-white Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer, so
    // the use cost drops by 1 — asserted on memory after a real `UseOption`. (The printed read
    // answered "white" and charged the full 8.)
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
        g.players[0].hand = vec!["BT11-101".into()];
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
            10 - (8 - 1),
            "the Tamer is yellow NOW ⇒ printed 8 − 1 paid"
        );
    }
}
