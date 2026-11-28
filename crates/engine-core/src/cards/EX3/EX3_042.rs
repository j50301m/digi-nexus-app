//! EX3-042 Toropiamon（トロピアモン） — Digimon / Green / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus / [Vegetation].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect] [When Digivolving] If this Digimon is suspended, suspend 1 of your opponent's Digimon.
//! [Inherited] [Your Turn][Once Per Turn] When an effect suspends one of your Digimon, suspend 1 of
//!            your opponent's Digimon.
//! [Security] (none)
//!
//! References: Q3416, §8-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_042::SUSPEND_OPP;

fn suspend_one_opponent(ctx: &Ctx) -> RunResult {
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

/// `[When Digivolving]`: if this Digimon is suspended, suspend 1 opponent Digimon.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !is_suspended(ctx.game, me) {
        return Ok(Outcome::Nothing); // "If this Digimon is suspended"
    }
    suspend_one_opponent(ctx)
}

/// inherited `[Your Turn][OPT]`: when an effect suspends one of your Digimon, suspend 1 opp Digimon.
fn on_ally_effect_suspended(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_digimon
            && m.by_effect
            && ctx.game.turn() == ctx.controller
    }) {
        return Ok(Outcome::Nothing);
    }
    suspend_one_opponent(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX3-042",
    name: "トロピアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect suspends one of your Digimon, suspend 1 of your opponent's Digimon.",
                "【自分のターン】［ターンに1回］自分のデジモンが効果でレストしたとき、相手のデジモン1体をレストさせる。",
                "【我方回合】［每回合1次］我方的數碼寶貝因效果而休息時，使對方1隻數碼寶貝休息。",
                "【我方的回合】[每回合1次]当我方的数码宝贝因效果转换为休息状态时，将对方的1只数码宝贝转换为休息状态。",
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
                "[When Digivolving] If this Digimon is suspended, suspend 1 of your opponent's Digimon.",
                "【進化時】このデジモンがレスト状態のとき、相手のデジモン1体をレストさせる。",
                "【進化時】此數碼寶貝在休息狀態時，使對方1隻數碼寶貝休息。",
                "【进化时】当此数码宝贝处于休息状态时，将对方的1只数码宝贝转换为休息状态。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_ally_effect_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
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
                    let t = ctx.pick_digimon_prompt(
                        crate::FilterData::your_digimon().exclude(ctx.self_iid.clone()),
                        false,
                        &PromptRef::position(0),
                    )?;
                    Ok(match t {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Suspend { iid }])
                        }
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

    // [When Digivolving] onto a SUSPENDED source → Toropiamon is suspended (§8-1) → suspend 1 opponent.
    #[test]
    fn when_digivolving_while_suspended_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G4"], true)); // a SUSPENDED Lv.4 green source
        g.players[0].hand = vec!["EX3-042".into()];
        g.players[0].deck = vec!["T-G4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // an unsuspended opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "opponent Digimon suspended"
        );
    }

    // [When Digivolving] onto an UNSUSPENDED source → the condition fails → no suspend.
    #[test]
    fn when_digivolving_while_unsuspended_does_nothing() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // an UNSUSPENDED source
        g.players[0].hand = vec!["EX3-042".into()];
        g.players[0].deck = vec!["T-G4".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "unsuspended → no prompt");
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "opponent unaffected"
        );
    }

    // Inherited [Your Turn][OPT]: an effect suspends one of your Digimon → suspend 1 opponent Digimon.
    #[test]
    fn inherited_ally_effect_suspend_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX3-042", "T-CAR"], false)); // Toropiamon buried → inherited live
        g.players[0].battle.push(inst(2, &["T-CAR"], false)); // the own Digimon to be effect-suspended
        g.players[0].battle.push(inst(3, &["T-SUS"], false)); // the effect-suspender
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opponent target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&2) && !options.contains(&10) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "opponent suspended by the inherited box"
        );
    }
}
