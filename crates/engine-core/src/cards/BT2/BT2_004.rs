//! BT2-004 Argomon（アルゴモン） — Green Digi-Egg, Lv.2, In-Training, [Mutant].
//! Effect: (none)
//! Inherited: [Your Turn] When this Digimon becomes unsuspended during your unsuspend phase, gain 1
//!            memory.
//! Security: (none)

use crate::cards::prelude::*;

fn on_unsuspend_phase(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Unsuspend {
        return Ok(Outcome::Nothing); // "[Your Turn] … during your unsuspend phase"
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "When THIS Digimon becomes unsuspended"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-004",
    name: "アルゴモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon becomes unsuspended during your unsuspend phase, gain 1 memory.",
            "【自分のターン】このデジモンがアクティブフェイズでアクティブになったとき、メモリーを+1する。",
            "【我方回合】此數碼寶貝在活動階段為活動狀態時，記憶體+1。",
            "【我方的回合】当此数码宝贝在激活阶段中转换为活跃状态时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_unsuspend_phase(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.3 top so Argomon sits under it as an inherited card.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] card that unsuspends a chosen Digimon (drives the V4 broadcast in the Main phase).
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The turn-start unsuspend phase unsuspends the carrier → gain 1 memory.
    #[test]
    fn gains_memory_on_unsuspend_phase() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; passing to p0 runs p0's unsuspend phase
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT2-004", "T-TOP"], true)]; // suspended → unsuspends
        g.players[0].security = vec!["T-TOP".into()];
        g.players[1].battle = vec![inst(2, &["T-TOP"], false)];
        g.players[1].security = vec!["T-TOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end p1's turn → p0's unsuspend phase unsuspends the carrier
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.turn, 0);
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        // memory is p0-signed; p0 starts its turn with the carry-over, then gains 1 from the egg.
        assert!(
            c.memory >= 1,
            "the carrier's unsuspend in the unsuspend phase gained 1 memory"
        );
    }

    // Unsuspending OUTSIDE the unsuspend phase (an effect-driven Main-phase unsuspend) does NOT
    // trigger the gain.
    #[test]
    fn no_memory_when_unsuspended_outside_unsuspend_phase() {
        let reg = Registry::new(vec![&CARD, &TOP, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["BT2-004", "T-TOP"], true), // carrier, suspended → unsuspended by Unsmon
            inst(2, &["T-UNS"], false),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(
            c.memory, 3,
            "unsuspended in the Main phase ⇒ no memory gain"
        );
    }
}
