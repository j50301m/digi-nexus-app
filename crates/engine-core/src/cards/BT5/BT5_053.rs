//! BT5-053 Deramon（デラモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Avian], Data.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [Your Turn] For each other suspended Digimon you have in play, this Digimon gets +2000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT5-053",
    name: "デラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::AVIAN],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(
                    InstanceFilter::your_digimon()
                        .suspended(true)
                        .exclude(pctx.self_iid.clone()),
                )
                .nonzero()
            },
            grants: &[CountedModifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    #[test]
    fn gains_2000_per_other_suspended_digimon_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(inst(1, "BT5-053", true)); // Deramon itself suspended — excluded
        g.players[0].battle.push(inst(2, "T-ALLY", true)); // an OTHER suspended ally → +2000
        g.players[0].battle.push(inst(3, "T-ALLY", false)); // unsuspended ally → not counted
        // 7000 + 2000 (one other suspended) = 9000. Deramon's own suspension does NOT add.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 9000);
    }

    #[test]
    fn no_buff_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(inst(1, "BT5-053", false));
        g.players[0].battle.push(inst(2, "T-ALLY", true));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "[Your Turn] inactive on opp turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT5-053` record.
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
        let reg = Registry::new(vec![&CARD, &ALLY, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, "BT5-053", true));
        g.players[0].battle.push(inst(2, "T-ALLY", true));
        g.players[0].battle.push(inst(99, "T-DEL", false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 9000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
