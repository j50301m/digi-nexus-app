//! BT5-064 BlackGaogamon（ブラックガオガモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beast], Data.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] While this Digimon has ＜Reboot＞, it gains ＜Jamming＞. (This Digimon
//!            can't be deleted in battles against Security Digimon.)
//! Security: (none)
//!
//! N8 (BT2-057/063 precedent): the inherited box BOTH reads an effective keyword
//! (＜Reboot＞) AND grants one (＜Jamming＞) — `PersistentApply::KeywordGate { reads: Reboot,
//! grants: [Jamming] }`. `ActiveAt::Inherited` (lives as a digivolution card under the active
//! Digimon), `Scope::This`, `[Your Turn]`. The engine evaluates `reads` one level down the
//! Iteration, so ＜Reboot＞ counts however it was granted.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-064",
    name: "ブラックガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::BEAST],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::KeywordGate {
            reads: Property::Reboot,
            grants: &[Property::Jamming],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 top with PRINTED ＜Reboot＞ — the gate should open and grant ＜Jamming＞.
    static REBOOT_TOP: CardDef = CardDef {
        number: "T-RBT",
        name: "リブートモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        properties: &[Property::Reboot],
        ..CardDef::EMPTY
    };
    // A plain Lv.5 top with no ＜Reboot＞ — the gate stays closed.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_jamming_while_top_has_reboot_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &REBOOT_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(stack_of(1, &["BT5-064", "T-RBT"])); // top HAS Reboot
        g.players[0].battle.push(stack_of(2, &["BT5-064", "T-PLN"])); // top lacks Reboot
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "Reboot ⇒ Jamming"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "no Reboot ⇒ no Jamming"
        );
    }

    #[test]
    fn no_grant_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &REBOOT_TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn ⇒ [Your Turn] inactive for p0
        g.players[0].battle.push(stack_of(1, &["BT5-064", "T-RBT"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited gate contributes ＜Jamming＞ (proven above),
    /// so the fold lands a `MOD\tBT5-064` record.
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
        let reg = Registry::new(vec![&CARD, &REBOOT_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT5-064", "T-RBT"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
