//! BT8-063 Ginryumon（ギンリュウモン） — Black Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Beast Dragon]/[X-Antibody], Vaccine.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Opponent's Turn] While this Digimon has [X-Antibody] in its traits, it gains
//!            ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!            the opponent to attack it instead.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-063",
    name: "ギンリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| crate::card_query::catalog::bt8_063::TRAIT_EXACT_1.matches(&d))
            },
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An X-Antibody Lv.5 top — the carrier HAS the trait, so the inherited grants ＜Blocker＞.
    static X_TOP: CardDef = CardDef {
        number: "T-XTOP",
        name: "Xmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A non-X-Antibody Lv.5 top — carrier lacks the trait → no grant.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] + an [X-Antibody] carrier over Ginryumon → ＜Blocker＞. The box is
    // `ActiveAt::Inherited`, so Ginryumon must be a digivolution card UNDER a carrier whose CURRENT
    // top carries [X-Antibody] ("this Digimon" = the carrier, §4-3-3) — a naked Ginryumon on top
    // scans as `ActiveAt::Top` and its inherited box is dormant.
    #[test]
    fn blocker_when_carrier_has_x_antibody_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &X_TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        // X-Antibody top OVER Ginryumon → the carrier has [X-Antibody] → the inherited box grants.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-063", "T-XTOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "an [X-Antibody] carrier over Ginryumon gains ＜Blocker＞ on the opponent's turn"
        );
    }

    // A non-X-Antibody top carrying the Ginryumon inherited box → no grant (the TOP lacks the trait).
    #[test]
    fn no_blocker_when_top_lacks_x_antibody() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &X_TOP]);
        let mut g = Game::new();
        g.turn = 1;
        // Plain top over Ginryumon: the carrier's CURRENT trait set has no [X-Antibody].
        g.players[0].battle.push(stack_of(1, &["BT8-063", "T-PLN"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the carrier's top lacks [X-Antibody] → no ＜Blocker＞"
        );
        // An X-Antibody top over Ginryumon: the carrier HAS the trait → grant.
        g.players[0]
            .battle
            .push(stack_of(2, &["BT8-063", "T-XTOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "an [X-Antibody] top carrier gains ＜Blocker＞"
        );
    }

    // [Opponent's Turn] gate: no ＜Blocker＞ on the controller's own turn.
    #[test]
    fn no_blocker_on_your_own_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // controller's own turn
        g.players[0].battle.push(stack_of(1, &["BT8-063"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Opponent's Turn] only — no ＜Blocker＞ on your own turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// ＜Blocker＞ (proven above), so the fold lands a `MOD\tBT8-063` record.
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
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-063", "T-XTOP"]));
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
