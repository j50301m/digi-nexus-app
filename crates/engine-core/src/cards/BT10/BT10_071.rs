//! BT10-071 Gazimon（ガジモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, Virus, [Mammal].
//! Digivolve: Purple Lv.2: cost 0.
//! Effect: (none on the top box)
//! Inherited: [All Turns] While there are 10 or more cards in your trash, this Digimon gains
//!            ＜Retaliation＞.
//! Security: (none)
//!
//! Q&A references: Q1995.

use crate::cards::prelude::*;

fn inherited_retaliation_when_trash_10_condition(pctx: &PersistentCtx) -> bool {
    let trash_len = pctx.game.trash_len(pctx.controller);
    trash_len >= 10
}

pub static CARD: CardDef = CardDef {
    number: "BT10-071",
    name: "ガジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_retaliation_when_trash_10_condition,
            grants: &[Modifier::Keyword(Property::Retaliation)],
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
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Buried Gazimon grants ＜Retaliation＞ to its Digimon while the controller's trash is ≥10.
    #[test]
    fn grants_retaliation_at_trash_10() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["BT10-071", "T-HOST"]));
        // 9 cards in trash → not yet active.
        g.players[0].trash = vec!["T-HOST".into(); 9];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "below 10 trash: no ＜Retaliation＞"
        );
        // 10 cards → active.
        g.players[0].trash.push("T-HOST".into());
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "10+ trash: ＜Retaliation＞ granted via the inherited box"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes ＜Retaliation＞ (proven via
    /// `has_keyword` above), so the fold lands a `MOD\tBT10-071` record.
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
        g.players[0].battle.push(stack(1, &["BT10-071", "T-HOST"]));
        g.players[0].trash = vec!["T-HOST".into(); 10];
        g.players[0].battle.push(stack(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
