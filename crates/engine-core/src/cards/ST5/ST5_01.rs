//! ST5-01 Kapurimon（カプリモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon has ＜Blocker＞, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST5-01",
    name: "カプリモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        // [Your Turn] While this Digimon has <Blocker>, it gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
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
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static HOST_PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_plus_1000_while_host_has_printed_blocker_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_BLOCKER]);
        let mut g = Game::new();
        g.turn = 0; // controller's (p0) turn
        // Kapurimon (egg) inherited under a printed-<Blocker> host.
        g.players[0].battle.push(stack_of(1, &["ST5-01", "T-BLK"]));
        // 2000 printed + 1000 (has <Blocker>, [Your Turn]) = 3000. Termination here also
        // proves the keyword-reading persistent does not recurse.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    #[test]
    fn no_bonus_without_blocker() {
        let reg = Registry::new(vec![&CARD, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["ST5-01", "T-PLN"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000); // no <Blocker> ⇒ no +1000
    }

    #[test]
    fn counts_buff_granted_blocker_too() {
        // A <Blocker> GRANTED by a buff (e.g. ST5-09 MetalGreymon) still satisfies "has
        // <Blocker>": has_keyword sees the granted keyword, so +1000 applies.
        let reg = Registry::new(vec![&CARD, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        let mut inst = stack_of(1, &["ST5-01", "T-PLN"]);
        inst.buffs_mut().push(Buff::rule(
            BuffKind::Keyword(Kw::Blocker),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(inst);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        // [Your Turn] only: on the opponent's (p1's) turn the bonus is inactive.
        let reg = Registry::new(vec![&CARD, &HOST_BLOCKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(stack_of(1, &["ST5-01", "T-BLK"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000); // no +1000 off-turn
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST5-01` record.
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
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST5-01", "T-BLK"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
