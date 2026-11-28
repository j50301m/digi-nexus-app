//! BT9-059 Tapirmon（バクモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Holy Beast], Vaccine.
//! Digivolve: Black/Red Lv.2: Cost 0 (an OR — a Black OR a Red Lv.2 source).
//! Effect: (none)
//! Inherited: [All Turns] While this Digimon has 2 or more colors, it gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q1853.

use crate::cards::prelude::*;

/// The carrier's effective colour count — the budgeted in-fold read (see the file header).
fn carrier_color_count(pctx: &PersistentCtx) -> usize {
    pctx.self_iid
        .clone()
        .as_ref()
        .map_or_else(Vec::new, |iid| pctx.effective_colors(iid))
        .len()
}

fn inherited_two_color_dp_condition(pctx: &PersistentCtx) -> bool {
    carrier_color_count(pctx) >= 2
}

pub static CARD: CardDef = CardDef {
    number: "BT9-059",
    name: "バクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    // "BlackRed 0 from Lv.2" — a Lv.2 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_two_color_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A mono-black carrier (Tapirmon rides under it). With only 1 colour, no bonus.
    static MONO: CardDef = CardDef {
        number: "T-MONO",
        name: "Monomon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 2-colour carrier (black+red). +1000 DP from the inherited box.
    static DUAL: CardDef = CardDef {
        number: "T-DUAL",
        name: "Dualmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn game_with_carrier(top: &str, buff_color: Option<Color>) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &MONO, &DUAL]);
        let mut g = Game::new();
        g.next_iid = 10;
        let mut buffs = Vec::new();
        if let Some(c) = buff_color {
            buffs.push(Buff::rule(
                BuffKind::AddColor(c),
                crate::DurationData::ThisTurn,
            ));
        }
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT9-059".into(), top.into()]).with_buffs(buffs));
        (g, reg)
    }

    // A mono-colour carrier (1 colour) → no bonus; the carrier's DP is its printed 5000.
    #[test]
    fn mono_color_carrier_no_bonus() {
        let (g, reg) = game_with_carrier("T-MONO", None);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "1 colour → no +1000"
        );
    }

    // A printed 2-colour carrier → +1000 DP.
    #[test]
    fn two_color_carrier_plus_1000() {
        let (g, reg) = game_with_carrier("T-DUAL", None);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "2 printed colours → +1000"
        );
    }

    // A mono-colour carrier with a buff-form "also treated as red" → reaches 2 colours → +1000
    // (Q1853: treated-as colours count).
    #[test]
    fn buff_added_color_reaches_two_q1853() {
        let (g, reg) = game_with_carrier("T-MONO", Some(Color::Red));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "mono + buff AddColor(red) = 2 colours → +1000 (Q1853)"
        );
    }

    // A buff that adds a colour the carrier already has does NOT reach 2 (dedup).
    #[test]
    fn buff_duplicate_color_stays_one() {
        let (g, reg) = game_with_carrier("T-MONO", Some(Color::Black));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "duplicate colour → still 1 → no bonus"
        );
    }

    // The colour count is `pctx.effective_colors` — a colour granted by ANOTHER card's
    // PERSISTENT counts too. No shipped card grants `AddColor` beyond `Scope::This`, so the
    // granter is synthetic: a friendly top whose `Scope::YourAll` persistent treats every friendly
    // Digimon as Red. Under the legacy hand walk (printed ∪ own `AddColor` buffs)
    // this stayed at 1 colour.
    static GRANTER: CardDef = CardDef {
        number: "T-GRANT",
        name: "Grantmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Red)]),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn persistent_granted_color_from_another_card_reaches_two() {
        let (mut g, _) = game_with_carrier("T-MONO", None);
        let reg = Registry::new(vec![&CARD, &MONO, &DUAL, &GRANTER]);
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["T-GRANT".into()]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "mono + a colour granted by ANOTHER card's persistent = 2 colours → +1000"
        );
    }

    // §15-15-5: the read goes through the dormancy gate. A carrier unaffected by the
    // opponent's effects does NOT count an `AddColor` the opponent's Digimon effect landed on it
    // (the legacy hand walk over `Instance::buffs` counted it regardless) — and counts it
    // the moment the immunity lapses (Q6276), because the read is live, not frozen at apply time.
    #[test]
    fn dormant_buff_color_under_immunity_does_not_count() {
        let (mut g, reg) = game_with_carrier("T-MONO", None);
        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentAllEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle[0].buffs_mut().push(Buff::from_effect(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::ThisTurn,
            Some(EffectProvenance {
                source_iid: None,
                granter: 1,
                source_types: EffectTypeSet::of(EffectType::Digimon),
            }),
        ));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "an AddColor it is unaffected by is not one of its colours → still 1 → no +1000"
        );
        g.players[0].battle[0]
            .buffs_mut()
            .retain(|b| !matches!(b.kind, BuffKind::Immune(_)));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "Q6276: the same landed buff counts the moment the immunity is gone"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT9-059` record.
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
        let reg = Registry::new(vec![&CARD, &DUAL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT9-059".into(), "T-DUAL".into()]));
        g.players[0]
            .battle
            .push(Instance::new(99, vec!["T-DEL".into()]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
