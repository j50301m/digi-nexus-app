//! BT11-110 Evil Squall（イビルスコール） — Purple Option, play cost 8.
//! Effect: When you would use this card, if you have a purple Tamer in play, reduce the cost by 1.
//!         [Main] Delete 3 of your opponent's unsuspended level 5 or lower Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! - `[Main]` / `[Security]` share ONE run: "Delete 3 of your opponent's UNSUSPENDED level 5 or lower
//!   Digimon" — a MANDATORY count (like BT11-102 Q2131 "suspend 2 as possible"): the player must
//!   choose as many as possible up to 3 from the eligible pool (unsuspended, Lv≤5). Encoded as a fixed
//!   `min = max = min(3, eligible)` pick so the player can't under-delete when 3+ are available, but
//!   fewer eligible just deletes all of them.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_110::DELETE_PICK;

/// `play_cost_mods`: −1 while the controller has a purple Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Purple))
    });
    if has { 1 } else { 0 }
}

fn main_evil_squall(ctx: &Ctx) -> RunResult {
    // "unsuspended level 5 or lower" opponent Digimon.
    let filter = Filter::opponent_digimon().max_level(5).suspended(false);
    let eligible = ctx.all_digimons(filter.clone()).len();
    if eligible == 0 {
        return Ok(Outcome::Nothing);
    }
    // "Delete 3" = mandatory as-possible: pick exactly min(3, eligible).
    let n = 3.min(eligible) as u8;
    let chosen = ctx.pick_digimons_prompt(filter, n, n, &DELETE_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-110",
    name: "イビルスコール",
    card_type: CardType::Option,
    colors: &[Color::Purple],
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
                "[Main] Delete 3 of your opponent's unsuspended level 5 or lower Digimon.",
                "【メイン】Lv.5以下のアクティブ状態の相手のデジモン3体を消滅させる。",
                "【主要】消滅對方3隻Lv.5以下活動狀態的數碼寶貝。",
                "【主要】消灭对方3只等级不高于Lv.5且处于活跃状态的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_evil_squall(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_evil_squall(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Purple Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };
    static PUR_DIGI: CardDef = CardDef {
        number: "T-PD",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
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
    fn cost_reduced_with_purple_tamer() {
        let reg = Registry::new(vec![&CARD, &PUR_TAMER, &PUR_DIGI]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, "T-PT", false));
        assert_eq!(reduction(&g), 1, "purple Tamer → −1");
    }

    // [Main]: delete only the unsuspended Lv≤5 (a Lv6 and a suspended one are NOT targets).
    #[test]
    fn main_deletes_unsuspended_le5_only() {
        let reg = Registry::new(vec![&CARD, &PUR_DIGI, &LV4, &LV6]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-110".into()];
        g.players[0].battle.push(inst(1, "T-PD", false)); // §4-22 colour
        g.players[1].battle.push(inst(10, "T-L4", false)); // unsuspended Lv4 → eligible
        g.players[1].battle.push(inst(11, "T-L4", true)); // suspended → NOT eligible
        g.players[1].battle.push(inst(12, "T-L6", false)); // Lv6 → NOT eligible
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11) && !options.contains(&12),
                        "only the unsuspended Lv≤5 Digimon is eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the eligible one deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv6 survives"
        );
    }

    // [Main]: with 4 eligible, exactly 3 must be deleted (mandatory count, Q2131-style).
    #[test]
    fn main_deletes_exactly_three_when_more_eligible() {
        let reg = Registry::new(vec![&CARD, &PUR_DIGI, &LV4]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-110".into()];
        g.players[0].battle.push(inst(1, "T-PD", false));
        for iid in 10..14 {
            g.players[1].battle.push(inst(iid, "T-L4", false)); // 4 eligible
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
                    assert_eq!(max, 3, "exactly 3 with 4 eligible");
                    e.answer_choice(Answer::Iids(options.into_iter().take(3).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 1, "3 of 4 deleted");
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &PUR_DIGI, &LV4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-PD", false)); // p1 attacker
        g.players[1].battle.push(inst(10, "T-L4", false));
        g.players[0].security = vec!["BT11-110".into()];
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
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] ran the [Main] delete"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real use — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_TAMER: CardDef = CardDef {
            number: "T-CTAM",
            name: "Cost Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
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
        g.players[0].hand = vec!["BT11-110".into()];
        g.players[0].battle.push(inst(1, "T-CTAM", false));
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
    // Regression: "a purple Tamer in play" is the Tamer's CURRENT colour. A
    // printed-white Tamer an effect made purple (§2-2 gained colour, Q1728) IS a purple Tamer, so
    // the use cost drops by 1 — asserted on memory after a real `UseOption`. (The printed read
    // answered "white" and charged the full 8.)
    #[test]
    fn use_cost_is_reduced_by_a_tamer_that_is_purple_only_by_effect() {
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
        g.players[0].hand = vec!["BT11-110".into()];
        // The recoloured Tamer is also the §4-22 colour source (the Use gate reads effective
        // colours), so the only thing this test can be measuring is the card's own reduction.
        let mut tamer = inst(1, "T-OTAM", false);
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Purple),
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
            "the Tamer is purple NOW ⇒ printed 8 − 1 paid"
        );
    }
}
