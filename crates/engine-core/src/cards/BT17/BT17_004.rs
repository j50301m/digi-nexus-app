//! BT17-004 Argomon（アルゴモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Mutant].
//! Effect: (none)
//! Inherited: [Opponent's Turn] While this Digimon is [Argomon], it gains ＜Blocker＞.
//! Security: (none)

use crate::card_query::catalog::bt17_004 as query;
use crate::cards::prelude::*;

fn inherited_argomon_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-004",
    name: "アルゴモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MUTANT],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_argomon_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Argomon]-named carrier (e.g. BT17-051 Argomon) that this egg sits UNDER — "this Digimon
    // is [Argomon]" holds for the carrier, so the inherited grant is live.
    static ARGOMON_TOP: CardDef = CardDef {
        number: "T-ARGO",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // A non-Argomon top (a champion that buries the egg) — the carrier is no longer [Argomon].
    static OTHER_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] [Inherited]: an [Argomon]-named carrier with this egg buried under it gains
    // ＜Blocker＞ on the opponent's turn (BT17-051 Argomon digivolved onto this egg-source).
    #[test]
    fn argomon_carrier_gains_blocker_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &ARGOMON_TOP, &OTHER_TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-004", "T-ARGO"])); // egg under Argomon carrier
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Argomon] carrier over this egg, opponent's turn → ＜Blocker＞"
        );
    }

    // On YOUR turn the `[Opponent's Turn]` grant is inactive even though the carrier is [Argomon].
    #[test]
    fn no_blocker_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &ARGOMON_TOP, &OTHER_TOP]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-004", "T-ARGO"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "your turn → the [Opponent's Turn] grant is off"
        );
    }

    // Buried under a non-Argomon top: "this Digimon is [Argomon]" is false → no ＜Blocker＞.
    #[test]
    fn buried_under_non_argomon_no_blocker() {
        let reg = Registry::new(vec![&CARD, &OTHER_TOP]);
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-004", "T-OTOP"])); // Argomon buried
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the carrier is no longer [Argomon] → no grant"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// ＜Blocker＞ (proven above), so the fold lands a `MOD\tBT17-004` record.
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
        let reg = Registry::new(vec![&CARD, &ARGOMON_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-004", "T-ARGO"]));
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
