//! BT6-057 ToyAgumon（トイアグモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Puppet], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [All Turns] While this Digimon has ＜Blocker＞, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-057",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PUPPET],
    persistent: &[Persistent {
        // [All Turns] While this Digimon has <Blocker>, it gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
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
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_plus_1000_while_host_has_printed_blocker() {
        let reg = Registry::new(vec![&CARD, &HOST_BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        // ToyAgumon (digivolution card) inherited under a printed-<Blocker> host.
        g.players[0].battle.push(stack_of(1, &["BT6-057", "T-BLK"]));
        // 2000 printed + 1000 (has <Blocker>) = 3000. Termination here also proves the
        // keyword-reading persistent does not recurse.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    #[test]
    fn no_bonus_without_blocker() {
        let reg = Registry::new(vec![&CARD, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-057", "T-PLN"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000); // no <Blocker> ⇒ no +1000
    }

    #[test]
    fn counts_buff_granted_blocker_too() {
        // A <Blocker> GRANTED by a buff still satisfies "has <Blocker>".
        let reg = Registry::new(vec![&CARD, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        let mut inst = stack_of(1, &["BT6-057", "T-PLN"]);
        inst.buffs_mut().push(Buff::rule(
            BuffKind::Keyword(Kw::Blocker),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(inst);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    #[test]
    fn bonus_applies_on_opponents_turn_too() {
        // [All Turns]: live regardless of whose turn it is.
        let reg = Registry::new(vec![&CARD, &HOST_BLOCKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(stack_of(1, &["BT6-057", "T-BLK"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT6-057` record.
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
        g.players[0].battle.push(stack_of(1, &["BT6-057", "T-BLK"]));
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
