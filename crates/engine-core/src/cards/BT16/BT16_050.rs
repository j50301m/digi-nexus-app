//! BT16-050 Commandramon（コマンドラモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / digivolve Black 0 from Lv.2 /
//!   Rookie / Virus / [Cyborg]·[D-Brigade]·[DigiPolice].
//! [Effect] [All Turns] All of your other Digimon with the [D-Brigade] or [DigiPolice] trait get
//!   +1000 DP.
//! [Inherited] [All Turns] All of your other Digimon with the [D-Brigade] or [DigiPolice] trait get
//!   +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

/// A field Digimon with the [D-Brigade] or [DigiPolice] trait (effective, alias-aware).
fn d_brigade_or_digipolice(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::bt16_050::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt16_050::TRAIT_EXACT_2.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-050",
    name: "コマンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::DIGIPOLICE,
    ],
    persistent: &[
        // [Effect] [All Turns] (printed, while top).
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOtherMatching(d_brigade_or_digipolice),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
        // [Inherited] [All Turns] (the same grant while a digivolution card under a carrier).
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::YourOtherMatching(d_brigade_or_digipolice),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static POLICE: CardDef = CardDef {
        number: "T-POL",
        name: "Policemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static BRIGADE: CardDef = CardDef {
        number: "T-BRG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host so Commandramon can be an under-top (inherited) digivolution card.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Effect] [All Turns] (printed): another [DigiPolice]/[D-Brigade] Digimon gets +1000 DP; a
    // non-trait Digimon and Commandramon ITSELF do not.
    #[test]
    fn printed_buffs_other_trait_digimon() {
        let reg = Registry::new(vec![&CARD, &POLICE, &BRIGADE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-050"])); // Commandramon (top)
        g.players[0].battle.push(inst(2, &["T-POL"])); // a [DigiPolice]
        g.players[0].battle.push(inst(3, &["T-BRG"])); // a [D-Brigade]
        g.players[0].battle.push(inst(4, &["T-PLN"])); // non-trait
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "[DigiPolice] +1000 (4000 → 5000)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 3, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            6000,
            "[D-Brigade] +1000 (5000 → 6000)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 4, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 4),
            3000,
            "non-trait unchanged"
        );
        // Commandramon itself is a [D-Brigade]/[DigiPolice] but the grant is "OTHER" → excluded.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            1000,
            "self not buffed (\"other\")"
        );
    }

    // [Inherited] [All Turns]: a buried Commandramon still buffs the controller's OTHER trait Digimon.
    #[test]
    fn inherited_buffs_other_trait_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &POLICE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Commandramon buried under a host (inherited box live).
        g.players[0].battle.push(inst(1, &["BT16-050", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-POL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "inherited grant: [DigiPolice] +1000"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 2 (the beneficiary, NOT the source) to consult its modifiers — Commandramon's printed
    /// board-wide persistent contributes +1000 (proven via `effective_dp` above), so the fold
    /// lands a `MOD\tBT16-050` record.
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &POLICE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT16-050"])); // source, stays alive
        g.players[0].battle.push(inst(2, &["T-POL"])); // beneficiary
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 5000); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
