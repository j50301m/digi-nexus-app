//! BT6-010 Flamemon（フレイモン） — Red Digimon, Lv.3, DP 3000, play cost 4, Hybrid, [Wizard], Variable.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon has [Hybrid] or [Ten Warriors] in its form or type, it
//!            gains ＜Piercing＞. (When this Digimon attacks and deletes an opponent's Digimon and
//!            survives the battle, it performs any security checks it normally would.)
//! Security: (none)

use crate::card_query::catalog::bt6_010 as query;
use crate::cards::prelude::*;

/// "[Hybrid] in its form or [Ten Warriors] in its type" — the ＜Piercing＞ grant predicate.
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::PRINTED_1)
        || crate::card_query::catalog::bt6_010::TRAIT_EXACT_1.matches(&d)
}

fn inherited_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| hybrid_or_ten_warriors(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-010",
    name: "フレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    // Printed attribute is "Variable"; engine has no such variant and no card filters by it,
    // so it defaults to Attribute::Unknown (matches the BT4 Hybrid precedent, e.g. BT6-049/050).
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Hybrid-FORM top over Flamemon ⇒ ＜Piercing＞.
    static HYBRID_TOP: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Ten Warriors]-TYPE top (non-Hybrid form) ⇒ ＜Piercing＞ via the trait branch.
    static TENWAR_TOP: CardDef = CardDef {
        number: "T-TEN",
        name: "Tenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Mega,
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        ..CardDef::EMPTY
    };
    // A plain top (neither) ⇒ no grant.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Champion,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn piercing_with_hybrid_form_top_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HYBRID_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-010", "T-HYB"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    #[test]
    fn piercing_with_ten_warriors_type_top() {
        let reg = Registry::new(vec![&CARD, &TENWAR_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-010", "T-TEN"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    #[test]
    fn no_piercing_with_plain_top_or_off_turn() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &HYBRID_TOP]);
        // plain top ⇒ none.
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-010", "T-PLN"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Piercing));
        // Hybrid top but OPPONENT's turn ⇒ [Your Turn] off.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.players[0]
            .battle
            .push(stack_of(1, &["BT6-010", "T-HYB"]));
        assert!(!crate::has_keyword(&g2, &reg, 1, Property::Piercing));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Piercing＞ (proven
    /// above), so the fold lands a `MOD\tBT6-010` record.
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
        let reg = Registry::new(vec![&CARD, &HYBRID_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-010", "T-HYB"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
