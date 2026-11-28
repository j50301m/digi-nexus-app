//! BT5-030 Neptunemon（ネプトゥーンモン） — Blue Digimon, Lv.6, DP 10000, play cost 10, Mega, [Shaman/Olympos XII],
//! Vaccine.
//! Digivolve: Blue Lv.5: Cost 2.
//! Effect: [Opponent's Turn] This Digimon can't be attacked.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1307, Q1309.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-030",
    name: "ネプトゥーンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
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
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::BeingAttacked)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // On the opponent's turn, a suspended Neptunemon can't be chosen as an attack target.
    #[test]
    fn cannot_be_attacked_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // player 1's turn — Neptunemon's controller (p0) is the opponent
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(inst(1, "BT5-030", true)); // p0's suspended Neptunemon
        g.players[1].battle.push(inst(10, "T-ATK", false)); // p1's attacker
        // The §11-2-7-1 target list for the attacker must NOT include Neptunemon.
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        let can_target_neptunemon = legal.iter().any(|a| {
            matches!(
                a,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Digimon(1)
                }
            )
        });
        assert!(
            !can_target_neptunemon,
            "Neptunemon can't be attacked on the opponent's turn"
        );
    }

    // On Neptunemon's OWN turn, the immunity is inactive (the modifier is [Opponent's Turn]).
    #[test]
    fn attackable_on_own_turn() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0; // Neptunemon's controller's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(inst(1, "BT5-030", false));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::BeingAttacked)),
            "the can't-be-attacked immunity is inactive on Neptunemon's own turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the persistent contributes
    /// `Immune(BeingAttacked)` (proven above), so the fold lands a `MOD\tBT5-030` record.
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, "BT5-030", false));
        g.players[1].battle.push(inst(99, "T-DEL", false)); // owned by the turn player (p1)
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
