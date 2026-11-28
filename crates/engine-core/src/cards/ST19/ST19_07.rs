//! ST19-07 Tobucatmon（トブキャットモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Champion, [Puppet][X Antibody],
//! Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!            card, it isn't deleted.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST19-07",
    name: "トブキャットモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::X_ANTIBODY],
    properties: &[Property::Jamming],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 9000-DP Security Digimon that would normally delete the 5000 attacker.
    static BIG: CardDef = CardDef {
        number: "BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Jamming＞: attacking into security, Tobucatmon is NOT deleted even if it loses the
    // §13-1-8-3 Security-Digimon battle.
    #[test]
    fn jamming_survives_security_battle() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        // Tobucatmon (5000) attacks the player; p1's security top is a big Digimon that would win.
        g.players[0].battle = vec![inst(1, &["ST19-07"])];
        g.players[1].security = vec!["BIG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "＜Jamming＞: the attacker survives the Security-Digimon battle"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Barrier＞ (proven
    /// via `has_keyword` below), so the fold lands a `MOD\tST19-07` record. ＜Barrier＞'s own
    /// "trash security" cost is only payable against a `Cause::Battle` deletion, so an
    /// effect-caused `Op::Delete` (`Cause::Effect`) folds the modifier without raising a decision.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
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
        g.players[0].battle.push(inst(1, &["ST19-07", "T-HOST"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
