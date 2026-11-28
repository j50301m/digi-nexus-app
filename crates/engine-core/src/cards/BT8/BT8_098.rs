//! BT8-098 Innocence Blizzard（イノセンスブリザード） — Blue Option, play cost 3.
//! Effect: [Main] Trash the bottom digivolution card of all of your opponent's Digimon. Then, up to 3
//!         of your opponent's Digimon with no digivolution cards can't attack or block until the end
//!         of your opponent's next turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! References: Q1777, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_098::RESTRICT_PICK;

fn main_innocence_blizzard(ctx: &Ctx) -> RunResult {
    // Step 1: "Trash the bottom digivolution card of ALL of your opponent's Digimon" (1 each; a
    // no-op for a bare one).
    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: Declared::Fixed(1),
    })
    .into_ops();
    if ops.is_empty() {
        // No opponent Digimon: nothing to trash and no restriction candidate either.
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        restrict_bare(ctx)
    }))
}

/// "Then, up to 3 of your opponent's Digimon with NO digivolution cards can't attack or block until
/// the end of your opponent's next turn" — the pool is read on the board as it stands after the mass
/// trash (Q1777: eligible = no digivolution cards when this step resolves). "up to 3" → label-only
/// mass pick.
fn restrict_bare(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    let ops: Vec<Op> = ctx
        .pick_from_iids_prompt(pool, 0, 3, &RESTRICT_PICK)?
        .into_iter()
        .flat_map(|iid| {
            [
                Op::Restrict {
                    iid: iid.clone(),
                    restriction: Restriction::Attack,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                },
                Op::Restrict {
                    iid,
                    restriction: Restriction::Block,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                },
            ]
        })
        .collect();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-098",
    name: "イノセンスブリザード",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
                "[Main] Trash the bottom digivolution card of all of your opponent's Digimon. Then, up to 3 of your opponent's Digimon with no digivolution cards can't attack or block until the end of your opponent's next turn.",
                "【メイン】相手のデジモン全ての進化元を、下から1枚破棄する。その後、次の相手のターン終了時まで、進化元を持たない相手のデジモン3体まではアタックとブロックができない。",
                "【主要】從最下面廢除對方全體數碼寶貝的進化元卡1張。之後，在下一個對方回合結束前，對方至多3隻未持有進化元的數碼寶貝無法攻擊和格擋。",
                "【主要】丢弃对方所有数码宝贝最下方的1张进化源。此后，直到下个对方的回合结束时为止，对方最多3只没有进化源的数码宝贝无法进行攻击和阻挡。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_innocence_blizzard(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_innocence_blizzard(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLU: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Oppegg",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::ABSENT,
        play_cost: CardNumber::ABSENT,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trash the bottom dig card of every opponent Digimon; iid 10 (top OPP over EGG) loses
    // its EGG and ends with NO dig cards → eligible for the restriction. iid 11 (bare) is already
    // no-dig-card. Restrict both.
    #[test]
    fn main_trashes_bottoms_then_restricts_no_dig_card_digimon() {
        let reg = Registry::new(vec![&CARD, &BLU, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-BLU"]));
        g.players[0].hand = vec!["BT8-098".into()];
        g.players[1].battle.push(inst(10, &["T-EGG", "T-OPP"])); // EGG (bottom) under OPP top
        g.players[1].battle.push(inst(11, &["T-OPP"])); // already no dig cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // After the mass trash, BOTH 10 (EGG trashed) and 11 have no dig cards.
                    assert!(
                        options.contains(&10) && options.contains(&11),
                        "both have no dig cards post-trash"
                    );
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The EGG was trashed off iid 10 (its stack is now just the OPP top).
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(d10.stack().len(), 1, "EGG (bottom dig card) trashed");
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
        // Both are restricted from attacking AND blocking.
        for iid in [10, 11] {
            let mods = crate::collect_modifiers(c, &reg, iid);
            assert!(
                mods.contains(&Modifier::Restrict(Restriction::Attack)),
                "iid {iid} can't attack"
            );
            assert!(
                mods.contains(&Modifier::Restrict(Restriction::Block)),
                "iid {iid} can't block"
            );
        }
    }

    // [Main] Q1777: a Digimon that STILL has dig cards after the mass trash is NOT eligible for the
    // restriction (only "Digimon with no digivolution cards").
    #[test]
    fn main_digimon_with_remaining_dig_cards_not_restrictable() {
        let reg = Registry::new(vec![&CARD, &BLU, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-BLU"]));
        g.players[0].hand = vec!["BT8-098".into()];
        // 3-deep: EGG (bottom) + OPP + OPP-top. Trashing the bottom (EGG) still leaves 1 dig card.
        g.players[1]
            .battle
            .push(inst(10, &["T-EGG", "T-OPP", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&10),
                        "iid 10 still has a dig card → not eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "not restricted"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-EGG"),
            "still trashed the bottom dig card"
        );
    }

    // The step-1 trash on iid 10 is BLOCKED (its stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it STILL has its EGG when the "no digivolution
    // cards" pool is read; only the genuinely bare iid 11 is offered and restricted.
    #[test]
    fn blocked_bottom_trash_leaves_the_target_out_of_the_restrict_pool() {
        let reg = Registry::new(vec![&CARD, &BLU, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-BLU"]));
        g.players[0].hand = vec!["BT8-098".into()];
        let mut shielded = inst(10, &["T-EGG", "T-OPP"]); // 1 dig card, trash-shielded
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(11, &["T-OPP"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut offered = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = Some(options.clone());
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            Some(vec![11]),
            "only the genuinely bare Digimon is in the restrict pool"
        );
        let c = e.committed();
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(d10.stack().len(), 2, "the shielded EGG was NOT trashed");
        assert!(
            !crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the shielded Digimon (still 1 dig card) was NOT restricted"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the bare Digimon was restricted"
        );
    }

    // [Security] activates the [Main].
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLU, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, &["T-BLU"]));
        g.players[0].security = vec!["BT8-098".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // p1 Digimon, no dig cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "[Security] [Main] restricted attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "[Security] [Main] restricted block"
        );
    }
}
