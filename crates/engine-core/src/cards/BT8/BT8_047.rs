//! BT8-047 Pulsemon（パルスモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beastkin], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [All Turns] This Digimon gets +1000 DP for each of your other suspended Digimon.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-047",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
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
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(
                    InstanceFilter::your_digimon()
                        .suspended(true)
                        .exclude(pctx.self_iid.clone()),
                )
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

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Inherited: a Digimon WITH Pulsemon under it gets +1000 DP per OTHER suspended Digimon the
    // controller has. Two other suspended → +2000 (and the recipient's own suspended state is NOT
    // counted — "OTHER").
    #[test]
    fn inherited_grants_1000_per_other_suspended() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // iid 1: the carrier (TOP over Pulsemon), itself suspended — must NOT count itself.
        g.players[0]
            .battle
            .push(inst(1, &["BT8-047", "T-TOP"], true));
        g.players[0].battle.push(inst(2, &["T-OTH"], true)); // other suspended #1
        g.players[0].battle.push(inst(3, &["T-OTH"], true)); // other suspended #2
        g.players[0].battle.push(inst(4, &["T-OTH"], false)); // other UNsuspended → no contribution
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "TOP 5000 + 1000 × 2 other suspended"
        );
    }

    // No other suspended Digimon → no bonus.
    #[test]
    fn inherited_no_bonus_without_other_suspended() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(inst(1, &["BT8-047", "T-TOP"], false));
        g.players[0].battle.push(inst(2, &["T-OTH"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "no other suspended → +0"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 per other
    /// suspended Digimon (proven via `effective_dp` above), so the fold lands a `MOD\tBT8-047`
    /// record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["BT8-047", "T-TOP"], true));
        g.players[0].battle.push(inst(2, &["T-OTH"], true));
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
