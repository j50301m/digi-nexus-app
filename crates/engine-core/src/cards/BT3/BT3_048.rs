//! BT3-048 Gargomon（ガルゴモン） — Green Digimon, Lv.4, DP 4000, play cost 5, Champion, [Beastkin], Vaccine.
//! Digivolve: Green Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: [Your Turn] This card gets +1000 DP for each of your opponent's suspended Digimon.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-048",
    name: "ガルゴモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::BEASTKIN],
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

    // The Lv.4 top that carries Gargomon as a digivolution card (so the inherited buff is live).
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Topfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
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
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TOP4, &FOE, &TAMER])
    }

    // [Your Turn] +1000 per opponent suspended Digimon: 2 suspended foes → +2000; the unsuspended
    // foe and the suspended TAMER do not count. Dormant on the opponent's turn.
    #[test]
    fn dp_scales_with_opponent_suspended_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Carrier: Gargomon (inherited) under a Lv.4 top.
        g.players[0]
            .battle
            .push(inst(1, &["BT3-048", "T-TOP4"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended → +1000
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended → +1000
        g.players[1].battle.push(inst(12, &["T-FOE"], false)); // unsuspended → +0
        g.players[1].battle.push(inst(13, &["T-TAM"], true)); // a Tamer → not a Digimon
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "4000 + 2×1000");
        g.turn = 1; // opponent's turn ⇒ [Your Turn] inactive
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 per suspended
    /// opponent (proven via `effective_dp` above), so the fold lands a `MOD\tBT3-048` record.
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
        let reg = Registry::new(vec![&CARD, &TOP4, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["BT3-048", "T-TOP4"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
