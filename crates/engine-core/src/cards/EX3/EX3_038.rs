//! EX3-038 Pomumon（ポームモン） — Digimon / Green / Lv.3 / DP 2000 / play cost 3 / Rookie / Data / [Vegetation].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect] [Your Turn] When an effect suspends this Digimon, suspend 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3415, §1-3-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_038::SUSPEND_OPP;

/// `[Your Turn]` self box: when an EFFECT suspends this Digimon, suspend 1 opponent Digimon.
fn on_self_effect_suspended(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        Some(m.iid.clone()) == ctx.self_iid.clone()
            && m.by_effect
            && ctx.game.turn() == ctx.controller
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_OPP,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-038",
    name: "ポームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When an effect suspends this Digimon, suspend 1 of your opponent's Digimon.",
            "【自分のターン】このデジモンが効果でレストしたとき、相手のデジモン1体をレストさせる。",
            "【我方回合】此數碼寶貝因效果而休息時，使對方1隻數碼寶貝休息。",
            "【我方的回合】当此数码宝贝因效果转换为休息状态时，将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_self_effect_suspended(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] effect-suspender: suspends one of the controller's chosen Digimon (a `by_effect`
    // `Op::Suspend`), so Pomumon's trigger sees `by_effect: true`.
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
                    let t = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn]: an effect suspends Pomumon → it suspends 1 unsuspended opponent Digimon.
    #[test]
    fn effect_suspend_of_self_suspends_one_opponent() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-038"], false)); // Pomumon (the effect-suspend target)
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // the effect-suspender
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // an unsuspended opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the suspender picks Pomumon
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // Pomumon suspends the opponent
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Pomumon suspended by the effect"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended by Pomumon"
        );
    }

    // The trigger is EFFECT-scoped: an attack-declaration suspend of Pomumon (`by_effect: false`)
    // must NOT fire the box.
    #[test]
    fn attack_suspend_of_self_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Pomumon attacks the player → it suspends on declaration (`by_effect: false`).
        let mut atk = inst(1, &["EX3-038"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-OPP".into()];
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // an opponent Digimon that must stay unsuspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "an attack-declaration suspend (not an effect) must not trigger Pomumon"
        );
    }
}
