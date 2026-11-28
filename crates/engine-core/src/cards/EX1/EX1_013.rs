//! EX1-013 Veemon（ブイモン） — Digimon / Blue / Lv.3 / DP 2000 / play cost 3 / Rookie / Free / [Mini Dragon].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main
//!            phase, gain 1 memory.
//! Security: (none)
//!
//! References: Q3203.

use crate::cards::prelude::*;

fn inherited_unsuspend_gain(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Your Turn] … during your main phase" — your turn AND the main phase.
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Main {
        return Ok(Outcome::Nothing);
    }
    // "When THIS Digimon becomes unsuspended" — the broadcast event must name this carrier.
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-013",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main phase, gain 1 memory.",
            "【自分のターン】[ターンに1回]このデジモンがメインフェイズでアクティブになったとき、メモリーを+1する。",
            "【我方回合】［每回合1次］此數碼寶貝在主要階段為活動狀態時，記憶體+1。",
            "【我方的回合】[每回合1次]此数码宝贝在主要阶段中转换为活跃状态时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_unsuspend_gain(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Main] effect that unsuspends iid 1 (the suspended host carrying Veemon) — drives the trigger.
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn] main-phase unsuspend of the host carrying Veemon → controller gains 1 memory.
    #[test]
    fn gains_memory_on_main_phase_unsuspend() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0; // controller's own turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // Host (iid 1) carries Veemon as a digivolution card and starts SUSPENDED.
        g.players[0]
            .battle
            .push(inst(1, &["EX1-013", "T-HOST"], true));
        g.players[0].battle.push(inst(2, &["T-UNS"], false)); // the unsuspender
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "controller gained 1 memory on the main-phase unsuspend"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the host is now unsuspended"
        );
    }

    // Negative: on the OPPONENT's turn the [Your Turn] gate blocks the memory gain.
    #[test]
    fn no_gain_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → [Your Turn] gate blocks
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -2; // memory on p1's side so p1 may act
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX1-013", "T-HOST"], true));
        g.players[1].battle.push(inst(2, &["T-UNS"], false));
        // Retarget the unsuspender at p1's own suspended Digimon is unnecessary — the gate is turn-based;
        // p1 unsuspending p0's host still must not gain memory for p0 (it is not p0's turn).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory,
            -2,
            "no memory gain — it is not the controller's turn"
        );
    }
}
