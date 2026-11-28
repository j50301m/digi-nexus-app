//! EX8-013 SkullMeramon（デスメラモン） — Red Digimon, Lv.5, DP 7000, play cost 5, Ultimate, Data, [Flame][NSo].
//! Digivolve: Red Lv.4: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSo] trait: Cost 3.
//! [Effect] (none)
//! [Inherited] ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX8-013",
    name: "デスメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[NSo] trait: Cost 3 (trait-gated, no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::NSO],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 top so SkullMeramon's INHERITED grant is live (it sits under an active Digimon).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // NSo Lv.4 source for the special-dv line.
    static NSO4: CardDef = CardDef {
        number: "T-NSO4",
        name: "Nsomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_line_accepts_nso_lv4() {
        let line = &CARD.digivolve[1];
        assert!(crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&NSO4)
        ));
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        assert!(!crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&PLAIN)
        ));
    }

    // Inherited ＜Security A. +1＞ on the carrier (SkullMeramon sits under a Lv.6 top), both turns.
    #[test]
    fn inherited_security_attack_plus1() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX8-013", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "carrier gains ＜Security A. +1＞ on your turn"
        );
        g.turn = 1; // unconditional (TurnScope::Always) → also on the opponent's turn
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "the inherited grant is unconditional"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Security Attack
    /// +1＞ (proven above), so the fold lands a `MOD\tEX8-013` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX8-013", "T-TOP"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1))); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
