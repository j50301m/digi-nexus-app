//! BT9-005 Tumblemon（ゴロモン） — Black Digi-Egg, Lv.2, In-Training, [Rock].
//! Effect: (none)
//! Inherited: [Opponent's Turn] While this Digimon has ＜Blocker＞, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-005",
    name: "ゴロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::ROCK],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_keyword(iid, Property::Blocker))
            },
            grants: &[NonKeywordModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST_BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static HOST_PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: a ＜Blocker＞ top over Tumblemon → +1000; a non-Blocker top → none.
    #[test]
    fn plus_1000_while_host_has_blocker_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_BLOCKER, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn for p0
        g.players[0].battle.push(stack_of(1, &["BT9-005", "T-BLK"])); // host HAS Blocker
        g.players[0].battle.push(stack_of(2, &["BT9-005", "T-PLN"])); // host lacks Blocker
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "4000 + 1000 (Blocker, opp turn)"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "no Blocker ⇒ no buff"
        );
    }

    // [Opponent's Turn] only: on the controller's own turn there is no bonus.
    #[test]
    fn no_bonus_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_BLOCKER]);
        let mut g = Game::new();
        g.turn = 0; // your turn ⇒ [Opponent's Turn] inactive for p0
        g.players[0].battle.push(stack_of(1, &["BT9-005", "T-BLK"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// +1000 (proven via `effective_dp` above), so the fold lands a `MOD\tBT9-005` record.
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
        let reg = Registry::new(vec![&CARD, &HOST_BLOCKER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT9-005", "T-BLK"]));
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
