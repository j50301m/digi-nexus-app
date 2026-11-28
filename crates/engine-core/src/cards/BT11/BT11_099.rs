//! BT11-099 Ice Statue（アイススタチュー） — Blue Option, play cost 6.
//! Effect: When you would use this card, if you have a blue Tamer in play, reduce the cost by 1.
//!         [Main] Trash the top 3 digivolution cards of 1 of your opponent's Digimon. Then, return 1
//!           of your opponent's Digimon with no digivolution cards to its owner's hand.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! References: §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_099::RETURN_PICK;
use crate::decision::prompt::catalog::bt11_099::TRASH_PICK;

/// `play_cost_mods`: −1 while the controller has a blue Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Blue))
    });
    if has { 1 } else { 0 }
}

fn main_ice_statue(ctx: &Ctx) -> RunResult {
    // Step 1: trash the top 3 digivolution cards of 1 opponent Digimon.
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)? else {
        return Ok(Outcome::Nothing); // no opponent Digimon: nothing to strip, nothing to return
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDigivolution { iid, count: 3 }],
        |ctx, _applied| return_one_bare(ctx),
    ))
}

/// "Then, return 1 of your opponent's Digimon with NO digivolution cards to its owner's hand" —
/// read on the board as it stands after the strip.
fn return_one_bare(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| digivolution_card_count(ctx.game, iid) == 0)
        .collect();
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT11-099",
    name: "アイススタチュー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(6),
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
                "[Main] Trash the top 3 digivolution cards of 1 of your opponent's Digimon. Then, return 1 of your opponent's Digimon with no digivolution cards to its owner's hand.",
                "【メイン】相手のデジモン1体の進化元を上から3枚破棄する。その後、進化元を持たない相手のデジモン1体を手札に戻す。",
                "【主要】從上面廢除對方1隻數碼寶貝的進化元卡3張。之後，將對方1隻未持有進化元的數碼寶貝放回手牌。",
                "【主要】丢弃对方1只数码宝贝最上方的3张进化源。此后，将对方1只没有进化源的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_ice_statue(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_ice_statue(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLU_TAMER: CardDef = CardDef {
        number: "T-BLT",
        name: "Blue Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    static BLU_DIGI: CardDef = CardDef {
        number: "T-BLD",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static U: CardDef = CardDef {
        number: "T-U",
        name: "Undercard",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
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
    fn cost_reduced_with_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLU_TAMER]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, &["T-BLT"]));
        assert_eq!(reduction(&g), 1);
    }

    // [Main]: strip the top 2 digivolution cards off a 3-card stack (top + 2 under), reducing it to 0
    // digivolution cards, THEN it becomes eligible to be returned to hand.
    #[test]
    fn main_strips_then_returns_stripped_to_hand() {
        let reg = Registry::new(vec![&CARD, &BLU_DIGI, &U, &TOP]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-099".into()];
        g.players[0].battle.push(inst(1, &["T-BLD"])); // §4-22 colour
        // opponent Digimon: TOP over 2 digivolution cards → 2 digivolution cards.
        g.players[1].battle.push(inst(10, &["T-U", "T-U", "T-TOP"]));
        let hand_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // It was stripped to 0 digivolution cards, then returned to hand.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "stripped Digimon returned to hand"
        );
        assert_eq!(
            c.players[1].hand.len(),
            hand_before + 1,
            "the top card returned to owner's hand"
        );
        // The 2 stripped digivolution cards went to the trash.
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-U").count(),
            2,
            "2 digivolution cards trashed"
        );
    }

    // [Main]: a Digimon that still HAS digivolution cards after the strip (started with 4) is NOT a
    // return target; a separately-already-bare Digimon IS.
    #[test]
    fn main_return_only_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &BLU_DIGI, &U, &TOP]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-099".into()];
        g.players[0].battle.push(inst(1, &["T-BLD"]));
        // iid 10: TOP over 4 digivolution cards → after −3 still has 1 → NOT returnable.
        g.players[1]
            .battle
            .push(inst(10, &["T-U", "T-U", "T-U", "T-U", "T-TOP"]));
        // iid 11: a bare Digimon (no digivolution cards) → returnable.
        g.players[1].battle.push(inst(11, &["T-TOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // step1 trash: target iid 10 (the stacked one).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&10) && options.contains(&11) =>
                {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // step2 return: only iid 11 should be eligible (10 still has 1 digivolution card).
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&11) && !options.contains(&10),
                        "only the bare one is returnable"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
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
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the still-stacked one stays"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the bare one returned to hand"
        );
    }

    // The step-1 strip is BLOCKED (the target's stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so the 2-under-card target is NOT bare when the
    // return pool is read: only the genuinely bare Digimon is offered and returned.
    #[test]
    fn blocked_strip_leaves_the_target_out_of_the_return_pool() {
        let reg = Registry::new(vec![&CARD, &BLU_DIGI, &U, &TOP]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-099".into()];
        g.players[0].battle.push(inst(1, &["T-BLD"]));
        let mut shielded = inst(10, &["T-U", "T-U", "T-TOP"]); // 2 dv cards, trash-shielded
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(11, &["T-TOP"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut return_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // step 1: strip the shielded one.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // step 2: the return pool.
                DecisionKind::ChooseDigimon { options, .. } => {
                    return_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            return_options,
            Some(vec![11]),
            "only the genuinely bare Digimon is in the return pool"
        );
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the shielded one stays on the field");
        assert_eq!(
            shielded.stack().len(),
            3,
            "the strip was blocked — both dv cards remain"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the bare one returned to hand"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "nothing was trashed off the shielded stack"
        );
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLU_DIGI, &TOP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BLD"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-TOP"])); // bare opponent Digimon (the intended return target)
        g.players[0].security = vec!["BT11-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // The attacker (iid 1) is ALSO a bare opponent Digimon, so it appears in both the
                // strip and the return pools — drive both picks deterministically onto iid 10.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] ran the [Main] (the bare Digimon got returned)"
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
            colors: &[Color::Blue],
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
        g.players[0].hand = vec!["BT11-099".into()];
        // Also the §4-22 colour source. No other card is on either board, so the `[Main]` effect
        // finds no target and the only thing this test can be measuring is the cost.
        g.players[0].battle.push(inst(1, &["T-CTAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (6 - 1), "printed 6 − 1 paid");
    }
    // Regression: "a blue Tamer in play" is the Tamer's CURRENT colour. A
    // printed-white Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer, so
    // the use cost drops by 1 — asserted on memory after a real `UseOption`. (The printed read
    // answered "white" and charged the full 6.)
    #[test]
    fn use_cost_is_reduced_by_a_tamer_that_is_blue_only_by_effect() {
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
        g.players[0].hand = vec!["BT11-099".into()];
        // The recoloured Tamer is also the §4-22 colour source (the Use gate reads effective
        // colours), so the only thing this test can be measuring is the card's own reduction.
        let mut tamer = inst(1, &["T-OTAM"]);
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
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
            10 - (6 - 1),
            "the Tamer is blue NOW ⇒ printed 6 − 1 paid"
        );
    }
}
