//! BT17-092 Menoa Bellucci（メノア・ベルッチ） — Tamer / White / play 3.
//! [Effect] [On Play] By trashing 1 [Morphomon] or [Eosmon] in your hand, ＜Draw 2＞.
//!   [All Turns] While you have [Eosmon], none of your opponent's Tamers' [On Play] effects activate.
//!   [Opponent's Turn] [Once Per Turn] When one of your [Eosmon] would leave the battle area by an
//!     opponent's effect, by deleting 1 of your other [Eosmon], prevent it from leaving.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q2875 — the `[All Turns]` suppression only blocks effects at the `[On Play]` timing; an effect
//!     with multiple timings (e.g. `[On Play][Main]`) can still activate at the `[Main]` timing.
//!   Q2876 — "would leave the battle area" = trashed / returned to hand or deck / placed in security
//!     / moved to breeding / placed under another card.
//!
//! - effect[0] `[On Play]`: §15-7 cost = trash 1 [Morphomon]/[Eosmon] hand card → labeled yes/no
//!   gate, then a labeled trash-card pick; can't pay (no candidate) ⇒ skip. After paying: ＜Draw 2＞.
//!
//! - `[Security]`: play this Tamer for free.

use crate::card_query::catalog::bt17_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_092::LEAVE_GATE;
use crate::decision::prompt::catalog::bt17_092::LEAVE_PICK;
use crate::decision::prompt::catalog::bt17_092::ONPLAY_GATE;
use crate::decision::prompt::catalog::bt17_092::ONPLAY_PICK;

/// "[Morphomon] or [Eosmon]" — a card whose exact name (§2-3-1-2) "Morphomon" or "Eosmon" (alias-aware §A7).
fn morphomon_or_eosmon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_MORPHOMON.matches(&d) || query::PRINTED_1.matches(&d)
}

/// Whether the controller has an [Eosmon] Digimon on the field (the lock condition).
fn controls_eosmon(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1))
    })
}

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ONPLAY_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| morphomon_or_eosmon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &ONPLAY_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

