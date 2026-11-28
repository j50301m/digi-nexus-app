//! BT16-003 Upamon（ウパモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Amphibian].
//! Effect: (none)
//! Inherited: [Opponent's Turn] While this Digimon has 2 or more colors, it gains ＜Blocker＞.
//! Security: (none)

use crate::cards::prelude::*;

/// The carrier's effective colour count — the budgeted in-fold read (see the file header).
fn carrier_color_count(pctx: &PersistentCtx) -> usize {
    pctx.self_iid
        .clone()
        .as_ref()
        .map_or_else(Vec::new, |iid| pctx.effective_colors(iid))
        .len()
}

fn inherited_two_color_blocker_condition(pctx: &PersistentCtx) -> bool {
    carrier_color_count(pctx) >= 2
}

pub static CARD: CardDef = CardDef {
    number: "BT16-003",
    name: "ウパモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::AMPHIBIAN],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_two_color_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A mono-yellow carrier — <2 colours → no ＜Blocker＞.
    static MONO: CardDef = CardDef {
        number: "T-MONO",
        name: "Monomon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 2-colour carrier (yellow+black) → gains ＜Blocker＞ on the opponent's turn.
    static DUAL: CardDef = CardDef {
        number: "T-DUAL",
        name: "Dualmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn game_with_carrier(top: &str, opp_turn: bool) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &MONO, &DUAL]);
        let mut g = Game::new();
        g.next_iid = 10;
        // The carrier belongs to p0; on p1's turn (opp_turn) the `[Opponent's Turn]` grant is live.
        g.turn = if opp_turn { 1 } else { 0 };
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT16-003".into(), top.into()]));
        (g, reg)
    }

    // [Opponent's Turn]: a 2-colour carrier gains ＜Blocker＞.
    #[test]
    fn two_color_carrier_gains_blocker_on_opp_turn() {
        let (g, reg) = game_with_carrier("T-DUAL", true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "2 colours, opp turn → ＜Blocker＞"
        );
    }

    // On YOUR turn the `[Opponent's Turn]` grant is inactive even at 2 colours.
    #[test]
    fn no_blocker_on_your_turn() {
        let (g, reg) = game_with_carrier("T-DUAL", false);
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "your turn → no grant"
        );
    }

    // A mono-colour carrier never gains ＜Blocker＞, even on the opponent's turn.
    #[test]
    fn mono_color_carrier_no_blocker() {
        let (g, reg) = game_with_carrier("T-MONO", true);
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "1 colour → no ＜Blocker＞"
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
        colors: &[Color::Yellow],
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
        let (mut g, _) = game_with_carrier("T-MONO", true);
        let reg = Registry::new(vec![&CARD, &MONO, &DUAL, &GRANTER]);
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["T-GRANT".into()]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "mono + a colour granted by ANOTHER card's persistent = 2 colours, opp turn → ＜Blocker＞"
        );
    }

    // §15-15-5: the read goes through the dormancy gate. A carrier unaffected by the
    // opponent's effects does NOT count an `AddColor` the opponent's Digimon effect landed on it
    // (the legacy hand walk over `Instance::buffs` counted it regardless) — and counts it
    // the moment the immunity lapses (Q6276), because the read is live, not frozen at apply time.
    #[test]
    fn dormant_buff_color_under_immunity_does_not_count() {
        let (mut g, reg) = game_with_carrier("T-MONO", true);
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
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "an AddColor it is unaffected by is not one of its colours → still 1 → no ＜Blocker＞"
        );
        g.players[0].battle[0]
            .buffs_mut()
            .retain(|b| !matches!(b.kind, BuffKind::Immune(_)));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "Q6276: the same landed buff counts the moment the immunity is gone"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// ＜Blocker＞ (proven above), so the fold lands a `MOD\tBT16-003` record.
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
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT16-003".into(), "T-DUAL".into()]));
        g.players[1]
            .battle
            .push(Instance::new(99, vec!["T-DEL".into()]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
