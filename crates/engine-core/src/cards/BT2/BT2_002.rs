//! BT2-002 DemiVeemon（チビモン） — Blue Digi-Egg, Lv.2, In-Training, [Baby Dragon].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main
//!            phase, it gets +1000 DP for the turn.
//! Security: (none)

use crate::cards::prelude::*;

fn on_unsuspend_main(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Main {
        return Ok(Outcome::Nothing); // "[Your Turn] … during your main phase"
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "When THIS Digimon becomes unsuspended"
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-002",
    name: "チビモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main phase, it gets +1000 DP for the turn.",
            "【自分のターン】［ターンに1回］このデジモンがメインフェイズでアクティブになったとき、このターンの間、このデジモンのDPを+1000する。",
            "【我方回合】［每回合1次］此數碼寶貝在主要階段為活動狀態時，在這個回合，此數碼寶貝的DP值+1000。",
            "【我方的回合】［每回合1次］当此数码宝贝在主要阶段中转换为活跃状态时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_unsuspend_main(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.3 top so DemiVeemon sits under it as an inherited card.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] card that unsuspends a chosen Digimon (drives the V4 broadcast).
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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

    // Unsuspending the carrier in the main phase → +1000 DP for the turn.
    #[test]
    fn plus_1000_on_unsuspend_during_main() {
        let reg = Registry::new(vec![&CARD, &TOP, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["BT2-002", "T-TOP"], true), // carrier, suspended → unsuspends
            inst(2, &["T-UNS"], false),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 4000); // 3000 + 1000
    }

    // Unsuspending OUTSIDE the main phase (Unsuspend phase) does NOT grant the buff.
    #[test]
    fn no_bonus_when_unsuspended_outside_main() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; passing to p0 runs p0's unsuspend phase
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT2-002", "T-TOP"], true)];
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
        assert_eq!(crate::effective_dp(c, &reg, 1), 3000); // unsuspended in Unsuspend phase ⇒ no buff
    }
}
