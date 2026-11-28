//! BT14-062 Datamon（ナノモン） — Digimon / Black / Lv.5 / DP 6000 / play 6 / digivolve Black 2 from Lv.4
//! Traits: Machine · Form Ultimate · Attribute Virus
//! [Effect] [All Turns] This Digimon can't be deleted by your opponent's effects.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q2433.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-062",
    name: "ナノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::MACHINE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::DeletionByOpponentEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The self-immunity surfaces as a Modifier on Datamon.
    #[test]
    fn carries_deletion_by_effects_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT14-062"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(mods.contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)));
    }

    // An opponent's "delete" effect can't delete Datamon.
    #[test]
    fn opponent_delete_effect_cannot_delete() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-062"])); // protected
        g.players[1].battle.push(inst(2, &["T-OPP"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Datamon survives the opponent's delete effect"
        );
    }

    // (Q2433 scope): YOUR OWN "delete" effect still deletes Datamon — the card only bars
    // the OPPONENT's effects. Revert the grant to the unscoped `DeletionByEffects` → blocked → fails.
    #[test]
    fn own_delete_effect_still_deletes() {
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
        let reg = Registry::new(vec![&CARD, &OWN_DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-062"]));
        g.players[0].battle.push(inst(2, &["T-ODEL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "YOUR OWN effect deletes Datamon (only the opponent's effects are barred)"
        );
    }

    // Q2433: "Deletion will still occur … if this Digimon's DP is reduced to 0" — the §17 rule
    // check (`Cause::DpZero`, `by_player: None`) is not "an opponent's effect". Revert to the
    // unscoped `DeletionByEffects` (which gates `DpZero`) → wrongly blocked → fails.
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
                                delta: -6000, // Datamon prints 6000 DP → 0
                                duration: crate::DurationData::UntilNextTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &REDUCER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-062"]));
        g.players[1].battle.push(inst(2, &["T-RED"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "DP reduced to 0 → the §17 rule check deletes Datamon despite the immunity (Q2433)"
        );
    }
}
