//! EX6-004 Kokomon（チョコモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Lesser].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Your Turn][Once Per Turn] When an effect suspends one of your Digimon, 1 of your
//!            Digimon gets +2000 DP for the turn.
//! Security: (none)
//!
//! Sibling reference: EX4-002 Kokomon prints the SAME trigger ("[Your Turn][Once Per Turn] When an
//! effect suspends one of your Digimon") but with a ＜Draw 1＞ payload — verified template for the gate
//! (Q3438-class ruling): an ATTACK-driven suspend is NOT "an effect suspends", so gate on the
//! `Event::Suspended.by_effect` flag (true only for an `Op::Suspend` effect-driven suspend).
//!
//! - Inherited [Your Turn][Once Per Turn] `When::WhenSuspended` (broadcast): fires when an EFFECT
//!   suspends one of the controller's own Digimon on the controller's turn → the mandatory benefit
//!   "1 of your Digimon gets +2000 DP for the turn" (a labeled pick of 1 of your Digimon; `ThisTurn`).
//! - `[Once Per Turn]` is engine-keyed.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_004::DP_PICK;

/// `[Your Turn][Once Per Turn]` `When::WhenSuspended`: an EFFECT suspended one of your Digimon →
/// 1 of your Digimon gets +2000 DP for the turn.
fn on_effect_suspend_pump(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_digimon && m.by_effect)
    {
        return Ok(Outcome::Nothing);
    }
    // "1 of your Digimon" — mandatory benefit; no valid target → nothing.
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-004",
    name: "チョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When an effect suspends one of your Digimon, 1 of your Digimon gets +2000 DP for the turn.",
            "【自分のターン】[ターンに1回]効果で自分のデジモンがレストしたとき、ターン終了まで、自分のデジモン1体をDP+2000。",
            "【我方回合】［每回合1次］我方數碼寶貝因效果而休息時，在回合結束前，我方1隻數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当我方的数码宝贝因效果转换为休息状态时，直到回合结束为止，我方1只数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_effect_suspend_pump(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon whose [On Play] suspends the controller's OTHER Digimon (the Kokomon carrier) by effect.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let target = ctx
                        .all_digimons(crate::FilterData::your_digimon())
                        .into_iter()
                        .find(|iid| ctx.self_iid.clone() != Some(iid.clone()));
                    match target {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                iid,
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carrymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3; // p0's turn
        g
    }

    // An EFFECT suspends the Kokomon carrier → +2000 DP for the turn on a chosen Digimon.
    #[test]
    fn pumps_when_effect_suspends_your_digimon() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &CARRIER]);
        let mut g = base();
        // Kokomon (egg) under CARRIER (iid 1) — the Digimon that will be effect-suspended.
        g.players[0].battle.push(inst(1, &["EX6-004", "T-CAR"]));
        g.players[0].hand = vec!["T-SUS".into()];
        let base_dp = 3000i32;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // The +2000 target pick: choose the carrier (iid 1).
                DecisionKind::ChooseDigimon { .. } | DecisionKind::ChooseCards { .. } => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the carrier was effect-suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            base_dp + 2000,
            "chosen Digimon got +2000 DP for the turn"
        );
    }

    // REVERT-PROOF: an ATTACK-driven suspend (not an effect) must NOT pump.
    #[test]
    fn no_pump_when_attack_suspends() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = base();
        // Carrier iid 1 attacks (suspends by the attack declaration — by_effect = false).
        g.players[0].battle.push(inst(1, &["EX6-004", "T-CAR"]));
        // An opponent Digimon so the attack has a legal player target / resolves.
        g.players[1].battle.push(inst(2, &["T-CAR"]));
        let base_dp = 3000i32;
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
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            base_dp,
            "an attack-declaration suspend is not 'an effect suspends' → no +2000"
        );
    }
}