/// `[Opponent's Turn][OPT]` board PREVENT (`When::WouldLeaveBoard`): when one of YOUR [Eosmon] would
/// leave by an OPPONENT's effect, by deleting 1 of your OTHER [Eosmon], prevent it. A separate board
/// card preventing ANOTHER card's leave must use `WouldLeaveBoard` — a `When::WouldLeave` board
/// observer's `Outcome::Prevent` is IGNORED by the engine (BT15-072 idiom).
fn prevented_targets(ctx: &Ctx) -> Vec<Iid> {
    if ctx.game.turn() == ctx.controller {
        return vec![];
    }
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return vec![];
    };
    let targets: Vec<Iid> = members
        .iter()
        .filter(|m| {
            m.by_player == Some(1 - ctx.controller)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller && d.is_digimon && d.matches_name(&query::PRINTED_1)
                })
        })
        .map(|m| m.iid.clone())
        .collect();
    targets
}
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let targets = prevented_targets(ctx);
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            candidates: |ctx| {
                let targets = prevented_targets(ctx);
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_1))
                    .into_iter()
                    .filter(|candidate| targets.iter().any(|target| target != candidate))
                    .collect()
            },
            may_decline: false,
            read: None,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT17-092",
    name: "メノア・ベルッチ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 [Morphomon] or [Eosmon] in your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、「モルフォモン」/「エオスモン」1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張「閃蝶獸」/「厄俄斯獸」，並《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张“闪蝶兽”/“厄俄斯兽”，并《抽2张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your [Eosmon] would leave the battle area by an opponent's effect, by deleting 1 of your other [Eosmon], prevent it from leaving.",
                "【相手のターン】[ターンに1回]自分の「エオスモン」が相手の効果でバトルエリアを離れるとき、他の自分の「エオスモン」1体を消滅させることで、離れない。",
                "【對方回合】［每回合1次］我方的「厄俄斯獸」因對方的效果即將離開戰鬥區時，消滅我方1隻其他的「厄俄斯獸」，即不會離開。",
                "【对方的回合】[每回合1次]当我方的“厄俄斯兽”因对方效果将要离开战斗区时，可消灭我方的另1只“厄俄斯兽”，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &PREVENT_STAGES,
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
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always, // [All Turns]
        lock: RuleLock::OpponentTamerOnPlay,
        condition: Some(controls_eosmon), // "While you have [Eosmon]"
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EOSMON: CardDef = CardDef {
        number: "T-EOS",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MORPHOMON: CardDef = CardDef {
        number: "T-MORPH",
        name: "モルフォモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Tamer whose `[On Play]` gains its controller 5 memory — detects suppression.
    // Play cost 0 so the memory delta isolates the [On Play] gain (no cost to subtract).
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 5,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [On Play]: trash a [Morphomon] hand card → ＜Draw 2＞.
    #[test]
    fn on_play_trash_draws_two() {
        let reg = Registry::new(vec![&CARD, &MORPHOMON]);
        let mut g = game();
        g.players[0].hand = vec!["BT17-092".into(), "T-MORPH".into()];
        g.players[0].deck = vec!["T-MORPH".into(), "T-MORPH".into(), "T-MORPH".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Played Menoa (−1 hand) − trashed Morphomon (−1) + Draw 2 (+2) = hand_before.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "drew 2 after the trash cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MORPH"),
            "the cost card was trashed"
        );
    }

    // [All Turns]: while the controller has an [Eosmon], the OPPONENT's Tamer [On Play] is suppressed.
    #[test]
    fn opponent_tamer_on_play_suppressed_while_eosmon_present() {
        let reg = Registry::new(vec![&CARD, &EOSMON, &OPP_TAMER]);
        let mut g = game();
        g.turn = 1; // player 1 is the turn player (playing the opponent Tamer)
        g.memory = -5;
        // Player 0 (Menoa's controller) holds Menoa + an [Eosmon] → p1's Tamer [On Play] is off.
        g.players[0].battle.push(inst(1, &["BT17-092"]));
        g.players[0].battle.push(inst(2, &["T-EOS"]));
        g.players[1].hand = vec!["T-OTAM".into()];
        let before_p1 = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let after_p1 = crate::memory_from(e.committed(), 1);
        assert_ne!(
            after_p1 - before_p1,
            5,
            "the opponent Tamer's [On Play] was suppressed"
        );
    }

    // REVERT-PROOF: remove the [Eosmon] → the lock condition is false → the [On Play] fires (+5).
    #[test]
    fn without_eosmon_opponent_tamer_on_play_fires() {
        let reg = Registry::new(vec![&CARD, &EOSMON, &OPP_TAMER]);
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        g.players[0].battle.push(inst(1, &["BT17-092"])); // Menoa but NO [Eosmon]
        g.players[1].hand = vec!["T-OTAM".into()];
        let before_p1 = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let after_p1 = crate::memory_from(e.committed(), 1);
        assert_eq!(
            after_p1 - before_p1,
            5,
            "with no [Eosmon] the opponent Tamer's [On Play] fires"
        );
    }

    // [Opponent's Turn][OPT]: an opponent effect would delete one of your [Eosmon] → delete another
    // [Eosmon] to prevent the leave.
    #[test]
    fn prevents_eosmon_leave_by_deleting_another() {
        // An opponent Option that deletes 1 of the controller's Digimon (an effect-driven leave).
        static OPP_KILL: CardDef = CardDef {
            number: "T-KILL",
            name: "Killoption",
            card_type: CardType::Option,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    static P: PromptRef = PromptRef::new("delete", "", "", "");
                    let opp =
                        ctx.pick_digimon_prompt(crate::FilterData::opponent_digimon(), false, &P)?;
                    Ok(match opp {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            })],
            ..CardDef::EMPTY
        };
        // A Black Digimon p1 controls so the Black Option meets its §4-22 colour requirement.
        static BLACKMON: CardDef = CardDef {
            number: "T-BLK",
            name: "Blackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EOSMON, &OPP_KILL, &BLACKMON]);
        let mut g = game();
        g.turn = 1; // opponent's turn
        g.memory = -5;
        g.players[0].battle.push(inst(1, &["BT17-092"])); // Menoa (the observer)
        g.players[0].battle.push(inst(2, &["T-EOS"])); // the targeted [Eosmon]
        g.players[0].battle.push(inst(3, &["T-EOS"])); // the OTHER [Eosmon] (the cost)
        g.players[1].battle.push(inst(9, &["T-BLK"])); // p1's Black Digimon (Option colour requirement)
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // opponent targets the [Eosmon] iid 2
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the prevent cost
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])), // delete the other
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the targeted [Eosmon] was prevented from leaving"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the OTHER [Eosmon] was deleted as the cost"
        );
    }

    // box2 [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT17-092".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-092")),
            "Menoa was played from security for free"
        );
    }

    // §15-7-2 (Q5599): the OTHER [Eosmon] — the cost — can't be deleted by effects, so the
    // cost goes unpaid and the targeted [Eosmon] leaves after all.
    #[test]
    fn an_undeletable_other_eosmon_lets_the_leave_through() {
        static OPP_KILL2: CardDef = CardDef {
            number: "T-KILL",
            name: "Killoption",
            card_type: CardType::Option,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    static P: PromptRef = PromptRef::new("delete", "", "", "");
                    let opp =
                        ctx.pick_digimon_prompt(crate::FilterData::opponent_digimon(), false, &P)?;
                    Ok(match opp {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            })],
            ..CardDef::EMPTY
        };
        static BLACKMON2: CardDef = CardDef {
            number: "T-BLK",
            name: "Blackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EOSMON, &OPP_KILL2, &BLACKMON2]);
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        g.players[0].battle.push(inst(1, &["BT17-092"]));
        g.players[0].battle.push(inst(2, &["T-EOS"]));
        let mut sac = inst(3, &["T-EOS"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].battle.push(inst(9, &["T-BLK"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 30, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 3),
            "the immune [Eosmon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "§15-7-2: an unpaid cost buys no prevention — the targeted [Eosmon] left"
        );
    }
}
