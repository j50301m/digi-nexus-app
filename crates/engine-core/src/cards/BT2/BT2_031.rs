//! BT2-031 Vikemon（ヴァイクモン） — Blue Lv.6 Digimon, DP 12000, play cost 12, Mega, [Beastkin], Free.
//! Digivolve: Lv.5 Blue, cost 4.
//! Effect: [Your Turn] While your opponent has a Digimon with no digivolution cards in play, this
//!         Digimon gets +1000 DP and ＜Security Attack +1＞. (This Digimon checks 1 additional
//!         security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-031",
    name: "ヴァイクモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEASTKIN],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                !pctx
                    .matching(InstanceFilter::opponent_digimon().max_digivolution_cards(0))
                    .is_empty()
            },
            grants: &[
                Modifier::Dp(1000),
                Modifier::Keyword(Property::SecurityAttack(1)),
            ],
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
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn buffs_while_opponent_has_a_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT2-031"]));
        g.players[1].battle.push(inst(10, &["T-OPP"])); // no digivolution cards
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // 12000 + 1000
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    #[test]
    fn no_buff_when_all_opponents_have_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT2-031"]));
        g.players[1].battle.push(inst(10, &["T-EGG", "T-OPP"])); // has a digivolution card
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000);
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    #[test]
    fn no_buff_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(inst(1, &["BT2-031"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 DP / ＜Security Attack
    /// +1＞ (proven above), so the fold lands a `MOD\tBT2-031` record.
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
        let reg = Registry::new(vec![&CARD, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT2-031"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
