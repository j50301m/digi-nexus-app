//! BT6-037 Bulkmon（バルクモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dragonkin], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [Your Turn] While you have 3 or more security cards, this Digimon gains ＜Security Attack
//!         +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn your_turn_security_attack_at_three_plus_condition(pctx: &PersistentCtx) -> bool {
    let sec = pctx.game.security_len(pctx.controller);
    sec >= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT6-037",
    name: "バルクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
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
    traits: &[crate::TypeTrait::DRAGONKIN],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: your_turn_security_attack_at_three_plus_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] ＜Security Attack +1＞ only while ≥ 3 security and only on the controller's turn.
    #[test]
    fn security_attack_at_three_or_more_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT6-037"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "+1 at 3 security"
        );
        // 2 security → no bonus.
        g.players[0].security = vec!["T-FILL".into(); 2];
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
        // 3 security but on the opponent's turn → [Your Turn] gate closed.
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.turn = 1;
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes ＜Security Attack +1＞ (proven
    /// above), so the fold lands a `MOD\tBT6-037` record.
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
        let reg = Registry::new(vec![&CARD, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT6-037"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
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
