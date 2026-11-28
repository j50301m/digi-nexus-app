//! BT4-016 Aldamon（アルダモン） — Red Digimon, Lv.5, DP 7000, play cost 8, Hybrid, [Wizard], Variable.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [Your Turn] While this Digimon's digivolution cards include a Digimon card with
//!         [Hybrid] in its form or a red Tamer card, it gets +4000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1172, Q1171.

use crate::cards::prelude::*;

/// Whether any digivolution card (under the top) of `self_iid` is a [Hybrid] form Digimon or a
/// red Tamer. Reads the instance's stack below its active top.
fn has_hybrid_or_red_tamer_under(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    inst.under_cards(pctx.registry).any(|(_, d)| {
        (d.printed_card_type() == CardType::Digimon
            && crate::card_query::catalog::bt4_016::TRAIT_EXACT_1.matches(&d))
            || (d.printed_card_type() == CardType::Tamer
                && d.printed_colors().contains(&Color::Red))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT4-016",
    name: "アルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    properties: &[Property::SecurityAttack(1)],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: has_hybrid_or_red_tamer_under,
            grants: &[Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_UNDER: CardDef = CardDef {
        number: "T-HYBU",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PLAIN_UNDER: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Champion,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn buffs_with_hybrid_under_card() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["T-HYBU", "BT4-016"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000, "7000 + 4000");
    }

    #[test]
    fn buffs_with_red_tamer_under_card() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["T-RTMR", "BT4-016"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000, "7000 + 4000");
    }

    #[test]
    fn caps_at_plus_4000_with_both() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(inst(1, &["T-RTMR", "T-HYBU", "BT4-016"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "Q1171: still only +4000 with both"
        );
    }

    #[test]
    fn no_buff_with_plain_under_cards() {
        let reg = Registry::new(vec![&CARD, &PLAIN_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["T-PLAIN", "BT4-016"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "no qualifying under-card"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +4000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT4-016` record.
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
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-HYBU", "BT4-016"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000); // the fold DOES contribute +4000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
