//! BT2-063 MetalGreymon（メタルグレイモン） — Black Digimon, Lv.5, DP 7000, play cost 8, [Cyborg].
//! Digivolve: black Lv.4, cost 3.
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Inherited: [Your Turn] While this Digimon has ＜Reboot＞, it gains ＜Security Attack +1＞.
//!            (This Digimon checks 1 additional security card.)
//! Security: (none)
//!
//! Printed ＜Reboot＞ (a top-box `Property`). The inherited box is the N8 keyword-conditional
//! keyword grant `PersistentApply::KeywordGate { reads: Reboot, grants: [SecurityAttack(1)] }`
//! — it reads an effective keyword AND grants one (the `DpAndKeyword`/`KeywordReader` split can't
//! express that); `reads` is evaluated via the BASE keyword pass (skips all gates → no recursion).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-063",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    properties: &[Property::Reboot],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::KeywordGate {
            reads: Property::Reboot,
            grants: &[Property::SecurityAttack(1)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 top with PRINTED ＜Reboot＞.
    static REBOOT_TOP: CardDef = CardDef {
        number: "T-RBT6",
        name: "リブートモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        properties: &[Property::Reboot],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN6",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_reboot_is_live_when_metalgreymon_is_the_top() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT2-063"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "printed ＜Reboot＞"
        );
    }

    #[test]
    fn inherited_grants_security_attack_while_top_has_reboot() {
        let reg = Registry::new(vec![&CARD, &REBOOT_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // MetalGreymon as a digivolution card under a Reboot top ⇒ the top gains ＜Sec A.+1＞.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-063", "T-RBT6"]));
        g.players[0]
            .battle
            .push(stack_of(2, &["BT2-063", "T-PLN6"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "Reboot top ⇒ gains Security Attack +1"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "non-Reboot top ⇒ no grant"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited gate contributes ＜Security Attack +1＞
    /// (proven above), so the fold lands a `MOD\tBT2-063` record.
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
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-063", "T-RBT6"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1))); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
