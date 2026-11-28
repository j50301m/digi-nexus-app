//! BT14-009 Gotsumon（ゴツモン） — Digimon / Red / Lv.3 / DP 2000 / play 3 / digivolve Red 0 from Lv.2 / Rookie /
//!   Data / [Rock].
//! Effect: [All Turns] Players can't play Digimon by effects.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2374 — cost-reduction effects (when a Digimon is played OTHER than by an effect) still
//!      activate. Q5209 — also blocks playing a Digimon into the breeding area by effect.
//!
//! REUSE of `RuleLock::NoEffectDigimonPlays` (BT9-033 idiom): a continuous BOTH-PLAYERS lock declared
//! via the `rules` family (`TurnScope::Always`, `ActiveAt::Top`, `RuleEffect::UNCONDITIONAL`). While
//! Gotsumon is a live battle-area top card the single `Reader::cant_play_digimon_by_effect` choke bars
//! every effect-driven Digimon play (incl. breeding, Q5209). Normal play-from-hand / digivolve are
//! not "plays by an effect" and stay legal; cost-reduction-only effects survive (Q2374).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-009",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ROCK],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::NoEffectDigimonPlays,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon whose [Main] tries to play a Digimon from hand by effect — blocked while Gotsumon lives.
    static PLAYER_MON: CardDef = CardDef {
        number: "T-PLAY",
        name: "Playmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    let idx = ctx.game.own_hand().iter().position(|c| c == "T-TARGET");
                    match idx {
                        Some(index) => Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                payment: Payment::WithoutPaying,
                                player: p,
                                zone: Zone::Hand,
                                index,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ])),
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T-TARGET",
        name: "ターゲットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // With Gotsumon in play (either side), an effect that plays a Digimon is a no-op.
    #[test]
    fn effect_digimon_play_blocked_while_gotsumon_live() {
        let reg = Registry::new(vec![&CARD, &PLAYER_MON, &TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-PLAY"));
        g.players[1].battle.push(inst(2, "BT14-009")); // OPPONENT's Gotsumon locks BOTH sides
        g.players[0].hand = vec!["T-TARGET".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TARGET"),
            "effect-driven play blocked"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TARGET")),
            "Targetmon never entered"
        );
    }

    // Without Gotsumon the same effect plays normally (control).
    #[test]
    fn effect_play_works_without_gotsumon() {
        let reg = Registry::new(vec![&CARD, &PLAYER_MON, &TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-PLAY"));
        g.players[0].hand = vec!["T-TARGET".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TARGET")),
            "without the lock, the effect played Targetmon"
        );
    }
}
