//! EX1-014 ExVeemon（エクスブイモン） — Digimon / Blue / Lv.4 / DP 4000 / play cost 5 / Champion / Free /
//!   [Mythical Dragon].
//! Digivolve: Blue Lv.3: Cost 2 · Green Lv.3: Cost 2.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: [Your Turn] While this Digimon has [Imperialdramon] in its name or [Free] in its
//!            traits, it gains ＜Jamming＞.
//! Security: (none)

use crate::card_query::catalog::ex1_014 as query;
use crate::cards::prelude::*;

/// inherited `[Your Turn]`: while the host has [Imperialdramon] in its name OR the [Free] attribute,
/// it gains ＜Jamming＞ (else nothing). Reads the host's TOP card def (the Digimon this ExVeemon is a
/// digivolution card of) via the established `find_instance` + `registry.get` inline idiom.
fn inherited_conditional_jamming_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| {
            d.matches_name(&query::PRINTED_1)
                || crate::card_query::catalog::ex1_014::TRAIT_EXACT_1.matches(&d)
        })
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX1-014",
    name: "エクスブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    properties: &[Property::Jamming],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_conditional_jamming_condition,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Host named [Imperialdramon] — the inherited grant's name branch.
    static IMPERIAL: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Vaccine, // NOT Free — so only the name branch can qualify it
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Host with the [Free] attribute but no matching name — the inherited grant's attribute branch.
    static FREEMON: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Free,
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // Host that qualifies for NEITHER branch (non-Free, non-Imperialdramon).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Jamming＞ is always on (icon keyword), regardless of turn.
    #[test]
    fn printed_jamming_always_on() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1; // even the opponent's turn — printed icon is unconditional
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX1-014"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "printed ＜Jamming＞ icon"
        );
    }

    // Inherited [Your Turn]: an Imperialdramon host (name branch) and a Free host (attribute branch)
    // each gain ＜Jamming＞ from an ExVeemon in their digivolution cards; a plain host does not.
    #[test]
    fn inherited_grants_jamming_by_name_or_free_attribute() {
        let reg = Registry::new(vec![&CARD, &IMPERIAL, &FREEMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn — [Your Turn]
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-014", "T-IMP"])); // ExVeemon under an Imperialdramon
        g.players[0].battle.push(inst(2, &["EX1-014", "T-FREE"])); // under a [Free] host
        g.players[0].battle.push(inst(3, &["EX1-014", "T-PLN"])); // under a plain, non-Free host
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "[Imperialdramon] host gains ＜Jamming＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "[Free]-attribute host gains ＜Jamming＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Jamming),
            "a plain host does NOT gain ＜Jamming＞"
        );
    }

    // The inherited grant is [Your Turn]-scoped: on the opponent's turn the plain-host grant is closed.
    #[test]
    fn inherited_grant_is_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &IMPERIAL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → [Your Turn] persistent closed for p0
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-014", "T-IMP"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "the inherited grant is closed on the opponent's turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Jamming＞ (proven
    /// above), so the fold lands a `MOD\tEX1-014` record.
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
        let reg = Registry::new(vec![&CARD, &IMPERIAL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX1-014", "T-IMP"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
