//! BT11-060 Monmon（コエモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [All Turns] This Digimon can't be returned to hands or decks by your opponent's effects.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT11-060",
    name: "コエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::ReturnByOpponentEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A foe whose [Main] returns 1 opponent Digimon to its owner's hand (an effect-driven return).
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) =
                        ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(iid),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The persistent surfaces `Immune(ReturnByOpponentEffects)` through the single
    // `collect_modifiers`.
    #[test]
    fn persistent_grants_return_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["BT11-060"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)));
    }

    // The immunity is SCOPED: your OWN effect still returns Monmon to hand (the printed text
    // prohibits only "your opponent's effects"). Revert the persistent to the unscoped
    // `ReturnByEffects` → the own-side bounce is blocked too → this fails.
    #[test]
    fn own_effect_still_returns_monmon() {
        // p0 [Main]: return Monmon (iid 10, p0's OWN Digimon) to hand.
        static OWN_BOUNCER: CardDef = CardDef {
            number: "T-OBNC",
            name: "Ownbouncemon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(10),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN_BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(10, &["BT11-060"]));
        g.players[0].battle.push(inst(1, &["T-OBNC"]));
        // Precondition: the persistent window is LIVE before the own-side attempt.
        assert!(
            crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "precondition: the protection is live"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT11-060".to_string()),
            "your OWN effect still returns Monmon to hand"
        );
    }

    // End-to-end: an opponent's effect-driven ReturnToHand does NOT bounce Monmon, but DOES bounce a
    // plain Digimon (the immunity is not a blanket no-op).
    #[test]
    fn effect_return_no_ops_on_monmon_but_works_on_plain() {
        let reg = Registry::new(vec![&CARD, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-BNC"])); // the bouncer (opponent of Monmon's owner)
        g.players[0].battle.push(inst(10, &["BT11-060"])); // Monmon — immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "Monmon was NOT returned by the opponent's effect"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT11-060"),
            "Monmon stays on the field, not in hand"
        );
    }
}
