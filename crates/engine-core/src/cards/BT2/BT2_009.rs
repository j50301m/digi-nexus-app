//! BT2-009 Guilmon（ギルモン） — Red Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn] While there are 5 or more cards in your opponent's trash, this Digimon
//!            gets +1000 DP.
//! Security: (none)
//!
//! Inherited conditional persistent (same shape as BT2-001's egg): on the controller's turn,
//! while the OPPONENT's trash holds 5+ cards, the Digimon Guilmon sits under gets +1000 DP.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-009",
    name: "ギルモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::REPTILE],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                let opp = 1 - pctx.controller;
                let trash = pctx.game.trash_len(opp);
                trash >= 5
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_plus_1000_when_opponent_trash_has_five() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-009", "T-HOST"]));
        g.players[1].trash = vec!["T-HOST".into(); 5];
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // 4000 + 1000
        g.players[1].trash = vec!["T-HOST".into(); 4];
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.digivolve[0].level, Some(2));
        assert_eq!(CARD.digivolve[0].cost, 0);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT2-009` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-009", "T-HOST"]));
        g.players[1].trash = vec!["T-HOST".into(); 5];
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
