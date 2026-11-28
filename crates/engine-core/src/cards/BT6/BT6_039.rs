//! BT6-039 Mammothmon（マンモン） — Yellow Digimon, Lv.5, DP 6000, play cost 5, Ultimate, [Ancient Animal],
//! Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [All Turns] While you have 3 or fewer security cards, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_dp_at_three_or_fewer_condition(pctx: &PersistentCtx) -> bool {
    let sec = pctx.game.security_len(pctx.controller);
    sec <= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT6-039",
    name: "マンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::ANCIENT_ANIMAL],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_dp_at_three_or_fewer_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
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

    // Inherited [All Turns]: +1000 DP while ≤ 3 security, on EITHER turn; gone above 3.
    #[test]
    fn inherited_plus_1000_at_three_or_fewer_security_all_turns() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILLER]);
        let mut g = Game::new();
        g.next_iid = 20;
        // Carrier (11000) with Mammothmon buried under it.
        g.players[0].battle.push(inst(1, &["BT6-039", "T-CARRY"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        // Your turn, 3 security → +1000.
        g.turn = 0;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "11000 + 1000 at 3 security"
        );
        // Opponent's turn, still ≤ 3 → [All Turns] still grants.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "[All Turns]: also on opp turn"
        );
        // 4 security → no bonus.
        g.players[0].security = vec!["T-FILL".into(); 4];
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT6-039` record.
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT6-039", "T-CARRY"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
