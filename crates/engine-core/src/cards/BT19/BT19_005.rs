//! BT19-005 Hopmon（ホップモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Baby Dragon].
//! Effect: (none)
//! Inherited: [Opponent's Turn] While your opponent has a Digimon, this Digimon gains ＜Reboot＞.
//! Security: (none)

use crate::cards::prelude::*;

/// "While your opponent has a Digimon" — the opponent owns at least one field Digimon.
fn reboot_while_opponent_has_digimon_condition(pctx: &PersistentCtx) -> bool {
    !pctx.matching(InstanceFilter::opponent_digimon()).is_empty()
}

pub static CARD: CardDef = CardDef {
    number: "BT19-005",
    name: "ホップモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: reboot_while_opponent_has_digimon_condition,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (Hopmon buried) — a black Digimon.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] + opponent has a Digimon → carrier gains ＜Reboot＞.
    #[test]
    fn gains_reboot_on_opponent_turn_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1)
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-005", "T-HOST"])); // carrier owned by p0
        g.players[1].battle.push(stack_of(10, &["T-FOE"])); // opponent has a Digimon
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "gains ＜Reboot＞"
        );
    }

    // No ＜Reboot＞ when the opponent has no Digimon, or on your own turn.
    #[test]
    fn no_reboot_without_opponent_digimon_or_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn, but opponent board empty
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-005", "T-HOST"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "no opponent Digimon → no ＜Reboot＞"
        );
        // Opponent now has a Digimon, but it's YOUR turn → [Opponent's Turn] inactive.
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "your turn → inactive"
        );
        g.turn = 1;
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "opponent's turn + foe → ＜Reboot＞"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// ＜Reboot＞ (proven above), so the fold lands a `MOD\tBT19-005` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-005", "T-HOST"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
