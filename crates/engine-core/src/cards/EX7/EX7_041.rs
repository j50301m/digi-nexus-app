//! EX7-041 Tortomon（トータモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, Vaccine, [Reptile]/[NSp].
//! Digivolve: Black Lv.3: Cost 2.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSp] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [Opponent's Turn] Your opponent's effects can't delete this Digimon.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)
//!
//! Q&A references: Q3851.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX7-041",
    name: "トータモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[NSp] trait: Cost 2 (colour-free trait line).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::NSP],
    properties: &[Property::Blocker],
    persistent: &[
        // [Opponent's Turn] your opponent's effects can't delete this Digimon (opponent-scoped
        // effect-deletion immunity, live only on the opponent's turn — Q3851: the DP→0 rule
        // check is NOT gated).
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::DeletionByOpponentEffects)],
            },
        },
        // Inherited ＜Reboot＞: a role-scoped grant, live only while buried under a carrier.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Reboot)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-041"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [Opponent's Turn] effect-deletion immunity: live on the opponent's turn, OFF on your own turn.
    #[test]
    fn effect_deletion_immunity_only_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-041"]));
        g.turn = 1; // the OPPONENT's turn
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "opponent's effects can't delete this on the opponent's turn"
        );
        g.turn = 0; // your own turn → the [Opponent's Turn] immunity is off
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "no effect-deletion immunity on your own turn"
        );
    }

    // End-to-end: on the opponent's turn, the OPPONENT's delete effect is blocked.
    #[test]
    fn opponent_effect_deletion_blocked_on_their_turn() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-XDEL",
            name: "OppDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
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
        let reg = Registry::new(vec![&CARD, &OPP_DELETER]);
        let mut g = base_game();
        g.turn = 1; // the opponent acts
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["EX7-041"]));
        g.players[1].battle.push(inst(10, &["T-XDEL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 10 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the opponent's delete effect is blocked on their turn"
        );
    }

    // Scope: on the opponent's turn, YOUR OWN effect still deletes Tortomon — the card
    // only bars the OPPONENT's effects. Driven cross-turn via an own-side `OnAnyDeletion`
    // observer (the own effect resolves DURING the opponent's turn, inside the window). Revert
    // the persistent to the unscoped `DeletionByEffects` → wrongly blocked → fails.
    #[test]
    fn own_effect_still_deletes_on_opponents_turn() {
        // p1 [Main]: delete p0's iid 9 (the trigger fodder).
        static OPP_FODDER_KILLER: CardDef = CardDef {
            number: "T-FKILL",
            name: "Fodderkillmon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(9),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p0 observer: when any Digimon is deleted, p0's OWN effect deletes Tortomon (iid 1).
        static OWN_OBSERVER: CardDef = CardDef {
            number: "T-OOBS",
            name: "OwnObservermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::OnAnyDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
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
        static FODDER: CardDef = CardDef {
            number: "T-FOD",
            name: "Foddermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_FODDER_KILLER, &OWN_OBSERVER, &FODDER]);
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — Tortomon's window is LIVE
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["EX7-041"]));
        g.players[0].battle.push(inst(9, &["T-FOD"]));
        g.players[0].battle.push(inst(5, &["T-OOBS"]));
        g.players[1].battle.push(inst(10, &["T-FKILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 9),
            "the fodder really died (the observer had its trigger)"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "YOUR OWN effect deletes Tortomon inside the [Opponent's Turn] window"
        );
    }

    // Q3851 (revert-proof direction): DP reduced to 0 by an opponent's effect ON THEIR TURN →
    // the §17 rule check deletes Tortomon (`Cause::DpZero`, `by_player: None`). Revert to the
    // unscoped `DeletionByEffects` (which gates `DpZero`) → wrongly survives → fails.
    #[test]
    fn dp_zero_rule_deletion_not_prevented() {
        static REDUCER: CardDef = CardDef {
            number: "T-RED",
            name: "Reducemon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -4000, // Tortomon prints 4000 DP → 0
                                duration: crate::DurationData::UntilNextTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &REDUCER]);
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — the immunity window is LIVE
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["EX7-041"]));
        g.players[1].battle.push(inst(10, &["T-RED"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 10 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "DP→0 rule deletion is NOT an opponent's effect deletion (Q3851)"
        );
    }

    // Inherited ＜Reboot＞ grants to the carrier while Tortomon is a digivolution card under it.
    #[test]
    fn inherited_reboot_grants_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-041", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "the carrier gains ＜Reboot＞ from the buried Tortomon"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[1] (inherited) contributes ＜Reboot＞ (proven
    /// above), so the fold lands a `MOD\tEX7-041` record. Tortomon is buried (not the active
    /// top), so persistent[0]'s own effect-deletion immunity never applies here, and the
    /// deletion resolves normally.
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-041", "T-CAR"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
