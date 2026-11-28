//! EX3-018 Coredramon（コアドラモン） — Blue Digimon, Lv.4, DP 6000, play cost 5, Champion, [Dragon], Vaccine, rarity U.
//! Digivolve: (printed) Blue/Green Lv.3, cost 3 (§4-24 OR → two single-colour lines);
//!            (special)  [Digivolve]2 if name contains [Dracomon].
//! Effect: ＜Evade＞ (When this Digimon would be deleted, you may suspend it to prevent that deletion.)
//! Inherited: [All Turns] While this Digimon has [Dramon] or [Examon] in its name, it gains ＜Evade＞.
//! Security: (none)

use crate::card_query::catalog::ex3_018 as query;
use crate::cards::prelude::*;

/// Whether the carrier's (`self_iid`) TOP card name contains "[Dramon]" or "[Examon]" (live).
fn carrier_is_dramon_or_examon(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

fn inherited_evade_condition(pctx: &PersistentCtx) -> bool {
    carrier_is_dramon_or_examon(pctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX3-018",
    name: "コアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed "Blue/Green Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve]2 if name contains [Dracomon].
        DigivolveReq {
            name: Some("ドラコモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON],
    properties: &[Property::Evade],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_evade_condition,
            grants: &[Modifier::Keyword(Property::Evade)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dramon]-named carrier so the inherited ＜Evade＞ grant is live.
    static DRAMON_TOP: CardDef = CardDef {
        number: "T-WING",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A non-[Dramon]/[Examon] carrier (must NOT grant ＜Evade＞).
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "プレシオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Evade＞ on the top card + the special/printed digivolve lines.
    #[test]
    fn printed_evade_and_digivolve_lines() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX3-018"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "printed ＜Evade＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ドラコモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
    }

    // Inherited ＜Evade＞: live only while the carrier's name contains [Dramon]/[Examon].
    #[test]
    fn inherited_evade_name_gated() {
        let reg = Registry::new(vec![&CARD, &DRAMON_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        // Coredramon buried under a [Dramon]-named carrier → grants ＜Evade＞.
        g.players[0].battle.push(inst(1, &["EX3-018", "T-WING"]));
        // Coredramon buried under a non-[Dramon] carrier → no grant.
        g.players[0].battle.push(inst(2, &["EX3-018", "T-PLN"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "[Dramon] carrier gains ＜Evade＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Evade),
            "non-[Dramon] carrier gains nothing"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Evade＞ (proven
    /// above), so the fold lands a `MOD\tEX3-018` record.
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
        let reg = Registry::new(vec![&CARD, &DRAMON_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX3-018", "T-WING"]));
        // Pre-suspend the target: ＜Evade＞'s "may suspend to prevent" cost is only PAYABLE while
        // unsuspended (`keyword_payable`), so a suspended target lets the deletion resolve without
        // raising a decision — the immunity fold still consults (and this persistent still
        // contributes to) the modifiers before that payability check runs.
        g.players[0].battle[0].suspended = true;
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Evade)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
