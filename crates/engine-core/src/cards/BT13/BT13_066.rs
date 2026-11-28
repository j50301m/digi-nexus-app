//! BT13-066 Dorugamon（ドルガモン） — Digimon / Black / Lv.4 / DP 5000 / play 4 / digivolve Black 2 from Lv.3
//! Traits: Beast Dragon · X-Antibody · Form Champion · Attribute Data
//! [Effect] (none)
//! [Inherited] [All Turns] While this Digimon has the [X Antibody] trait, it gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT13-066",
    name: "ドルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
    // [Inherited] [All Turns] while the carrier's top card has [X-Antibody], +1000 DP.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card().is_some_and(|d| {
                    crate::card_query::catalog::bt13_066::TRAIT_EXACT_1.matches(&d)
                })
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A non-X-Antibody carrier top — no +1000.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // An [X-Antibody]-trait carrier top — gets +1000.
    static X_TOP: CardDef = CardDef {
        number: "T-XTOP",
        name: "ドルグレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The carrier with an [X-Antibody] top → +1000 DP from the buried Dorugamon's inherited box.
    #[test]
    fn inherited_grants_1000_under_x_antibody_top() {
        let reg = Registry::new(vec![&CARD, &X_TOP]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-066", "T-XTOP"]));
        // 8000 printed + 1000 from the inherited box.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 9000);
    }

    // A non-X-Antibody carrier top → no +1000.
    #[test]
    fn inherited_no_bonus_under_plain_top() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-066", "T-PLAIN"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "no [X-Antibody] top → no bonus"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT13-066` record.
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
        let reg = Registry::new(vec![&CARD, &X_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT13-066", "T-XTOP"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 9000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
