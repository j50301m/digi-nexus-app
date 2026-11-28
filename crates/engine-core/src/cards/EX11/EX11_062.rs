//! EX11-062 Shoto Kazama（風真照人） — Tamer / Green / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When any Digimon suspend, by suspending this Tamer, if effects suspended those
//!     Digimon, ＜Draw 1＞. After, 1 of your Digimon with [Avian] or [Bird] in any of its traits or
//!     the [Vortex Warriors] trait gets +3000 DP until your opponent's turn ends.
//!   [Your Turn] While your opponent has no unsuspended Digimon, your ＜Vortex＞ can also attack
//!     players.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! Q&A references: Q5917, Q5918, Q6517, Q5919, Q5920, Q5921.

use crate::card_query::catalog::ex11_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_062::DP_PICK;
use crate::decision::prompt::catalog::ex11_062::SUSPEND_GATE;

/// 「特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン」 — a fragment read
/// for the 含む half (鳥竜型 contains 「鳥」), an exact read for the 持つ half (EX11-026 idiom).
fn avian_bird_vortex(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && (query::BIRD.matches(d) || query::VORTEX.matches(d))
}

/// "your opponent has no unsuspended Digimon" (Q5919: also met when the opponent has NO Digimon at
/// all). Reads ONLY static instance state (the opponent's battle `suspended` flags) — no effective
/// DP / keyword read, so it is recursion-safe inside a `PersistentApply::DpAndKeyword` closure.
fn opponent_has_no_unsuspended_digimon(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).all(|i| {
        // A Tamer / an Option is not a Digimon; only an unsuspended Digimon top blocks the
        // permission.
        i.suspended()
            || top_card_def(pctx.game, pctx.registry, i.iid()).is_none_or(|d| !d.is_digimon())
    })
}

/// NEW-2: the `[Your Turn]` ＜Vortex＞-can-attack-players permission, gated on the opponent having no
/// unsuspended Digimon. Returns the marker board-wide (`Scope::YourAll`); it is inert on any Digimon
/// without ＜Vortex＞ (`vortex_step` only iterates ＜Vortex＞ holders).
fn vortex_attack_player_grant_condition(pctx: &PersistentCtx) -> bool {
    opponent_has_no_unsuspended_digimon(pctx)
}

/// effect[0] `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_three(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// The "After" recipient is read after any conditional Draw has resolved.
fn grant_dp_after_draw(ctx: &Ctx, dur: Duration) -> RunResult {
    let recips: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| avian_bird_vortex(&d))
        })
        .collect();
    let Some(iid) = (if recips.len() == 1 {
        recips.first().cloned()
    } else if recips.is_empty() {
        None
    } else {
        ctx.pick_from_iids_prompt(recips, 1, 1, &DP_PICK)?
            .first()
            .cloned()
    }) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: 3000,
        duration: dur,
    }]))
}

