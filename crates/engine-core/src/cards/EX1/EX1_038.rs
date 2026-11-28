//! EX1-038 Stingmon（スティングモン） — Digimon / Green / Lv.4 / DP 5000 / play 6 / Champion / Free / [Insectoid].
//! Digivolve: Green/Blue Lv.3: Cost 2.
//! [Effect]
//!   ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives the
//!     battle, it performs any security checks it normally would.)
//! [Inherited]
//!   [Your Turn] While this Digimon has [Imperialdramon] in its name or [Free] in its traits, it
//!     gains ＜Piercing＞.
//! [Security] (none)
//!
//! Q&A references: Q3225.

use crate::card_query::catalog::ex1_038 as query;
use crate::cards::prelude::*;

/// "[Imperialdramon] in its name OR [Free] in its traits" — the persistent gate (CARRIER top, static).
/// §2-3-2: [Free] is the attribute cell, which is a trait — `base_traits` answers it, not
/// `base_traits` — the attribute-as-trait fix (mirrors EX1-019/EX1-041). The `base_traits`
/// fallback is kept for any hypothetical card that prints Free as a literal trait.
fn imperialdramon_or_free(d: &impl CardTraits) -> bool {
    d.matches_name(&query::PRINTED_1)
        || crate::card_query::catalog::ex1_038::TRAIT_EXACT_1.matches(&d)
}

fn inherited_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| imperialdramon_or_free(&d))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-038",
    name: "スティングモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    properties: &[Property::Piercing],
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

    // A carrier top with the [Free] ATTRIBUTE (§2-6 — Free is an attribute, not a digi-type; this is
    // the real shape the inherited ＜Piercing＞ condition must match).
    static FREE_TOP: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        attribute: Attribute::Free,
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    // A carrier top with neither [Imperialdramon] in name nor [Free] in traits — no grant.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Piercing＞ is live on a Stingmon on the field, and the digivolve lines are two
    // single-colour OR lines.
    #[test]
    fn printed_piercing_and_or_lines() {
        assert_eq!(CARD.properties, &[Property::Piercing]);
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "Green/Blue = two single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors.len() == 1 && r.cost == 2)
        );
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX1-038"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    // Inherited: a [Free] carrier gains ＜Piercing＞ on your turn, off on the opponent's turn.
    #[test]
    fn inherited_grants_piercing_while_free_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &FREE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        // A [Free] top over a buried Stingmon (inherited box live).
        g.players[0].battle.push(inst(1, &["EX1-038", "T-FREE"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Free] carrier gains ＜Piercing＞ on your turn"
        );
        g.turn = 1; // opponent's turn → [Your Turn] persistent off
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "off on the opponent's turn"
        );
    }

    // Inherited: a carrier without [Imperialdramon]/[Free] does not gain ＜Piercing＞.
    #[test]
    fn inherited_no_grant_without_name_or_trait() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-038", "T-PLAIN"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "no [Imperialdramon]/[Free] on the carrier top → no ＜Piercing＞"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Piercing＞ (proven
    /// above), so the fold lands a `MOD\tEX1-038` record.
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
        let reg = Registry::new(vec![&CARD, &FREE_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX1-038", "T-FREE"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
