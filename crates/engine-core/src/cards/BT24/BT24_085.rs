//! BT24-085 Dan Yuki & Kanan Yuki（結城ダン＆結城カナン） — Tamer / Green·Red / play 4 / [ADAMAS]·[TS].
//! [Effect]
//!   [Start of Your Main Phase] If you have 4 or less memory, gain 1 memory.
//!   [End of Your Turn] By suspending this Tamer, you may use 1 [TS] trait Option card with as
//!     high or lower a use cost as your opponent's memory from your hand without paying the
//!     cost. Then, 1 of your Digimon with the [TS] trait may attack.
//! [Security] Play this card without paying the cost.
//!
//! References: Q1494, Q5671, Q5672, Q5673, Q6713, §15-7, §15-7-5, §16-16, §4-22, §7-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_085::SUSPEND_GATE;

use crate::decision::prompt::catalog::bt24_085::USE_PICK;

use crate::decision::prompt::catalog::bt24_085::ATTACK_PICK;

/// `[Start of Your Main Phase]`: memory ≤ 4 → gain 1 (Q5671).
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// The card's USE cost — the `option_use_cost` derivation: a DUAL card's `use_cost`, else the
/// printed play cost; a `dynamic_digivolve_cost` card computes from the board (in-hand `Iid::MAX` sentinel).
/// `None` = it has NO use cost, which ruling 57 invariant A keeps out of the "use cost ≤ the
/// opponent's memory" comparison entirely rather than entering it at 0.
fn use_cost_of(ctx: &Ctx, def: LiveCard<'_>) -> CardNumber<i32> {
    ctx.option_use_cost(ctx.controller, CardZone::Hand, &def)
}

/// `[End of Your Turn]`: by suspending this Tamer → free [TS] Option use (cost ≤ opp memory),
/// then 1 [TS] Digimon may attack.
/// Hand [TS] Options usable free with a use cost within the opponent's memory (signed from the
/// OPPONENT's view — memory on our side reads negative there, the Q5671 mirror).
fn ts_option_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let p = ctx.controller;
    let budget = ctx.memory_for(1 - p);
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.is_option_card()
                    && crate::card_query::catalog::bt24_085::TRAIT_EXACT_1.matches(&d)
                    && use_cost_of(ctx, d).matches(|c| c <= budget)
            }) && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// Your [TS] Digimon that could take the end-of-turn attack (a pre-filter — the op executor
/// re-validates full legality either way).
fn ts_attack_candidates(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt24_085::TRAIT_EXACT_1),
    )
    .into_iter()
    .filter(|a| {
        ctx.game.instance(a).is_some_and(|inst| {
            // Unsuspended, not summoning-sick (unless ＜Rush＞), no attack/suspend lock.
            !(inst.suspended()
                || (inst.played_this_turn() && !ctx.has_keyword(a, Property::Rush))
                || ctx.restricted(a, Restriction::Attack)
                || ctx.restricted(a, Restriction::Suspend))
        })
    })
    .collect()
}

const END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an unpayable suspend cost is never offered.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: both halves' candidates are read in the continuation, so only the cost's own
        // payability gates the offer.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // "you may use 1 [TS] trait Option card … without paying the cost."
            let opt_cands = ts_option_candidates(ctx);
            let mut use_op: Vec<Op> = Vec::new();
            if !opt_cands.is_empty()
                && let Some((hand_idx, _)) = ctx
                    .pick_from_cards_prompt(
                        opt_cands.iter().map(|(_, c)| c.clone()).collect(),
                        0,
                        1,
                        &USE_PICK,
                    )?
                    .first()
                    .and_then(|&j| opt_cands.get(j).cloned())
            {
                use_op.push(Op::UseOptionFree {
                    player: p,
                    source: OptionUseSource::Hand(hand_idx),
                    payment: Payment::WithoutPaying, // "without paying the cost"
                    used_to_security: false,
                    waive_color: false, // §4-22 colour still binds (or the card's own waiver)
                });
            }
            // "Then, …" — the attacker is chosen on the board the Option left (Q1494).
            if use_op.is_empty() {
                return ts_attack_step(ctx);
            }
            Ok(Outcome::then_sequence(use_op, move |ctx, _applied| {
                ts_attack_step(ctx)
            }))
        }),
    }),
};

