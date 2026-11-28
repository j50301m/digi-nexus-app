//! BT22-060 Datamon（ナノモン） — Digimon / Black / Lv.5 / DP 6000 / play 6 / Ultimate / Virus /
//!   [Machine][DM][Ver.5].
//! Digivolve: Black Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[DM] trait: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Until your opponent's turn ends, their ＜De-Digivolve＞ effects
//!     don't affect this Digimon, and it gets +1000 DP for each of its face-down digivolution cards.
//! [Inherited] [End of Opponent's Turn] [Once Per Turn] You may choose 1 of your opponent's Digimon.
//!   Your opponent attacks with the chosen Digimon.
//! [Security] (none)
//! Q&A: Q4911 — the inherited effect is a "may" (you need not choose). Q4912 — a chosen Digimon that
//!   can't attack does not attack. Q4913 — if an attack is already in progress it can't attack (no new
//!   declaration mid-attack). Q4914 — an effect-immune Digimon can still be CHOSEN and (being told to
//!   attack, which affects a player) must attack if able.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_060::FORCE_GATE;
use crate::decision::prompt::catalog::bt22_060::FORCE_PICK;

/// `[On Play]/[When Digivolving]`: De-Digivolve immunity + (+1000 DP per face-down dvc) until opp
/// turn ends.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    let fd = common::facedown_digivolution_count(ctx.game, &me) as i32;
    let mut ops = vec![Op::GrantImmunity {
        targets: vec![me.clone()],
        immunity: Immunity::DeDigivolveByOpponentEffects,
        duration: dur.clone(),
    }];
    if fd > 0 {
        ops.push(Op::ModifyDp {
            iid: me,
            delta: 1000 * fd,
            duration: dur,
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// Inherited `[End of Opponent's Turn][OPT]`: force a chosen opponent Digimon to attack.
fn inherited_force_attack(ctx: &ActivationCtx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&FORCE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(opps, 1, 1, &FORCE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: target,
            end_of_turn: true,
            suspend: true,
            digimon_only: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-060",
    name: "ナノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn] You may choose 1 of your opponent's Digimon. Your opponent attacks with the chosen Digimon.",
                "【相手のターン終了時】[ターンに1回]相手のデジモン1体を選べる。相手は、選んだデジモンをアタックさせる。",
                "【對方回合結束時】［每回合1次］可選擇對方1隻數碼寶貝。對方使用選擇的數碼寶貝進行攻擊。",
                "【对方的回合结束时】[每回合1次]可以选择对方的1只数码宝贝。对方用被选中的数码宝贝进行攻击。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] Until your opponent's turn ends, their ＜De-Digivolve＞ effects don't affect this Digimon, and it gets +1000 DP for each of its face-down digivolution cards.",
                "【登場時】【進化時】相手のターン終了まで、このデジモンは相手の≪退化≫の効果を受けず、このデジモンの裏向きの進化元1枚ごとに、DP+1000。",
                "【登場時】【進化時】在對方回合結束前，此數碼寶貝不受對方《退化》的效果影響、此數碼寶貝每有1張背面朝上的進化元卡，DP值+1000。",
                "【登场时】【进化时】直到对方的回合结束为止，此数码宝贝不受到对方的《退化》效果影响，且此数码宝贝每持有1张正面朝下的进化源，DP+1000。",
            ),
        },
    ],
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
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_force_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "フィルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    fn place_fd(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlaceFacedownAsDigivolution {
                player: 0,
                host: _ctx.game.test_reference(1),
                source: FacedownSource::Trash {
                    order: PlacementOrder::Choose,
                    indices: vec![0, 1],
                },
            },
        ]))
    }
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_fd(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play] (effect index 0): playing Datamon (bare stack — 0 face-down dvc) still grants the
    // De-Digivolve immunity; no DP boost.
    #[test]
    fn on_play_grants_dedigivolve_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-060".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 40)
                .contains(&Modifier::Immune(Immunity::DeDigivolveByOpponentEffects))
        );
    }

    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP_CARD: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // Inherited [End of Opponent's Turn][Once Per Turn] (effect index 2): at the end of the
    // opponent's turn, force one of their Digimon to attack.
    #[test]
    fn inherited_end_of_opponent_turn_forces_attack() {
        let reg = Registry::new(vec![&CARD, &TOP_CARD, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn is ending
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p1's memory headroom
        g.next_iid = 60;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-060", "T-TOP"], false)); // p0's buried Datamon
        g.players[1].battle.push(inst(10, &["T-WF"], false)); // p1's Digimon to force-attack
        g.players[0].security = vec!["T-WF".into()]; // p0 needs security for the forced attack
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the forced attack ran a security check against p0"
        );
    }

    #[test]
    fn structure_blocker_and_effects() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::EndOfOpponentTurn)
        );
    }

    // Place 2 face-down under a source, digivolve into Datamon → +2000 DP and De-Digivolve immunity.
    #[test]
    fn digivolving_grants_immunity_and_dp_per_facedown() {
        let reg = Registry::new(vec![&CARD, &SRC, &FILLER, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].battle.push(inst(5, &["T-PLC"], false));
        g.players[0].hand = vec!["BT22-060".into()];
        g.players[0].trash = vec!["T-FIL".into(), "T-FIL".into()];
        g.players[0].deck = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        // Place 2 face-down dvc under the source.
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 5 }),
            StepResult::Idle
        );
        assert_eq!(common::facedown_digivolution_count(e.committed(), 1), 2);
        // Digivolve the source into Datamon (via the [DM] Lv.4 line, cost 3).
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("DM"))
        );
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(1));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "6000 base + 2000 (2 face-down dvc)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeDigivolveByOpponentEffects)),
            "the opponent-scoped De-Digivolve immunity granted"
        );
    }
    // The immunity is SCOPED: after the real [On Play] grant, your OWN ＜De-Digivolve＞ still
    // strips the protected Datamon; with the buff live, the OPPONENT's is blocked. Revert the
    // grant to unscoped `DeDigivolve` → the own-side half fails; disable the scoped arm in
    // `Sim::immune_to_dedigivolve` → the opponent half fails.
    #[test]
    fn dedigivolve_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: ＜De-Digivolve 1＞ iid 40 (p0's OWN Datamon, played below).
        static OWN_DEDIG: CardDef = CardDef {
            number: "T-ODDG",
            name: "Owndedigmon",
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
                            crate::OpData::DeDigivolve {
                                iid: ctx.game.test_reference(40),
                                max: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 [Main]: ＜De-Digivolve 1＞ iid 1 (p0's protected Datamon).
        static OPP_DEDIG: CardDef = CardDef {
            number: "T-PDDG",
            name: "Oppdedigmon",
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
                            crate::OpData::DeDigivolve {
                                iid: ctx.game.test_reference(1),
                                max: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static UNDER4: CardDef = CardDef {
            number: "T-U4",
            name: "Under4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &UNDER4, &OWN_DEDIG, &OPP_DEDIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-060".into()];
        g.players[0].battle.push(inst(2, &["T-ODDG"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 40)
                .contains(&Modifier::Immune(Immunity::DeDigivolveByOpponentEffects)),
            "precondition: the protection is live"
        );
        // Own-side half needs a STACKED protected Datamon (＜De-Digivolve 1＞ on a bare stack is a
        // vacuous no-op) → drive the REAL [When Digivolving] grant over an under-card.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 4;
        g2.memory = 6;
        g2.next_iid = 50;
        g2.players[0].battle.push(inst(40, &["T-U4"], false));
        g2.players[0].battle.push(inst(2, &["T-ODDG"], false));
        g2.players[0].hand = vec!["BT22-060".into()];
        g2.players[0].deck = vec!["T-U4".into(); 2];
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 40,
        });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::collect_modifiers(e2.committed(), &reg, 40)
                .contains(&Modifier::Immune(Immunity::DeDigivolveByOpponentEffects)),
            "precondition: the protection is live on the stacked Datamon"
        );
        let mut r2 = e2.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        let c2 = e2.committed();
        let me2 = c2.players[0].battle.iter().find(|i| i.iid == 40);
        assert!(
            me2.is_some_and(|i| i.stack() == ["T-U4"]),
            "your OWN ＜De-Digivolve＞ still strips the protected Datamon"
        );
        // Opponent side: fresh board with the scoped buff live; THEIR ＜De-Digivolve＞ no-ops.
        let mut g3 = Game::new();
        g3.turn = 1;
        g3.phase = Phase::Main;
        g3.turn_count = 5;
        g3.memory = -5;
        g3.next_iid = 60;
        let mut me3 = inst(1, &["T-U4", "BT22-060"], false);
        me3.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g3.players[0].battle.push(me3);
        g3.players[1].battle.push(inst(10, &["T-PDDG"], false));
        let mut e3 = Engine::new(g3, &reg);
        let mut r3 = e3.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r3 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r3 = e3.answer_choice(Answer::Bool(true));
        }
        let c3 = e3.committed();
        let me3 = c3.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            me3.is_some_and(|i| i.stack() == ["T-U4", "BT22-060"]),
            "the OPPONENT's ＜De-Digivolve＞ can't strip the protected Datamon"
        );
    }
}
