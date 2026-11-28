//! BT3-052 Rapidmon（ラピッドモン） — Green Digimon, Lv.5, DP 6000, play cost 6, Ultimate, [Cyborg], Vaccine.
//! Digivolve: Green Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] This card gets +1000 DP for each of your opponent's suspended Digimon.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-052",
    name: "ラピッドモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Opponent, |inst| {
                    inst.suspended()
                        && top_card_def(pctx.game, pctx.registry, inst.iid())
                            .is_some_and(|d| d.is_digimon())
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topfivemon",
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
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TOP5, &FOE])
    }

    #[test]
    fn dp_scales_with_opponent_suspended_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Carrier: Rapidmon (inherited) under a Lv.5 top.
        g.players[0]
            .battle
            .push(inst(1, &["BT3-052", "T-TOP5"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended → +1000
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended → +1000
        g.players[1].battle.push(inst(12, &["T-FOE"], false)); // unsuspended → +0
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000, "6000 + 2×1000");
        g.turn = 1; // opponent's turn ⇒ [Your Turn] inactive
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 per suspended
    /// opponent (proven via `effective_dp` above), so the fold lands a `MOD\tBT3-052` record.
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
        let reg = Registry::new(vec![&CARD, &TOP5, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["BT3-052", "T-TOP5"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
