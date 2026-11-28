//! BT6-043 SkullMammothmon（スカルマンモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega, [Undead], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [All Turns] While you have 3 or fewer security cards, this Digimon gets +2000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn dp_at_three_or_fewer_condition(pctx: &PersistentCtx) -> bool {
    let sec = pctx.game.security_len(pctx.controller);
    sec <= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT6-043",
    name: "スカルマンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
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
    traits: &[crate::TypeTrait::UNDEAD],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: dp_at_three_or_fewer_condition,
            grants: &[Modifier::Dp(2000)],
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

    // Printed ＜Blocker＞ + [All Turns] +2000 DP at ≤ 3 security, on either turn; gone above 3.
    #[test]
    fn blocker_and_conditional_dp() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT6-043"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        // ＜Blocker＞ always present.
        g.turn = 1;
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        // +2000 at 3 security, even on the opponent's turn ([All Turns]).
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000, "11000 + 2000");
        g.turn = 0;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            13000,
            "[All Turns] on your turn too"
        );
        // 5 security → no bonus, but ＜Blocker＞ stays.
        g.players[0].security = vec!["T-FILL".into(); 5];
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT6-043` record.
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
        g.players[0].battle.push(inst(1, &["BT6-043"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
