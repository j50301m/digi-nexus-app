//! BT18-064 Mercurymon（メルキューレモン） — Digimon / Black / Lv.4 / DP 5000 / play cost 5 / Hybrid / Variable / [Mutant].
//! Digivolve: Black Lv.3: Cost 2. (Also onto a black Tamer, see spirit.)
//! [Effect] [Special Digivolution Condition] [Digivolve] [Sephirothmon]: Cost 0
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, this Digimon can't be returned
//!     to the hand or deck by their effects.
//! [Inherited] [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q2996-2998/Q6637-6639 — digivolving from a Tamer (the colour spirit line) does NOT treat the
//!   Tamer as a Digimon; the bonus draw still happens; can't attack the turn the Tamer was played; a
//!   Tamer under a Digimon is a digivolution card conferring its INHERITED (not security) effects.

use crate::cards::prelude::*;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // No decision pauses — a mandatory self-immunity grant ("can't be returned to hand/deck by
    // THEIR effects" = the opponent-scoped `Immunity::ReturnByOpponentEffects`).
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![me],
        immunity: Immunity::ReturnByOpponentEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-064",
    name: "メルキューレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Sephirothmon]: Cost 0 (Digimon name_exact).
        DigivolveReq {
            cost: 0,
            name_exact: Some("セフィロトモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    attribute: Attribute::Variable,
    // COLOUR spirit: digivolve from hand onto a black Tamer (treated as a Lv.3 black Digimon) for the
    // printed Lv.3 line cost.
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Black),
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Until the end of your opponent's turn, this Digimon can't be returned to the hand or deck by their effects.",
            "【登場時】【進化時】相手のターン終了まで、このデジモンは相手の効果で手札/デッキに戻らない。",
            "【登場時】【進化時】在對方回合結束前，此數碼寶貝不會因對方的效果而放回手牌/卡組。",
            "【登场时】【进化时】直到对方的回合结束为止，此数码宝贝不会因对方的效果而放回到手牌/卡组。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEPHIROTH: CardDef = CardDef {
        number: "T-SEPH",
        name: "セフィロトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLACK_TAMER: CardDef = CardDef {
        number: "T-BTAM",
        name: "Blacktamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: SELF gains the opponent-scoped return immunity until end of opponent's
    // turn.
    #[test]
    fn when_digivolving_grants_return_immunity() {
        let reg = Registry::new(vec![&CARD, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // Lv.3 black source
        g.players[0].hand = vec!["BT18-064".into()];
        g.players[0].deck = vec!["T-B3".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "Mercurymon gained the opponent-scoped return immunity"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_grants_return_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-064".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no decision — a mandatory self-grant");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT18-064"))
            .expect("Mercurymon on the field");
        assert!(
            crate::collect_modifiers(c, &reg, me.iid)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "Mercurymon gained the opponent-scoped return immunity from [On Play]"
        );
    }

    // The immunity is SCOPED to the opponent: after the real [On Play] grant, your OWN effect
    // still returns Mercurymon; with the buff live, the OPPONENT's bounce is blocked. Revert the
    // grant to unscoped `ReturnByEffects` → the own-side half fails; disable the scoped arm in
    // `Sim::immune_to_return` → the opponent half fails.
    #[test]
    fn return_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: return iid 30 (Mercurymon, played below as the first new iid) to hand.
        static OWN_BOUNCER: CardDef = CardDef {
            number: "T-OBNC",
            name: "Ownbouncemon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(30),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 [Main]: return iid 1 (p0's Mercurymon) to hand.
        static OPP_BOUNCER: CardDef = CardDef {
            number: "T-PBNC",
            name: "Oppbouncemon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN_BOUNCER, &OPP_BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-064".into()];
        g.players[0].battle.push(inst(2, &["T-OBNC"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 30)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "precondition: the protection is live"
        );
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT18-064".to_string()),
            "your OWN effect still returns Mercurymon to hand"
        );
        // Opponent side: a fresh board with the scoped buff live; THEIR bounce is blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 7;
        g2.memory = -5;
        g2.next_iid = 40;
        let mut me2 = inst(1, &["BT18-064"]);
        me2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(me2);
        g2.players[1].battle.push(inst(10, &["T-PBNC"]));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert!(
            e2.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's effect can't return Mercurymon"
        );
    }

    // Special digivolve line: [Sephirothmon]: Cost 0.
    #[test]
    fn sephirothmon_line_cost_0() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("セフィロトモン") && r.cost == 0),
            "the [Sephirothmon] special digivolve line (cost 0) is present"
        );
    }

    // Colour spirit: digivolve from hand onto a black Tamer (printed Lv.3 cost 2).
    #[test]
    fn spirit_onto_black_tamer() {
        let reg = Registry::new(vec![&CARD, &BLACK_TAMER, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-064".into()];
        g.players[0].battle.push(inst(1, &["T-BTAM"])); // a black Tamer
        g.players[0].deck = vec!["T-B3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-064"),
            "Mercurymon spirit-evolved onto the black Tamer"
        );
        assert_eq!(c.memory, 8, "printed Lv.3 line cost 2 (10 → 8)");
    }

    // Inherited [Opponent's Turn] +2000 DP (only on the opponent's turn).
    #[test]
    fn inherited_plus_2000_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &SEPHIROTH]);
        // On the opponent's turn → +2000.
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) turn; Mercurymon belongs to p0
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-064", "T-SEPH"])); // Sephirothmon(12000) carrier
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 14000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            14000,
            "inherited +2000 on the opponent's turn"
        );
        // On the controller's own turn → no bonus.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.next_iid = 30;
        g2.players[0].battle.push(inst(1, &["BT18-064", "T-SEPH"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            12000,
            "no bonus on the controller's own turn"
        );
    }
}
