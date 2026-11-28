//! BT7-062 Dorugamon（ドルガモン） — Black Digimon, Lv.4, DP 5000, play cost 6, Champion,
//! [Beast Dragon]/[X-Antibody], Data.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [Opponent's Turn] While you have another Digimon in play with [X-Antibody] in its traits,
//!         or a card with [X-Antibody] in its traits is in this Digimon's digivolution cards, this
//!         Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this
//!         Digimon to force the opponent to attack it instead.)
//! Inherited: [All Turns] While this Digimon has [X-Antibody] in its traits, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// Whether `def` has the [X-Antibody] trait (§A7 rule-trait view).
fn is_x_antibody(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt7_062::TRAIT_EXACT_1.matches(&def)
}

/// The `[Opponent's Turn]` ＜Blocker＞ condition (static): the controller has ANOTHER battle Digimon
/// whose top is [X-Antibody], OR a card with [X-Antibody] in its traits is among `self_iid`'s
/// digivolution cards (stack below the top).
fn blocker_condition(pctx: &PersistentCtx) -> bool {
    for inst in pctx.game.battle(pctx.controller) {
        if Some(inst.iid()) == pctx.self_iid.clone() {
            // (b) THIS Digimon's digivolution cards = stack below the top.
            if inst
                .under_cards(pctx.registry)
                .any(|(_, d)| is_x_antibody(&d))
            {
                return true;
            }
        } else {
            // (a) ANOTHER friendly Digimon in play with [X-Antibody] in its (top card's) traits.
            if top_card_def(pctx.game, pctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() && is_x_antibody(&d))
            {
                return true;
            }
        }
    }
    false
}

pub static CARD: CardDef = CardDef {
    number: "BT7-062",
    name: "ドルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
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
    traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
    persistent: &[
        // [Opponent's Turn] conditional ＜Blocker＞.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: blocker_condition,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
        // Inherited [All Turns] +1000 DP while this Digimon has [X-Antibody].
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |pctx| pctx.this_card().is_some_and(|d| is_x_antibody(&d)),
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Another X-Antibody Digimon (top has the trait).
    static XALLY: CardDef = CardDef {
        number: "T-XALLY",
        name: "Xallymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A non-X-Antibody Digimon.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // An X-Antibody card to bury as a digivolution card.
    static XEGG: CardDef = CardDef {
        number: "T-XEGG",
        name: "Xeggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] + another X-Antibody Digimon in play → Dorugamon gains ＜Blocker＞.
    #[test]
    fn blocker_when_another_x_antibody_in_play_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &XALLY, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn for p0
        g.players[0].battle.push(stack_of(1, &["BT7-062"]));
        g.players[0].battle.push(stack_of(2, &["T-XALLY"])); // another X-Antibody
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "another X-Antibody → ＜Blocker＞"
        );
        // Without the X-Antibody ally (only a plain ally) → no ＜Blocker＞.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.players[0].battle.push(stack_of(1, &["BT7-062"]));
        g2.players[0].battle.push(stack_of(2, &["T-PLAIN"]));
        assert!(
            !crate::has_keyword(&g2, &reg, 1, Property::Blocker),
            "no X-Antibody ally → no ＜Blocker＞"
        );
    }

    // [Opponent's Turn] + an X-Antibody card in this Digimon's digivolution cards → ＜Blocker＞.
    #[test]
    fn blocker_when_x_antibody_in_own_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &XEGG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        // XEGG is a digivolution card (below the BT7-062 top).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-XEGG", "BT7-062"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "X-Antibody under-card → ＜Blocker＞"
        );
    }

    // The ＜Blocker＞ grant is [Opponent's Turn]-only.
    #[test]
    fn no_blocker_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &XALLY]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.players[0].battle.push(stack_of(1, &["BT7-062"]));
        g.players[0].battle.push(stack_of(2, &["T-XALLY"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Opponent's Turn] only"
        );
    }

    // Inherited [All Turns]: under an [X-Antibody] top → +1000 DP (both turns).
    #[test]
    fn inherited_dp_under_x_antibody_top() {
        let reg = Registry::new(vec![&CARD, &XALLY, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        // XALLY (X-Antibody) over Dorugamon → inherited +1000.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-062", "T-XALLY"]));
        // PLAIN (no X-Antibody) top → no bonus.
        g.players[0]
            .battle
            .push(stack_of(2, &["BT7-062", "T-PLAIN"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "X-Antibody top → +1000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "non-X-Antibody top → no bonus"
        );
        // [All Turns] — also on the opponent's turn.
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 1000, "all turns");
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[1] (inherited) contributes +1000 (proven
    /// above), so the fold lands a `MOD\tBT7-062` record.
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
        let reg = Registry::new(vec![&CARD, &XALLY, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-062", "T-XALLY"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
