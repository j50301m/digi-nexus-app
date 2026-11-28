//! EX3-040 Parasaurmon（パラサウモン） — Digimon / Green / Lv.4 / DP 4000 / play cost 5 / Champion / Virus / [Dinosaur].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect] [Your Turn] When you would play a green Digimon card, by suspending this Digimon, reduce
//!            the cost by 1.
//! [Inherited] [Your Turn][Once Per Turn] When an effect suspends one of your Digimon, suspend 1 of
//!            your opponent's Digimon.
//! [Security] (none)
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_040::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex3_040::SUSPEND_OPP;

/// `[Your Turn]`: when you would play a GREEN Digimon card, by suspending this Digimon, reduce the
/// play cost by 1.
static GREEN_PLAY_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller
            || !own_play_matches(ctx, None, |d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Green)
            })
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(1)),
    }),
};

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
    number: "EX3-040",
    name: "パラサウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you would play a green Digimon card, by suspending this Digimon, reduce the cost by 1.",
                "【自分のターン】緑の自分のデジモンカードが登場するとき、このデジモンをレストさせることで、支払う登場コスト-1。",
                "【我方回合】我方綠色的數碼寶貝卡登場時，使此數碼寶貝休息，耗費登場消耗值-1。",
                "【我方的回合】当我方的绿色数码宝贝卡牌将要登场时，可将此数码宝贝转换为休息状态，并使需支付的登场费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &GREEN_PLAY_DISCOUNT_STAGES,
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

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A carrier top (Parasaurmon buried → its inherited box is live).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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
    // A [Main] effect-suspender that suspends a chosen own Digimon (a `by_effect` suspend).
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

    // [Your Turn]: playing a green Digimon → suspend Parasaurmon to pay 4 − 1 = 3.
    #[test]
    fn green_play_discount_by_suspending_self() {
        let reg = Registry::new(vec![&CARD, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-040"], false));
        g.players[0].hand = vec!["T-G3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 10 - 3, "paid 4 − 1 = 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "self suspended (the cost)"
        );
    }

    // A BLUE Digimon play does not offer the discount (colour gate).
    #[test]
    fn blue_play_not_reduced() {
        let reg = Registry::new(vec![&CARD, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-040"], false));
        g.players[0].hand = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no green → no discount prompt");
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 10 - 4, "full cost 4 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "self not suspended"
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
        // Parasaurmon buried (its inherited box is live).
        g.players[0]
            .battle
            .push(inst(1, &["EX3-040", "T-CAR"], false));
        // A separate own Digimon to be effect-suspended.
        g.players[0].battle.push(inst(2, &["T-CAR"], false));
        // The effect-suspender.
        g.players[0].battle.push(inst(3, &["T-SUS"], false));
        // An unsuspended opponent Digimon (the target).
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&2) && !options.contains(&10) =>
                {
                    e.answer_choice(Answer::Iids(vec![2])) // the suspender picks own Digimon 2
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // Parasaurmon's inherited box suspends opponent 10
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
            "opponent Digimon suspended by the inherited box"
        );
    }
}
