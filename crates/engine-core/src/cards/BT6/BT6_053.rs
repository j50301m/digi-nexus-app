//! BT6-053 Eldradimon（エルドラディモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, [Mutant], Data.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [Opponent's Turn] Your opponent's effects can't reduce this Digimon's DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT6-053",
    name: "エルドラディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::SecurityAttack(1)],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::DpReductionByOpponentEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Security Attack +1＞ is always present.
    #[test]
    fn has_printed_security_attack() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT6-053"]));
        g.turn = 0;
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    // [Opponent's Turn]: an opponent's effect-driven -3000 ModifyDp is blocked; on your turn it isn't.
    #[test]
    fn dp_reduction_immunity_only_on_opponent_turn() {
        static REDUCER: CardDef = CardDef {
            number: "T-RED",
            name: "Reducemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(iid) =
                            ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(iid),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &REDUCER]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn — Eldradimon (p0's) is protected
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // 5 on p1's side
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT6-053"])); // p0's protected Mega
        g.players[1].battle.push(inst(10, &["T-RED"])); // p1's reducer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            12000,
            "DP reduction blocked on the opponent's turn"
        );
    }

    // The immunity is SCOPED: inside the live [Opponent's Turn] window, YOUR OWN effect still
    // reduces Eldradimon's DP (the printed text prohibits only "your opponent's effects"). The
    // own effect is driven cross-turn by an own-side observer (the ST13-13 pattern). Revert the
    // persistent to unscoped `DpReduction` → the own-side reduction is blocked → this fails.
    #[test]
    fn own_effect_still_reduces_dp_on_opponents_turn() {
        // p1 [Main]: delete p0's iid 9 (the trigger fodder).
        static FODDER_KILLER: CardDef = CardDef {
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
        // p0 observer: when any Digimon is deleted, p0's OWN effect reduces iid 1 by 3000.
        static OWN_OBSERVER: CardDef = CardDef {
            number: "T-OOBS",
            name: "OwnObservermon",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::OnAnyDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static FODDER: CardDef = CardDef {
            number: "T-FOD",
            name: "Foddermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FODDER_KILLER, &OWN_OBSERVER, &FODDER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the [Opponent's Turn] window is LIVE
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT6-053"]));
        g.players[0].battle.push(inst(9, &["T-FOD"]));
        g.players[0].battle.push(inst(5, &["T-OOBS"]));
        g.players[1].battle.push(inst(20, &["T-FKILL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "precondition: the window is live"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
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
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            9000,
            "YOUR OWN effect still reduces the DP inside the [Opponent's Turn] window"
        );
    }
}
