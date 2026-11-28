//! BT10-031 Pulsemon（パルスモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, Vaccine, [Beastkin].
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Bibimon]
//!         [Opponent's Turn] While you have 3 or fewer security cards, this Digimon gains ＜Blocker＞.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn conditional_blocker_condition(pctx: &PersistentCtx) -> bool {
    // "While you have 3 or fewer security cards" — the controller's own security stack.
    let security = pctx.game.security_len(pctx.controller);
    security <= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT10-031",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Bibimon] (§2-3-1-2 exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ビビモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: conditional_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] with ≤3 security → ＜Blocker＞; with >3 → not.
    #[test]
    fn conditional_blocker_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(inst(1, &["BT10-031"]));
        // 3 security → Blocker.
        g.players[0].security = vec!["T-FILL".into(); 3];
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "≤3 security on opp turn grants ＜Blocker＞"
        );
        // 4 security → no Blocker.
        g.players[0].security = vec!["T-FILL".into(); 4];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            ">3 security → no ＜Blocker＞"
        );
    }

    // On YOUR OWN turn the [Opponent's Turn] persistent is inactive even with low security.
    #[test]
    fn no_blocker_on_your_own_turn() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // controller's OWN turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["BT10-031"]));
        g.players[0].security = vec!["T-FILL".into(); 2];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Opponent's Turn] inactive on your own turn"
        );
    }

    // The [Bibimon] special line is registered (cost-0 exact-name digivolve source).
    #[test]
    fn bibimon_special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ビビモン") && r.cost == 0),
            "[Digivolve] 0 from [Bibimon] present"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the persistent contributes ＜Blocker＞
    /// (proven via `has_keyword` above), so the fold lands a `MOD\tBT10-031` record.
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
        let reg = Registry::new(vec![&CARD, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn (controller = p0) — [Opponent's Turn] live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(inst(1, &["BT10-031"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
