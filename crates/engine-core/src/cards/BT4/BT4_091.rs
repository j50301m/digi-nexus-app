//! BT4-091 Chaosmon: Valdur Arm（カオスモン：ヴァロドゥルアーム） — White Digimon, Lv.7, DP 14000, play cost 15, Mega, [Unique], Vaccine.
//! Digivolve: cost 6 from a Lv.6 green OR yellow source.
//! Effect: [When Digivolving] Activate the following effect twice.
//!         ・1 of your opponent's Digimon gets -7000 DP for the turn.
//!         [On Deletion] Gain 3 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - M12 digivolve line: a colour list in ONE requirement slot is an OR (Q2965,), so this is
//!   TWO single-colour `DigivolveReq` lines (Green, Yellow), not one `colors: &[Green, Yellow]` AND —
//!   a mono-green OR mono-yellow Lv.6 source qualifies (not DNA; one source).
//! - effect[0]: apply the first -7000 before choosing the second target. Q1244 permits the
//!   same target; Q1245 keeps both activations inside this effect. No pending effect or
//!   DP-zero rule check runs between them; both labeled choices remain independent.
//! - effect[1] `[On Deletion]`: gain 3 memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_091::MINUS_FIRST;
use crate::decision::prompt::catalog::bt4_091::MINUS_SECOND;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_FIRST)? {
        Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid,
                delta: -7000,
                duration: Duration::ThisTurn,
            }],
            |ctx, _| second_reduction(ctx),
        ))
    } else {
        second_reduction(ctx)
    }
}

fn second_reduction(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_SECOND)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -7000,
        duration: Duration::ThisTurn,
    }]))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 3,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-091",
    name: "カオスモン：ヴァロドゥルアーム",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::UNIQUE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 3 memory.",
                "【消滅時】メモリーを+3する。",
                "【消滅時】記憶體+3。",
                "【消灭时】内存值+3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Activate the following effect twice.・1 of your opponent's Digimon gets -7000 DP for the turn.",
                "【進化時】以下の効果を2回発揮する。・このターンの間、相手のデジモン1体のDPを-7000する。",
                "【進化時】發揮以下效果2次。・此回合內，對方1隻數碼寶貝的DP值-7000。",
                "【进化时】发动2次以下效果。\n・本回合中，对方1只数码宝贝的DP-7000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_YELLOW_L6: CardDef = CardDef {
        number: "T-GY6",
        name: "GreenYellow6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static GREEN_ONLY_L6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static YELLOW_ONLY_L6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yellow6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Red Lv.6 — reused below as the "neither colour" negative case (OPP is also the [On Deletion]
    // battle target, so it's already a Lv.6 field-legal Digimon def).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A p1-controlled [Main] option that deletes 1 of p1's OPPONENT's (p0's) Digimon — drives the
    // [On Deletion].
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M12 (Q2965): a colour list in ONE requirement slot is an OR, so a mono-green Lv.6
    // OR a mono-yellow Lv.6 source EACH satisfy the line on their own; a Lv.6 source with neither
    // colour does not. (A green+yellow source also qualifies — trivially, through either branch.)
    #[test]
    fn multi_color_digivolve_is_an_or_either_colour_alone_qualifies() {
        let reg = Registry::new(vec![
            &CARD,
            &GREEN_YELLOW_L6,
            &GREEN_ONLY_L6,
            &YELLOW_ONLY_L6,
            &OPP,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-GY6"])); // green+yellow ⇒ qualifies
        g.players[0].battle.push(stack_of(2, &["T-G6"])); // green only ⇒ qualifies (OR)
        g.players[0].battle.push(stack_of(3, &["T-Y6"])); // yellow only ⇒ qualifies (OR)
        g.players[0].battle.push(stack_of(4, &["T-OPP"])); // red only ⇒ no
        g.players[0].hand = vec!["BT4-091".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "green+yellow source satisfies the line"
        );
        assert!(
            sim.can_digivolve(0, 0, 2),
            "green-only source qualifies on its own (OR, Q2965)"
        );
        assert!(
            sim.can_digivolve(0, 0, 3),
            "yellow-only source qualifies on its own (OR, Q2965)"
        );
        assert!(
            !sim.can_digivolve(0, 0, 4),
            "a source with neither green nor yellow does not qualify"
        );
    }

    // [When Digivolving]: activate twice — pick the SAME 12000 Digimon both times → -14000 → deleted
    // by §17 (DP ≤ 0). Proves the two-pick "twice" shape + Q1244 (same target allowed).
    #[test]
    fn digivolving_twice_same_target_stacks_to_minus_14000() {
        static LOW: CardDef = CardDef {
            number: "T-LOW",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        for opponent in [&OPP, &LOW] {
            let reg = Registry::new(vec![&CARD, &GREEN_YELLOW_L6, opponent]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(stack_of(1, &["T-GY6"])); // green+yellow Lv.6 source
            g.players[0].hand = vec!["BT4-091".into()];
            g.players[0].deck = vec![opponent.number.into()]; // registered §8-1-3 draw
            g.players[1].battle.push(stack_of(10, &[opponent.number])); // 12000 — sole target
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            // Two forced single-target picks (sole opponent Digimon both times).
            while r == StepResult::AwaitDecision {
                if e.decision().unwrap().prompt.label.as_ref() == Some(&MINUS_SECOND) {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 10),
                        (opponent.dp.test_value() - 7000).max(0)
                    );
                    assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
                }
                r = e.answer_choice(Answer::Iids(vec![10]));
            }
            let c = e.committed();
            // -7000 twice = -14000 → 12000 - 14000 ≤ 0 → deleted by the §17 rule check.
            assert!(
                !c.players[1].battle.iter().any(|i| i.iid == 10),
                "stacked -14000 deleted it"
            );
        }
    }

    // [On Deletion]: gain 3 memory when Valdur Arm is deleted by an opponent's effect.
    #[test]
    fn on_deletion_gains_three_memory() {
        let reg = Registry::new(vec![&CARD, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 uses an option to delete p0's Valdur Arm
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -2; // 2 on p1's side
        g.players[0].battle.push(stack_of(1, &["BT4-091"])); // p0's Valdur Arm (sole p1-opponent)
        g.players[1].hand = vec!["T-KILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            3,
            "[On Deletion] gained 3 memory for Valdur Arm's owner"
        );
    }
}