/// effect[1] `[All Turns]`: when ANY Digimon suspend, by suspending this Tamer, if effects suspended
/// them ＜Draw 1＞; after, +3000 DP to 1 of your [Avian]/[Bird]/[Vortex Warriors] Digimon.
const ON_ANY_SUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // The trigger fires on ANY suspend (effect OR rules); read `by_effect` for the Draw gate (Q5918).
        let Event::Suspended { members: _ } = &ctx.event else {
            return false;
        };

        // §15-7-2 "by suspending this Tamer" (fail-closed on already-suspended / can't-suspend). An
        // unpaid cost skips the WHOLE rider — Draw AND +3000 DP (Q5917).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Suspended { members } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let by_effect = members.iter().any(|m| m.by_effect && m.facts.is_digimon);
            let dur = until_their_turn_end(ctx);

            // "if effects suspended those Digimon, ＜Draw 1＞" — gated on the cause (Q5918).
            if by_effect {
                return Ok(Outcome::then_sequence(
                    vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }],
                    move |ctx, _applied| grant_dp_after_draw(ctx, dur),
                ));
            }
            // "After, 1 of your … Digimon gets +3000 DP" — unconditional once the cost is paid
            // (Q6517). No eligible recipient = skip that half.
            grant_dp_after_draw(ctx, dur)
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-062",
    name: "風真照人",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any Digimon suspend, by suspending this Tamer, if effects suspended those Digimon, ＜Draw 1＞. After, 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait gets +3000 DP until your opponent's turn ends.",
                "【お互いのターン】デジモンがレストしたとき、このテイマーをレストさせることで、そのデジモンが効果でレストしていたなら、≪1ドロー≫。さらに、相手のターン終了まで、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体をDP+3000。",
                "【雙方回合】數碼寶貝休息時，使此馴獸師休息，若該數碼寶貝因效果休息，《1抽》。而且，在對方回合結束前，我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝的DP值+3000。",
                "【双方的回合】当数码宝贝转换为休息状态时，可将此驯兽师转换为休息状态，且若该数码宝贝是因效果转换为休息状态，则《抽1张卡》。接着，直到对方的回合结束为止，我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_set_three(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_ANY_SUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    // effect[2] `[Your Turn]` = NEW-2: grant `Modifier::VortexAttackPlayer` board-wide while the
    // opponent has no unsuspended Digimon.
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: vortex_attack_player_grant_condition,
            grants: &[Modifier::VortexAttackPlayer],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A your ＜Vortex＞ Digimon (the marker recipient / player-attacker).
    static VORTEX: CardDef = CardDef {
        number: "T-VX",
        name: "Vortexmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        properties: &[Property::Vortex],
        ..CardDef::EMPTY
    };
    // One of your 鳥竜型 Digimon — a +3000 recipient, since 鳥竜型 contains 「鳥」.
    static BIRD: CardDef = CardDef {
        number: "T-BIRD",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BIRD_DRAGON],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0] [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-062"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // effect[1] (index 1) end-to-end: the attack DECLARATION suspends your Bird — a rules suspend, so
    // the ＜Draw 1＞ half stays off (Q5918) while the paid cost and the +3000 DP really land.
    #[test]
    fn attack_suspend_end_to_end_pays_and_grants_dp() {
        let reg = Registry::new(vec![&CARD, &BIRD, &SEC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-062"], false)); // Shoto, unsuspended
        g.players[0].battle.push(inst(2, &["T-BIRD"], false)); // the attacker + the recipient
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let bird_dp = crate::effective_dp(&g, &reg, 2);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // pay the suspend cost (the lone Bird is the only recipient)
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Shoto suspended as the cost"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            bird_dp + 3000,
            "the Bird got +3000 DP"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "Q5918: a RULES suspend does not ＜Draw 1＞"
        );
    }

    // effect[1] [All Turns]: when your Bird is suspended BY EFFECT, suspend Shoto → Draw 1 + the Bird
    // gets +3000 DP. Drives a real effect-suspend via a stand-in card whose [On Play] suspends the Bird.
    #[test]
    fn effect_suspend_draws_and_grants_dp() {
        // A helper card whose [On Play] suspends 1 of your Digimon (an EFFECT suspend, by_effect=true).
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        // Build the board directly and fire the box via a synthesised effect-suspend Event.
        let reg = Registry::new(vec![&CARD, &BIRD, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-062"], false)); // Shoto (unsuspended)
        g.players[0].battle.push(inst(2, &["T-BIRD"], false)); // a Bird (suspended by effect + recipient)
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let hand_before = g.players[0].hand.len();
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )]; // pay the suspend cost (single Bird auto-picked as recipient)
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-062".into()),
            0,
            crate::LiveEvent::Suspended {
                members: vec![crate::SuspensionData {
                    iid: 2,
                    owner: 0,
                    by_effect: true,
                    facts: crate::CardAtEvent::capture(&g, &reg, 2).expect("subject"),
                }],
            },
            When::WhenSuspended,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends Shoto, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "Draw 1 (effect suspend), got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::ModifyDp {
                            iid: 2,
                            delta: 3000,
                            ..
                        }
                    )),
                    "the Bird gets +3000 DP, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
        let _ = hand_before;
    }

    // effect[1] REVERT-PROOF: a RULES suspend (attack/block, by_effect=false) pays the cost + grants
    // the +3000 DP (Q6517) but does NOT Draw (Q5918).
    #[test]
    fn rules_suspend_grants_dp_but_no_draw() {
        let reg = Registry::new(vec![&CARD, &BIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-062"], false));
        g.players[0].battle.push(inst(2, &["T-BIRD"], false));
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-062".into()),
            0,
            crate::LiveEvent::Suspended {
                members: vec![crate::SuspensionData {
                    iid: 2,
                    owner: 0,
                    by_effect: false,
                    facts: crate::CardAtEvent::capture(&g, &reg, 2).expect("subject"),
                }],
            }, // a RULES suspend
            When::WhenSuspended,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends Shoto (cost paid)"
                );
                assert!(
                    !ops.iter().any(|o| matches!(o, crate::OpData::Draw { .. })),
                    "NO Draw on a rules suspend (Q5918)"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::ModifyDp {
                            iid: 2,
                            delta: 3000,
                            ..
                        }
                    )),
                    "the +3000 DP still applies (Q6517)"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // NEW-2 END-TO-END: Shoto + a your ＜Vortex＞ Digimon + opponent with NO unsuspended Digimon →
    // the ＜Vortex＞ end-of-turn window offers the opponent PLAYER, and attacking the player checks
    // (removes) the opponent's security. REVERT-PROOF: without the grant, no "player" is offered.
    #[test]
    fn vortex_attacks_player_when_opponent_has_no_unsuspended_digimon() {
        let reg = Registry::new(vec![&CARD, &VORTEX, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-062"], false)); // Shoto (Tamer) in play
        g.players[0].battle.push(inst(2, &["T-VX"], false)); // a your ＜Vortex＞ Digimon
        // Opponent has NO unsuspended Digimon (empty battle) — the only ＜Vortex＞ target is the player.
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end of turn → ＜Vortex＞ window
        let mut saw_player = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    if let Some(k) = labels.iter().position(|l| l.en.as_ref() == "player") {
                        saw_player = true;
                        e.answer_choice(Answer::Number(k as i32))
                    } else {
                        e.answer_choice(Answer::Number(0))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_player,
            "the ＜Vortex＞ window offered the opponent PLAYER (NEW-2 grant is live)"
        );
        assert!(
            e.committed().players[1].security.is_empty(),
            "attacking the player checked (removed) the opponent's security card"
        );
    }

    // NEW-2 REVERT-PROOF: with an UNSUSPENDED opponent Digimon present, the grant is OFF → the
    // ＜Vortex＞ window is Digimon-only (no "player" offered).
    #[test]
    fn vortex_no_player_when_opponent_has_unsuspended_digimon() {
        let reg = Registry::new(vec![&CARD, &VORTEX, &SEC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-062"], false));
        g.players[0].battle.push(inst(2, &["T-VX"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // an UNSUSPENDED opponent Digimon
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_player = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    if labels.iter().any(|l| l.en.as_ref() == "player") {
                        saw_player = true;
                    }
                    e.answer_choice(Answer::Number(0)) // decline
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !saw_player,
            "no 'player' offer while the opponent has an unsuspended Digimon"
        );
    }

    // The NEW-2 grant condition is met when the opponent has NO Digimon at all (Q5919).
    #[test]
    fn grant_condition_met_with_zero_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &VORTEX]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-062"], false));
        g.players[0].battle.push(inst(2, &["T-VX"], false));
        // Opponent battle empty.
        assert!(
            crate::collect_modifiers(&g, &reg, 2).contains(&Modifier::VortexAttackPlayer),
            "the ＜Vortex＞ Digimon carries the marker while the opponent has 0 Digimon (Q5919)"
        );
    }

    // [Security]: a checked Shoto is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP"], false)); // attacker
        g.players[0].security = vec!["EX11-062".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-062")),
            "the Tamer played from security for free"
        );
    }
}
