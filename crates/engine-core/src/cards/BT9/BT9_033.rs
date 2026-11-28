//! BT9-033 Pillomon（ピロモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [All Turns] Players can't play Digimon by effects.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-033",
    name: "ピロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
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

    static PLAYER_MON: CardDef = CardDef {
        number: "T-PLAY",
        name: "Playmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn effect_digimon_play_is_blocked_while_pillomon_live() {
        let reg = Registry::new(vec![&CARD, &PLAYER_MON, &TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-PLAY")); // the effect source
        g.players[1].battle.push(inst(2, "BT9-033")); // OPPONENT's Pillomon locks BOTH sides
        g.players[0].hand = vec!["T-TARGET".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TARGET"),
            "the effect-driven Digimon play was blocked (card stayed in hand)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TARGET")),
            "Targetmon never entered the field"
        );
    }

    #[test]
    fn effect_digimon_play_works_without_pillomon() {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TARGET")),
            "without the lock, the effect played Targetmon"
        );
    }
}
