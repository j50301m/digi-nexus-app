//! BT3-100 Death Parade Blaster（デスペラードブラスター） — Blue Option, play cost 3.
//! Effect: [Main] Trash up to 2 digivolution cards from the bottom of all of your opponent's
//!           Digimon. Then, if you have a green Digimon in play, suspend 1 of your opponent's
//!           Digimon with no digivolution cards.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! References: §15-8-3-7, §3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_100::SUSPEND_PICK;

fn main_blast(ctx: &Ctx) -> RunResult {
    // Step 1: trash up to 2 from the bottom of EVERY opponent Digimon (mass, no choice).
    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: Declared::UpTo(2),
    })
    .into_ops();
    if ops.is_empty() {
        // No opponent Digimon ⇒ nothing to trim, and the "Then" clause has no candidate either.
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        suspend_one_bare(ctx)
    }))
}

/// "Then, if you have a green Digimon in play, suspend 1 of your opponent's Digimon with no
/// digivolution cards" — both the gate and the candidate set are read on the board as it stands
/// when this step resolves.
fn suspend_one_bare(ctx: &Ctx) -> RunResult {
    let has_green = !ctx
        .all_digimons(Filter::your_digimon().color(Color::Green))
        .is_empty();
    if !has_green {
        return Ok(Outcome::Nothing);
    }
    let candidates = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(candidates, 1, 1, &SUSPEND_PICK)?
            .first()
        {
            Some(target) => Outcome::Sequence(vec![Op::Suspend {
                iid: target.clone(),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT3-100",
    name: "デスペラードブラスター",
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
                "[Main] Trash up to 2 digivolution cards from the bottom of all of your opponent's Digimon. Then, if you have a green Digimon in play, suspend 1 of your opponent's Digimon with no digivolution cards.",
                "【メイン】相手のデジモン全ての進化元を、下から2枚まで破棄する。その後、緑の自分のデジモンがいるとき、進化元を持たない相手のデジモン1体をレストさせる。",
                "【主要】將對方全體數碼寶貝的進化元卡，從最下面廢除至多2張。之後，場上存在我方綠色數碼寶貝時，使對方1隻未持有進化元的數碼寶貝休息。",
                "【主要】丢弃对方所有数码宝贝最下方的2张进化源。此后，当我方场上存在绿色的数码宝贝时，将对方1只没有进化源的数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_blast(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_blast(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_SRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Blue Source",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // One opponent Digimon's trim is BLOCKED (its stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it still has its 2 digivolution cards when the
    // "Then" clause resolves. The continuation reads the real board: the shielded one is NOT
    // offered as a "no digivolution cards" candidate; only the genuinely bare one is.
    #[test]
    fn blocked_trim_leaves_the_target_out_of_the_suspend_pool() {
        let reg = Registry::new(vec![&CARD, &TOP, &EGG, &MID, &GREEN, &BLUE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT3-100".into()];
        g.players[0].battle.push(inst(20, &["T-GREEN"]));
        g.players[0].battle.push(inst(21, &["T-BSRC"]));
        // Opponent A: 2 digivolution cards, shielded → keeps both.
        let mut shielded = inst(10, &["T-EGG", "T-MID", "T-TOP"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        // Opponent B: genuinely bare.
        g.players[1].battle.push(inst(11, &["T-TOP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![11],
                    "only the genuinely bare Digimon is offered — the shielded one kept its cards"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let c = e.committed();
        let a = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            a.stack().len(),
            3,
            "the trim was blocked — both digivolution cards remain"
        );
        assert!(!a.suspended, "the shielded Digimon was not suspended");
        let b = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert!(b.suspended, "the bare Digimon was suspended");
    }

    // [Main] with a green Digimon: trim every opponent Digimon's bottom 2 digivolution cards, then
    // suspend 1 opponent Digimon left with no digivolution cards after the trim.
    #[test]
    fn main_trims_all_then_suspends_a_stripped_one() {
        let reg = Registry::new(vec![&CARD, &TOP, &EGG, &MID, &GREEN, &BLUE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT3-100".into()];
        g.players[0].battle.push(inst(20, &["T-GREEN"])); // green → the "Then" clause is on
        g.players[0].battle.push(inst(21, &["T-BSRC"])); // §4-22 blue colour for using this option
        // Opponent A: 2 digivolution cards (EGG, MID under TOP) → ends with 0 after trim (a target).
        g.players[1]
            .battle
            .push(inst(10, &["T-EGG", "T-MID", "T-TOP"]));
        // Opponent B: 3 digivolution cards → ends with 1 (NOT a target).
        g.players[1]
            .battle
            .push(inst(11, &["T-EGG", "T-MID", "T-MID", "T-TOP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    options.contains(&10) && !options.contains(&11),
                    "only the one left bare by the trim"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        // iid 10 lost its 2 bottom digivolution cards (now just T-TOP) and is suspended.
        let a = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            a.stack(),
            vec!["T-TOP".to_string()],
            "trimmed to the top only"
        );
        assert!(a.suspended, "the stripped Digimon was suspended");
        // iid 11 lost 2 bottom cards, keeps 1 digivolution card, NOT suspended.
        let b = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert_eq!(b.stack(), vec!["T-MID".to_string(), "T-TOP".to_string()]);
        assert!(
            !b.suspended,
            "still had a digivolution card → not a suspend target"
        );
    }

    // effect[1] [Security]: activates the same trim-then-suspend body from the security stack.
    #[test]
    fn security_trims_all_then_suspends_a_stripped_one() {
        let reg = Registry::new(vec![&CARD, &TOP, &EGG, &MID, &GREEN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(20, &["T-GREEN"])); // green → the "Then" clause is on
        g.players[1]
            .battle
            .push(inst(1, &["T-EGG", "T-MID", "T-TOP"])); // attacker: ends with 0 after trim
        g.players[0].security = vec!["BT3-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let a = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert_eq!(
            a.stack(),
            vec!["T-TOP".to_string()],
            "trimmed to the top only via [Security]"
        );
        assert!(a.suspended, "the stripped Digimon was suspended");
    }

    // No green Digimon: the trim still happens, but the "Then" suspend clause is skipped entirely.
    #[test]
    fn main_without_green_only_trims() {
        let reg = Registry::new(vec![&CARD, &TOP, &EGG, &MID, &BLUE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT3-100".into()];
        g.players[0].battle.push(inst(21, &["T-BSRC"])); // blue colour, no green
        g.players[1]
            .battle
            .push(inst(10, &["T-EGG", "T-MID", "T-TOP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle,
            "no green → no suspend decision"
        );
        let c = e.committed();
        let a = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(a.stack(), vec!["T-TOP".to_string()], "trimmed");
        assert!(!a.suspended, "no suspend without a green Digimon");
    }
}
