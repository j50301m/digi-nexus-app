//! EX8-045 Callismon（カリスモン） — Digimon / Green·Purple / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Dark Animal]/[NSo].
//! Digivolve: Green/Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[NSo] trait: Cost 3.
//!   [DNA Digivolve] Green/purple Lv.5 + red/yellow Lv.5: Cost 0.
//! [Effect]
//!   [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, return 1 of their
//!     suspended Tamers to the bottom of the deck.
//!   [Your Turn] For each color in this Digimon's digivolution cards, it gets +1000 DP. While your
//!     opponent has no Digimon with as much or more DP as this Digimon, this Digimon gains ＜Piercing＞
//!     and ＜Security A. +1＞.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! Q&A references: Q3931, Q3932, Q6043, Q3209.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_045::RETURN_TAMER_PICK;
use crate::decision::prompt::catalog::ex8_045::SUSPEND_PICK;

/// The text allows already suspended targets too (§1-3-3).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// The opponent's SUSPENDED battle-area Tamers (the return-to-deck candidates).
fn opponent_suspended_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| i.suspended())
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

/// `[When Digivolving]`: suspend 1 opponent Digimon or Tamer, then return 1 of their suspended Tamers to
/// the bottom of the deck.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let susp_cands = opponent_digimon_or_tamers(ctx);
    let Some(iid) = ctx
        .pick_from_iids_prompt(susp_cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return return_suspended_tamer(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid }],
        |ctx, _applied| return_suspended_tamer(ctx),
    ))
}

