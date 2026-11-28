//! BT14-004 Tanemon（タネモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Bulb].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When one of your effects suspends a Tamer, this Digimon gets
//!            +2000 DP for the turn.
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_your_effect_suspends_tamer(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_tamer && m.by_effect)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-004",
    name: "タネモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your effects suspends a Tamer, this Digimon gets +2000 DP for the turn.",
            "【自分のターン】［ターンに1回］自分の効果でテイマーがレストしたとき、ターン終了まで、このデジモンをDP+2000。",
            "【我方回合】［每回合1次］馴獸師因我方效果休息時，在回合結束前，此數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当驯兽师因我方的效果而转换为休息状态时，直到回合结束为止，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_your_effect_suspends_tamer(ctx),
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] suspends the Tamer at iid 3 BY EFFECT.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(3),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] your effect suspends a Tamer → the carrier (iid 1) gets +2000 DP.
    #[test]
    fn plus_2000_when_your_effect_suspends_a_tamer() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-004", "T-HOST"])); // carrier
        g.players[0].battle.push(stack_of(2, &["T-SUS"])); // the suspender
        g.players[0].battle.push(stack_of(3, &["T-TMR"])); // the Tamer (suspend target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            3000 + 2000,
            "carrier +2000"
        );
    }

    // Negative: your effect suspends a DIGIMON (not a Tamer) → no buff.
    #[test]
    fn no_buff_when_suspending_a_digimon() {
        // Reuse SUSPENDER but target a Digimon at iid 3.
        static OTHER_DIGI: CardDef = CardDef {
            number: "T-ODG",
            name: "OtherDigi",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &OTHER_DIGI, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-004", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-SUS"]));
        g.players[0].battle.push(stack_of(3, &["T-ODG"])); // a Digimon, not a Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            3000,
            "suspending a Digimon → no buff"
        );
    }
}
