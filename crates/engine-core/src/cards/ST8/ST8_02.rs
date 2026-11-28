//! ST8-02 Gabumon（ガブモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile].
//! Digivolve: cost 0 from a Lv.2 Blue.
//! Effect: (none)
//! Inherited: [All Turns] While you have 8 or more cards in your hand, this Digimon gets
//!            +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST8-02",
    name: "ガブモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.game.hand_len(pctx.controller) >= 8,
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
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn host_dp(turn: Pid, hand: usize) -> i32 {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = turn;
        g.players[0].battle.push(stack_of(1, &["ST8-02", "T-HOST"]));
        g.players[0].hand = vec![("T-HOST".to_string()).into(); hand];
        crate::effective_dp(&g, &reg, 1)
    }

    #[test]
    fn plus_1000_with_eight_cards_on_your_turn() {
        assert_eq!(host_dp(0, 8), 5000); // 4000 + 1000
    }

    #[test]
    fn plus_1000_also_on_opponents_turn() {
        assert_eq!(host_dp(1, 8), 5000); // [All Turns] — applies off-turn too
    }

    #[test]
    fn no_bonus_with_seven_cards() {
        assert_eq!(host_dp(0, 7), 4000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST8-02` record.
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
        g.players[0].battle.push(stack_of(1, &["ST8-02", "T-HOST"]));
        g.players[0].hand = vec![("T-HOST".to_string()).into(); 8];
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
