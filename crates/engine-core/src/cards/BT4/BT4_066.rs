//! BT4-066 Golemon（ゴーレモン） — Black Digimon, Lv.4, DP 3000, play cost 4, Champion, [Mineral], Virus.
//! Digivolve: cost 2 from a Lv.3 Black.
//! Effect: [All Turns] All of your black Digimon get +1000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1221.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-066",
    name: "ゴーレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINERAL],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourColor(Color::Black),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OTHER_BLK: CardDef = CardDef {
        number: "T-OBLK",
        name: "OtherBlackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn buffs_all_your_black_including_self() {
        let reg = Registry::new(vec![&CARD, &OTHER_BLK, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT4-066"])); // Golemon itself (black)
        g.players[0].battle.push(inst(2, &["T-OBLK"])); // another black
        g.players[0].battle.push(inst(3, &["T-RED"])); // red — unaffected
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "Golemon buffs itself (Q1221)"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000 + 1000,
            "another black gets +1000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            4000,
            "a red Digimon is unaffected"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +1000 to itself (Q1221,
    /// proven via `effective_dp` above), so the fold lands a `MOD\tBT4-066` record.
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT4-066"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
