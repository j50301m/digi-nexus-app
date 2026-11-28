//! EX3-002 Missimon（ミサイモン） — Black Digi-Egg, Lv.2, In-Training, [Machine], rarity U.
//! Effect: (none)
//! Inherited: [Opponent's Turn] While you have another Digimon with [D-Brigade] in its traits in
//!            play, this Digimon gains ＜Reboot＞. (Unsuspend this Digimon during your opponent's
//!            unsuspend phase.)
//! Security: (none)

use crate::cards::prelude::*;

/// Whether the carrier's controller has ANOTHER (≠ carrier) battle-area Digimon whose top card has
/// the [D-Brigade] trait.
fn another_dbrigade_in_play(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        Some(inst.iid()) != pctx.self_iid.clone()
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| {
                d.is_digimon() && crate::card_query::catalog::ex3_002::TRAIT_EXACT_1.matches(&d)
            })
    })
}

fn conditional_reboot_condition(pctx: &PersistentCtx) -> bool {
    another_dbrigade_in_play(pctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX3-002",
    name: "ミサイモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MACHINE],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: conditional_reboot_condition,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier top (Missimon sits under it) — any Digimon.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "コマンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Another [D-Brigade] Digimon in play (the condition).
    static DBRIGADE: CardDef = CardDef {
        number: "T-DB",
        name: "シールズドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    // A non-[D-Brigade] Digimon (does NOT satisfy the condition).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] + another [D-Brigade] in play → the carrier gains ＜Reboot＞.
    #[test]
    fn reboot_granted_on_opponent_turn_with_dbrigade() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &DBRIGADE]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["EX3-002", "T-CAR"]), inst(2, &["T-DB"])];
        g.turn = 1; // the OPPONENT's turn (p0 is Missimon owner)
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "carrier gains ＜Reboot＞ on the opponent's turn with another [D-Brigade] in play"
        );
        // On the controller's OWN turn the [Opponent's Turn] scope is inactive.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inactive on your turn"
        );
    }

    // No other [D-Brigade] Digimon → no ＜Reboot＞ even on the opponent's turn.
    #[test]
    fn no_reboot_without_dbrigade() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PLAIN]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["EX3-002", "T-CAR"]), inst(2, &["T-PL"])];
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "no ＜Reboot＞ without another [D-Brigade] Digimon in play"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// ＜Reboot＞ (proven above), so the fold lands a `MOD\tEX3-002` record.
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &DBRIGADE, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["EX3-002", "T-CAR"]), inst(2, &["T-DB"])];
        g.players[1].battle.push(inst(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
