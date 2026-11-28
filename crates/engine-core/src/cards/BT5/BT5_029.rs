//! BT5-029 WereGarurumon: Sagittarius Mode（ワーガルルモン：サジタリウスモード） — Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Beastkin], Vaccine.
//! Digivolve: Blue Lv.4: Cost 3 / Blue Lv.5: Cost 1.
//! Effect: [Your Turn] While a Digimon card with [WereGarurumon] in its name is in this Digimon's
//!         digivolution cards, this Digimon gains ＜Jamming＞. (This Digimon can't be deleted in
//!         battles against Security Digimon.)
//! Inherited: [All Turns] While this Digimon has [Garurumon] or [Omnimon] in its name, it gets +1000
//!            DP.
//! Security: (none)
//!
//! Two printed digivolve lines (Blue Lv.4 / Blue Lv.5).

use crate::card_query::catalog::bt5_029 as query;
use crate::cards::prelude::*;

/// `[Your Turn]` self ＜Jamming＞ gate: true while one of `self_iid`'s digivolution cards (every
/// stack card BELOW the top, §4-3-3) has [WereGarurumon] in its name. Scans only under-cards.
fn jamming_if_weregarurumon_under_condition(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    inst.under_cards(pctx.registry)
        .any(|(_, d)| query::PRINTED_1.matches(&d))
}

/// Inherited `[All Turns]` self DP: +1000 while the recipient's TOP card has [Garurumon] or
/// [Omnimon] in its name (static name read of the active Digimon).
fn inherited_garurumon_omnimon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_2) || d.matches_name(&query::PRINTED_3))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-029",
    name: "ワーガルルモン：サジタリウスモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: jamming_if_weregarurumon_under_condition,
                grants: &[Modifier::Keyword(Property::Jamming)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: inherited_garurumon_omnimon_dp_condition,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEREGARU: CardDef = CardDef {
        number: "T-WG",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.6 named "Garurumon ..." sitting on TOP of BT5-029 (so the inherited DP reads its name).
    static METALGARU: CardDef = CardDef {
        number: "T-MG",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] with a [WereGarurumon] under-card → ＜Jamming＞.
    #[test]
    fn gains_jamming_with_weregarurumon_under() {
        let reg = Registry::new(vec![&CARD, &WEREGARU, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack(1, &["T-WG", "BT5-029"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    #[test]
    fn no_jamming_without_weregarurumon_under() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack(1, &["T-OTH", "BT5-029"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    #[test]
    fn no_jamming_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &WEREGARU]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack(1, &["T-WG", "BT5-029"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "[Your Turn] only"
        );
    }

    // Inherited +1000 while a [Garurumon]-named card is the active top (BT5-029 buried under it).
    #[test]
    fn inherited_dp_when_top_is_garurumon_named() {
        let reg = Registry::new(vec![&CARD, &METALGARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack(1, &["BT5-029", "T-MG"])); // MetalGarurumon top, BT5-029 inherited
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000); // 11000 + 1000 (Garurumon in name)
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[0] contributes ＜Jamming＞ (proven above), so
    /// the fold lands a `MOD\tBT5-029` record.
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
        let reg = Registry::new(vec![&CARD, &WEREGARU, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack(1, &["T-WG", "BT5-029"]));
        g.players[0].battle.push(stack(99, &["T-DEL"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
