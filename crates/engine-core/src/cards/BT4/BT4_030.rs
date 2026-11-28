//! BT4-030 Beowolfmon（ベオウルフモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Hybrid, [Warrior], Variable,
//! rarity SR.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//!         [Opponent's Turn] While this Digimon's digivolution cards include a Digimon card with
//!         [Hybrid] in its form or a blue Tamer card, it can't be attacked.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1197, Q1195, Q1196.

use crate::cards::prelude::*;

/// Whether any digivolution card (under the top) of `self_iid` is a [Hybrid] form Digimon or a
/// blue Tamer. Reads the instance's stack below its active top.
fn has_hybrid_or_blue_tamer_under(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    inst.under_cards(pctx.registry).any(|(_, d)| {
        (d.printed_card_type() == CardType::Digimon
            && crate::card_query::catalog::bt4_030::TRAIT_EXACT_1.matches(&d))
            || (d.printed_card_type() == CardType::Tamer
                && d.printed_colors().contains(&Color::Blue))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT4-030",
    name: "ベオウルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    // Official attribute "Variable" has no engine `Attribute` variant → `Unknown` (Hybrid convention).
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    properties: &[Property::Jamming],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: has_hybrid_or_blue_tamer_under,
            grants: &[Modifier::Immune(Immunity::BeingAttacked)],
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
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PLAIN_UNDER: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Champion,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-OPPATK",
        name: "Oppattacker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn immune_to_attack_on_opponent_turn_with_hybrid_under() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER]);
        let mut g = Game::new();
        // Opponent's turn (turn = 1), Beowolfmon belongs to player 0.
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["T-HYBU", "BT4-030"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::BeingAttacked))
        );
    }

    #[test]
    fn immune_with_blue_tamer_under() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["T-BTMR", "BT4-030"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::BeingAttacked))
        );
    }

    #[test]
    fn not_immune_on_your_turn() {
        // [Opponent's Turn] scope: on the controller's own turn the immunity is absent.
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["T-HYBU", "BT4-030"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::BeingAttacked))
        );
    }

    #[test]
    fn not_immune_without_qualifying_under_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN_UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["T-PLAIN", "BT4-030"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::BeingAttacked))
        );
    }

    #[test]
    fn cannot_be_chosen_as_attack_target() {
        // End-to-end: an opponent attacker can't target the immune Beowolfmon (it falls out of the
        // legal attack targets), so no Digimon-target attack on it is offered.
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["T-HYBU", "BT4-030"])); // immune defender
        g.players[1].battle.push(inst(10, &["T-OPPATK"])); // opponent attacker (turn player)
        let reader = crate::sim::Reader::new(&g, &reg);
        assert!(
            !reader.can_attack(10, crate::AttackTargetData::Digimon(1)),
            "the immune Digimon can't be attacked"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the persistent contributes
    /// `Immune(BeingAttacked)` (proven above), so the fold lands a `MOD\tBT4-030` record.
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
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["T-HYBU", "BT4-030"]));
        g.players[1].battle.push(inst(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::BeingAttacked))
        ); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
