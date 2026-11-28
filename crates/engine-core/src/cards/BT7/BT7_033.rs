//! BT7-033 Bulkmon（バルクモン） — Yellow Digimon, Lv.4, DP 5000, play cost 4, Champion, [Dragonkin], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Opponent's Turn] While you have 3 or more security cards, this Digimon gains
//!            ＜Blocker＞.
//! Security: (none)

use crate::cards::prelude::*;

/// "While you have 3 or more security cards, this Digimon gains ＜Blocker＞." Reads the controller's
/// security count from the persistent ctx (out-of-range controller → 0 → no grant, B1 zero-panic).
fn blocker_while_three_security_condition(pctx: &PersistentCtx) -> bool {
    let sec = pctx.game.security_len(pctx.controller);
    sec >= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT7-033",
    name: "バルクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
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
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: blocker_while_three_security_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 host carrying Bulkmon as a digivolution card → the inherited box is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn has_blocker(security: usize, opponent_turn: bool) -> bool {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = Game::new();
        g.turn = if opponent_turn { 1 } else { 0 }; // p0 holds the Digimon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(stack(1, &["BT7-033", "T-HOST"]));
        g.players[0].security = vec!["T-FILL".into(); security];
        crate::has_keyword(&g, &reg, 1, Property::Blocker)
    }

    #[test]
    fn blocker_at_three_or_more_security_on_opponent_turn() {
        assert!(has_blocker(3, true), "3 security → ＜Blocker＞");
        assert!(has_blocker(5, true), "5 security → ＜Blocker＞");
    }

    #[test]
    fn no_blocker_below_three_or_on_your_turn() {
        assert!(!has_blocker(2, true), "2 security → no ＜Blocker＞");
        assert!(
            !has_blocker(4, false),
            "[Opponent's Turn] gate: no ＜Blocker＞ on your own turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// ＜Blocker＞ (proven above), so the fold lands a `MOD\tBT7-033` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack(1, &["BT7-033", "T-HOST"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(stack(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
