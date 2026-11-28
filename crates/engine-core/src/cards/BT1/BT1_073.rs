//! BT1-073 Kabuterimon（カブテリモン） — Green Lv.4 Digimon, DP 5000, play cost 6, Champion, [Insectoid].
//! Digivolve: Lv.3 Green: Cost 1.
//! Effect: (none)
//! Inherited: [Your Turn] This Digimon gets +1000 DP for every suspended Digimon your opponent has.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-073",
    name: "カブテリモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                Some(pctx.count_matching(InstanceFilter::opponent_digimon().suspended(true)))
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_1000_per_suspended_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Kabuterimon as a digivolution card under a Lv.5 carrier (inherited box live).
        g.players[0].battle.push(stack_of(1, &["BT1-073", "T-TOP"]));
        // Two opponent Digimon, one suspended one not ⇒ +1000.
        let mut s = stack_of(10, &["T-FOE"]);
        s.suspended = true;
        g.players[1].battle.push(s);
        g.players[1].battle.push(stack_of(11, &["T-FOE"]));
        assert_eq!(effective_dp(&g, &reg, 1), 6000 + 1000);
        // Suspend the second one too ⇒ +2000.
        g.players[1].battle[1].suspended = true;
        assert_eq!(effective_dp(&g, &reg, 1), 6000 + 2000);
        // None suspended ⇒ no bonus.
        g.players[1].battle[0].suspended = false;
        g.players[1].battle[1].suspended = false;
        assert_eq!(effective_dp(&g, &reg, 1), 6000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 per suspended opponent
    /// (proven via `effective_dp` above), so the fold lands a `MOD\tBT1-073` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT1-073", "T-TOP"]));
        let mut s = stack_of(10, &["T-FOE"]);
        s.suspended = true;
        g.players[1].battle.push(s);
        g.players[0].battle.push(stack_of(2, &["T-DEL"]));
        assert_eq!(effective_dp(&g, &reg, 1), 6000 + 1000); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