/// "Then, return 1 of their suspended Tamers" reads the post-suspend board.
fn return_suspended_tamer(ctx: &Ctx) -> RunResult {
    let tamer_cands = opponent_suspended_tamers(ctx);
    let Some(target) = ctx
        .pick_from_iids_prompt(tamer_cands, 1, 1, &RETURN_TAMER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}
/// persistent[1] `[Your Turn]` keyword grant: while the opponent has no Digimon with as much or MORE DP
/// as this Digimon (Q6043 — met on an empty board), grant ＜Piercing＞ + ＜Security A. +1＞.
/// Both sides compare CURRENT DP (§2-5) at the fold's budget — : the old
/// "printed + own colour bonus" helper was a legacy recursion workaround that missed
/// every OTHER buff on either side; `PersistentCtx::effective_dp` is the sanctioned in-fold read.
fn piercing_seca_while_opp_lower_dp_condition(pctx: &PersistentCtx) -> bool {
    let my_dp = pctx
        .self_iid
        .clone()
        .as_ref()
        .map_or(CardNumber::ABSENT, |iid| pctx.dp(iid));
    let opp = 1 - pctx.controller;
    let opponent_has_ge = pctx.game.battle(opp).any(|inst| {
        let is_dgm =
            top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        is_dgm && pctx.dp(&inst.iid()) >= my_dp
    });
    !opponent_has_ge
}

pub static CARD: CardDef = CardDef {
    number: "EX8-045",
    name: "カリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Green/Purple Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[NSo] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Green/purple Lv.5 + red/yellow Lv.5: Cost 0 → {Green,Purple} × {Red,Yellow} = 4.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            cost: 0,
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::NSO],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, return 1 of their suspended Tamers to the bottom of the deck.",
            "【進化時】相手のデジモン/テイマー1体をレストさせる。その後、レスト状態の相手のテイマー1体をデッキの下に戻す。",
            "【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，將對方1隻休息狀態的馴獸師放回卡組下面。",
            "【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，将对方1张休息状态的驯兽师放回到其卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[
        // persistent[0] [Your Turn] +1000 DP per distinct dv-card colour (feeds the comparison below).
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Counted {
                count: |pctx| {
                    pctx.count_colors(&colors_under(
                        pctx.game,
                        pctx.registry,
                        pctx.self_iid.as_ref()?,
                    ))
                    .nonzero()
                },
                grants: &[CountedModifier::Dp(1000)],
            },
        },
        // persistent[1] [Your Turn] ＜Piercing＞+＜Sec A. +1＞ while opp has no ≥-DP Digimon (Q6043).
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: piercing_seca_while_opp_lower_dp_condition,
                grants: &[
                    Modifier::Keyword(Property::Piercing),
                    Modifier::Keyword(Property::SecurityAttack(1)),
                ],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Lv.5 sources for the DNA lines.
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_DIGIMON: CardDef = CardDef {
        number: "T-OD",
        name: "Oppdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Oppbigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE_UNDER: CardDef = CardDef {
        number: "T-PU",
        name: "Purpleundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 60;
        g
    }

    /// Digivolve Callismon onto the Green Lv.5 (iid 1) — the only qualifying cost line, so no
    /// cost-line `ChooseMode` — and run `script` through the `[When Digivolving]` box.
    fn digivolve_callismon(setup: impl FnOnce(&mut Game), script: &[Answer]) -> Game {
        let reg = Registry::new(vec![
            &CARD,
            &GREEN5,
            &RED5,
            &OPP_DIGIMON,
            &OPP_BIG,
            &OPP_TAMER,
            &PURPLE_UNDER,
        ]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].hand = vec!["EX8-045".into()];
        g.players[0].deck = vec!["T-G5".into(); 3]; // §8-1-3 digivolve draw
        setup(&mut g);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    // effect[0]: suspend 1 opponent Digimon or Tamer, then return 1 of their SUSPENDED Tamers to the
    // deck bottom — the Tamer just suspended by the first half is itself a legal return target.
    #[test]
    fn suspend_then_return_just_suspended_tamer() {
        let c = digivolve_callismon(
            |g| {
                g.players[1].battle.push(inst(10, &["T-OT"], false)); // unsuspended opponent Tamer
            },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![10])],
        );
        assert!(c.players[1].battle.is_empty(), "the Tamer left the field");
        assert_eq!(
            c.players[1].deck,
            vec!["T-OT".to_string()],
            "it went to the BOTTOM of their deck (index 0)"
        );
    }

    // With only a Digimon to suspend there is no suspended Tamer to return, so the second half
    // asks nothing and the Digimon simply stays suspended.
    #[test]
    fn suspend_digimon_no_tamer_to_return() {
        let c = digivolve_callismon(
            |g| {
                g.players[1].battle.push(inst(10, &["T-OD"], false));
            },
            &[Answer::Iids(vec![10])],
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon");
        assert!(foe.suspended);
        assert!(c.players[1].deck.is_empty(), "nothing was returned");
    }

    #[test]
    fn already_suspended_first_target_leaves_the_active_digimon_unchanged() {
        let c = digivolve_callismon(
            |g| {
                g.players[1].battle.push(inst(10, &["T-OD"], false));
                g.players[1].battle.push(inst(11, &["T-OT"], true));
            },
            &[Answer::Iids(vec![11]), Answer::Iids(vec![11])],
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended)
        );
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
        assert_eq!(c.players[1].deck, vec!["T-OT".to_string()]);
    }

    #[test]
    fn failed_suspend_returns_only_the_originally_suspended_tamer() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &OPP_TAMER]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].hand = vec!["EX8-045".into()];
        g.players[0].deck = vec!["T-G5".into(); 3];
        let mut blocked = inst(10, &["T-OT"], false);
        blocked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(blocked);
        g.players[1].battle.push(inst(11, &["T-OT"], true));
        let mut e = Engine::new(g, &reg);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            legal_actions(e.committed(), e.registry())
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("suspend pick").prompt.label.as_ref(),
            Some(SUSPEND_PICK.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().expect("return pick");
        assert_eq!(
            decision.prompt.label.as_ref(),
            Some(RETURN_TAMER_PICK.text())
        );
        let DecisionKind::ChooseDigimon { options, .. } = &decision.kind else {
            panic!("expected return targets");
        };
        assert!(options.contains(&11));
        assert!(!options.contains(&10));
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended)
        );
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended)
        );
        assert!(e.game().players[1].deck.is_empty());
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended)
        );
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
        assert_eq!(c.players[1].deck, vec!["T-OT".to_string()]);
    }

    // persistent[0]: +1000 DP per distinct dv-card colour (green + purple under → +2000).
    #[test]
    fn dp_per_distinct_dv_color() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &PURPLE_UNDER]);
        let mut g = base_game();
        g.turn = 0; // [Your Turn]
        // Callismon over a green + a purple under-card → 2 distinct colours → +2000.
        g.players[0]
            .battle
            .push(inst(1, &["T-G5", "T-PU", "EX8-045"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            14000,
            "12000 + 2000 (green, purple) = 14000"
        );
    }

    // persistent[1]: while the opponent has no ≥-DP Digimon, Callismon gains ＜Piercing＞+＜Sec A.+1＞;
    // an opponent Digimon whose DP reaches Callismon's turns the grant OFF. REVERT-PROOF both ways.
    #[test]
    fn grants_while_opp_lower_dp() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &PURPLE_UNDER, &OPP_DIGIMON, &OPP_BIG]);
        let mut g = base_game();
        g.turn = 0; // [Your Turn]
        // Callismon DP = 12000 + 2000 (green+purple dv) = 14000.
        g.players[0]
            .battle
            .push(inst(1, &["T-G5", "T-PU", "EX8-045"], false));
        // Opponent has only a 4000 DP Digimon (< 14000) → grant ON (Q6043 also covers empty board).
        g.players[1].battle.push(inst(10, &["T-OD"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "grant on: opp DP < mine"
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
        // The opponent plays a 13000 DP Digimon — still < 14000 → grant STAYS on.
        g.players[1].battle.push(inst(11, &["T-OB"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "13000 < 14000 → grant stays on"
        );
        // Now Callismon loses its dv-colour bonus (bury none) → its DP drops to 12000 < 13000 → the
        // opponent's 13000 is now ≥ → grant OFF (revert-proof on the comparison direction).
        g.players[0].battle[0] = inst(1, &["EX8-045"], false); // no under-cards → DP 12000
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "with no dv-colour bonus (DP 12000) the opponent's 13000 is ≥ → grant off"
        );
    }

    // Regression (the opponent side): "a Digimon with as much or more DP" reads the
    // opponent's CURRENT DP (§2-5). A printed-4000 foe under a +10000 buff has 14000 ≥ 12000 NOW ⇒
    // the grant is OFF. (The old printed-plus-own-bonus read saw 4000 and kept it on.)
    #[test]
    fn opponent_buffed_dp_is_compared_live() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGIMON]);
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX8-045"], false)); // 12000, no dv-colour bonus
        let mut foe = inst(10, &["T-OD"], false); // printed 4000
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Dp(10000),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the foe has 4000 + 10000 = 14000 NOW ≥ 12000 ⇒ grant off"
        );
    }

    // Regression (the own side): "as this Digimon" reads Callismon's CURRENT DP. A +2000
    // buff lifts it to 14000, above the opponent's printed 13000 ⇒ the grant is ON. (The old read
    // compared the printed 12000 and turned it off.)
    #[test]
    fn own_buffed_dp_is_compared_live() {
        let reg = Registry::new(vec![&CARD, &OPP_BIG]);
        let mut g = base_game();
        g.turn = 0;
        let mut me = inst(1, &["EX8-045"], false); // printed 12000
        me.buffs_mut().push(Buff::rule(
            BuffKind::Dp(2000),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 13000
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "Callismon has 12000 + 2000 = 14000 NOW > 13000 ⇒ grant on"
        );
    }

    // persistent[1] Q6043: an EMPTY opponent board also satisfies "no Digimon with ≥ DP" → grant ON.
    fn grow_remaining_opponent(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ModifyDp {
                iid: ctx.game.test_reference(11),
                delta: 10000,
                duration: crate::DurationData::ThisTurn,
            },
        ]))
    }

    #[test]
    fn q3931_resolved_piercing_survives_its_grant_but_q3932_recounts_security_attack() {
        static GROW_ON_DELETE: CardDef = CardDef {
            number: "T-GROW-DELETE",
            name: "Grow on deletion",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            level: CardNumber::new(3),
            effects: &[Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| grow_remaining_opponent(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        static GROW_IN_SECURITY: CardDef = CardDef {
            number: "T-GROW-SEC",
            name: "Grow in security",
            card_type: CardType::Option,
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| grow_remaining_opponent(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &OPP_DIGIMON,
            &GROW_ON_DELETE,
            &GROW_IN_SECURITY,
        ]);
        for battle in [true, false] {
            let mut g = base_game();
            g.players[0].battle.push(inst(1, &["EX8-045"], false));
            g.players[1].battle.push(inst(11, &["T-OD"], false));
            g.players[1].security = vec![
                "T-OD".into(),
                if battle {
                    "T-OD".into()
                } else {
                    "T-GROW-SEC".into()
                },
            ];
            if battle {
                g.players[1].battle.push(inst(10, &["T-GROW-DELETE"], true));
            }
            let mut engine = Engine::new(g, &reg);
            let mut result = engine.act(Action::Attack {
                attacker: 1,
                target: if battle {
                    crate::AttackTargetData::Digimon(10)
                } else {
                    crate::AttackTargetData::Player
                },
            });
            for _ in 0..24 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let decision = engine.decision().unwrap();
                let answer = match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    _ => Answer::Bool(true),
                };
                let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(crate::effective_dp(engine.committed(), &reg, 11), 14000);
            assert!(!crate::has_keyword(
                engine.committed(),
                &reg,
                1,
                Property::Piercing
            ));
            assert_eq!(
                engine.committed().players[1].security.len(),
                1,
                "one pending Piercing check remains; a lost Security Attack +1 adds no second check"
            );
        }
    }

    #[test]
    fn losing_piercing_before_activation_does_not_schedule_a_check() {
        static GROW_ON_WIN: CardDef = CardDef {
            number: "T-GROW-WIN",
            name: "Grow on battle win",
            card_type: CardType::Digimon,
            effects: &[Effect::new(
                When::WhenWinningBattle,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| grow_remaining_opponent(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_DIGIMON, &GROW_ON_WIN]);
        let mut game = base_game();
        game.players[0]
            .battle
            .push(inst(1, &["T-GROW-WIN", "EX8-045"], false));
        game.players[1].battle.push(inst(10, &["T-OD"], true));
        game.players[1].battle.push(inst(11, &["T-OD"], false));
        game.players[1].security.push("T-OD".into());
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut ordered = false;
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    let index = options.iter().position(|p| p.keyword.is_none()).unwrap();
                    assert!(
                        options
                            .iter()
                            .any(|p| p.keyword.as_deref() == Some("Piercing"))
                    );
                    ordered = true;
                    Answer::Number(index as i32)
                }
                _ => Answer::Bool(true),
            };
            result = engine.answer_choice(answer);
        }
        assert!(ordered);
        assert_eq!(result, StepResult::Idle);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 11), 14000);
        assert_eq!(engine.committed().players[1].security.len(), 1);
    }

    #[test]
    fn grants_on_empty_opponent_board() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX8-045"], false));
        // p1 has NO Digimon.
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "Q6043: an empty opponent board satisfies the condition"
        );
    }

    // persistent[1] [Your Turn] gate: dormant on the opponent's turn.
    #[test]
    fn no_grant_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(inst(1, &["EX8-045"], false));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Your Turn] persistent is off on the opponent's turn"
        );
    }
}