/// "Then, 1 of your Digimon with the [TS] trait may attack." (Q5672 inside the paid cost; Q5673
/// declinable.)
fn ts_attack_step(ctx: &Ctx) -> RunResult {
    let attackers = ts_attack_candidates(ctx);
    if attackers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(attackers, 0, 1, &ATTACK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker,
        suspend: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-085",
    name: "結城ダン＆結城カナン",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::ADAMAS, crate::TypeTrait::TS],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have 4 or less memory, gain 1 memory.",
                "【自分のメインフェイズ開始時】メモリーが4以下なら、メモリー+1。",
                "【我方主要階段開始時】若記憶體在4以下，記憶體+1。",
                "【我方的主要阶段开始时】若内存值不多于4，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, you may use 1 [TS] trait Option card with as high or lower a use cost as your opponent's memory from your hand without paying the cost. Then, 1 of your Digimon with the [TS] trait may attack.",
                "【自分のターン終了時】このテイマーをレストさせることで、自分の手札から、使用コストが相手側のメモリー以下の特徴に「TS」を持つオプションカード1枚をコストを支払わずに使用できる。その後、特徴に「TS」を持つ自分のデジモン1体でアタックできる。",
                "【我方回合結束時】使此馴獸師休息，從我方手牌中，1張消耗值少於等於對方的記憶體、擁有「TS」特徵的行動卡不需耗費消耗值即可使用。之後，可以使用我方1隻擁有「TS」特徵的數碼寶貝進行攻擊。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用使用1张费用不高于对方内存值且拥有“TS”特征的选项卡牌。此后，可以用我方1只拥有“TS”特征的数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green [TS] Option (use cost 3) whose [Main] draws 1 — no nested decisions.
    static TSOPT: CardDef = CardDef {
        number: "T-TSO",
        name: "TS Boost",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A green [TS] Option with use cost 9 — over the opponent-memory budget in the tests.
    static TSOPT9: CardDef = CardDef {
        number: "T-TSO9",
        name: "TS Overload",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::TS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static TSDIGI: CardDef = CardDef {
        number: "T-TSD",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Your Turn]: suspend the Tamer, use the cost-3 [TS] Option free (opp memory 3 after
    // Pass), decline the attack (Q5673).
    #[test]
    fn end_of_turn_suspends_and_uses_ts_option_free() {
        let reg = Registry::new(vec![&CARD, &TSOPT, &TSDIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-085"]));
        g.players[0].battle.push(inst(2, &["T-TSD"]));
        g.players[0].hand = vec!["T-TSO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Pass ends the turn: memory moves to 3 on the opponent's side → budget 3 ≥ use cost 3.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = if d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&SUSPEND_GATE)
            {
                e.answer_choice(Answer::Bool(true))
            } else {
                match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { min: 0, .. } => {
                        e.answer_choice(Answer::Iids(vec![]))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                }
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(tamer.suspended, "the Tamer suspended as the cost");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TSO"),
            "the used Option reached the trash (§9-1-5)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the Option's ＜Draw 1＞ resolved"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the drawn card is in hand"
        );
    }

    // Q1494: the attacker is chosen on the board the Option left — an Option that unsuspends a
    // [TS] Digimon makes it an attack candidate.
    #[test]
    fn the_attacker_is_chosen_after_the_option_resolves() {
        // A green [TS] Option (use cost 0) whose [Main] unsuspends iid 2.
        static TSUNSUSP: CardDef = CardDef {
            number: "T-TSU",
            name: "TS Reboot",
            card_type: CardType::Option,
            colors: &[Color::Green],
            play_cost: CardNumber::new(0),
            traits: &[crate::TypeTrait::TS],
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(2),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TSUNSUSP, &TSDIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-085"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-TSD"]).with_suspended(true)); // no attacker before the Option
        g.players[0].hand = vec!["T-TSU".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_attack_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&ATTACK_PICK) {
                saw_attack_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseMode { decline, .. } => {
                    e.answer_choice(Answer::Number(if decline == Some(0) { 1 } else { 0 }))
                } // attack the player
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            saw_attack_gate,
            "the unsuspended [TS] Digimon is an attack candidate"
        );
        assert!(
            e.committed().players[1].security.is_empty(),
            "it really attacked"
        );
    }

    // A [TS] Option whose use cost exceeds the opponent's memory is never offered — the use pick
    // never appears (the attack half still opens the suspend gate).
    #[test]
    fn end_of_turn_over_budget_option_not_offered() {
        let reg = Registry::new(vec![&CARD, &TSOPT9, &TSDIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-085"]));
        g.players[0].battle.push(inst(2, &["T-TSD"]));
        g.players[0].hand = vec!["T-TSO9".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_use = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&USE_PICK)
                || d.prompt.label.as_ref() == Some(&USE_PICK)
            {
                saw_use = true;
            }
            r = if d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&SUSPEND_GATE)
            {
                e.answer_choice(Answer::Bool(true))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(
            !saw_use,
            "a use cost 9 > opp memory 3 Option is never offered"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TSO9"),
            "the over-budget Option stayed in hand"
        );
    }

    // §15-7-4/-5: neither half has a candidate (no hand Option, no [TS] Digimon) → the gate is
    // still offered; answering yes really suspends the Tamer and both halves are skipped.
    #[test]
    fn the_suspend_gate_is_offered_with_neither_half_live() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-085"]));
        g.players[0].battle.push(inst(2, &["T-FILL"])); // not [TS] — no attack candidate
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with neither half live");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — the Tamer suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the non-[TS] Digimon never attacked"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Start of Your Main Phase] memory gate: ≤4 gains 1; >4 is silent (Q5671).
    #[test]
    fn start_of_main_memory_gate() {
        for (start, expect) in [(3, 4), (5, 5)] {
            let reg = Registry::new(vec![&CARD]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding;
            g.turn_count = 3;
            g.memory = start;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["BT24-085"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(false));
            }
            assert_eq!(e.committed().memory, expect, "start {start} → {expect}");
        }
    }

    // [Security]: the revealed Tamer plays to the defender's field for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].security = vec![SecCard::down(("BT24-085".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-085")),
            "the Tamer entered the defender's battle area for free"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "the security card was not trashed"
        );
    }
}
