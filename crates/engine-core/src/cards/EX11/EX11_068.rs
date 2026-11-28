//! EX11-068 Violet Inboots（ヴァイオレット・インブーツ） — Tamer / Purple / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When one of your [Ghost] trait Digimon attacks, by suspending this Tamer, ＜Draw 1＞
//!     and trash 1 card in your hand. If attacking by ＜Execute＞, it may digivolve into a [Ghost] trait
//!     Digimon card in the hand with the digivolution cost reduced by 2.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5938 — the "if attacking by ＜Execute＞" condition is met when THIS effect is activated after being
//!     triggered by an attack made using ＜Execute＞.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_068::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex11_068::TRASH_PICK;

use crate::decision::prompt::catalog::ex11_068::EXECUTE_DIGIVOLVE_PICK;

/// The [Ghost] trait.
fn ghost(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_068::TRAIT_EXACT_1.matches(&d)
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Turn]
    }
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn execute_after_trash(ctx: &Ctx, attacker: Iid, p: Pid, by_execute: bool) -> RunResult {
    if !by_execute {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &attacker,
            CardZone::Hand,
            &crate::effect_evolution::catalog::ex11_068::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| d.printed_card_type() == CardType::Digimon && ghost(&d),
        )
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pick) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &EXECUTE_DIGIVOLVE_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((hand_index, _)) = cands.get(pick).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: p,
        target: attacker,
        hand_index,
        payment: Payment::PrintedCost { discount: 2 },
        requirements: crate::effect_evolution::catalog::ex11_068::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn trash_after_draw(ctx: &Ctx, attacker: Iid, p: Pid, by_execute: bool) -> RunResult {
    let opts: Vec<CardId> = ctx.game.own_hand().to_vec();
    let Some(&idx) = ctx.pick_from_cards_prompt(opts, 1, 1, &TRASH_PICK)?.first() else {
        return execute_after_trash(ctx, attacker, p, by_execute);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: vec![idx],
        }],
        move |ctx, _| execute_after_trash(ctx, attacker, p, by_execute),
    ))
}

/// `[Your Turn]` `When::WhenYouAttack`: when a friendly [Ghost] Digimon attacks, by suspending this
/// Tamer, ＜Draw 1＞ and trash 1 hand card.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    let attacker = attacker.clone();
    find_instance(ctx.game, &attacker).is_some_and(|(p, _)| p == ctx.controller)
        && top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| ghost(&d))
}

#[derive(Clone)]
struct AttackFacts {
    attacker: Iid,
    by_execute: bool,
}
static ON_GHOST_ATTACKS_CAPTURE: Capture<(), AttackFacts> = Capture::new(
    |ctx, _| {
        let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
            return Ok(None);
        };
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        // §15-7 "by suspending this Tamer" (fail-closed).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return Ok(None);
        }
        let by_execute = ctx
            .game
            .current_attack()
            .as_ref()
            .map(|a| a.by_execute)
            .unwrap_or(false);

        Ok(Some(AttackFacts {
            attacker,
            by_execute,
        }))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            let AttackFacts {
                attacker,
                by_execute,
            } = input.captured().clone();
            let p = ctx.controller;

            Ok(Outcome::then_sequence(
                vec![Op::Draw { player: p, n: 1 }],
                move |ctx, _| trash_after_draw(ctx, attacker, p, by_execute),
            ))
        }),
    }),
);

pub static CARD: CardDef = CardDef {
    number: "EX11-068",
    name: "ヴァイオレット・インブーツ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your [Ghost] trait Digimon attacks, by suspending this Tamer, ＜Draw 1＞ and trash 1 card in your hand. If attacking by ＜Execute＞, it may digivolve into a [Ghost] trait Digimon card in the hand with the digivolution cost reduced by 2.",
                "【自分のターン】特徴に「ゴースト型」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、≪1ドロー≫し、自分の手札1枚を破棄する。≪エグゼキュート≫でアタックしていたなら、そのデジモンを手札の特徴に「ゴースト型」を持つデジモンカードに支払う進化コスト-2で進化できる。",
                "【我方回合】我方擁有「幽靈型」特徵的數碼寶貝攻擊時，使此馴獸師休息，《1抽》、廢除我方手牌1張。若因《執行》進行攻擊，該數碼寶貝可以耗費進化消耗值-2進化成手牌中擁有「幽靈型」特徵的數碼寶貝卡。",
                "【我方的回合】当我方拥有“幽灵型”特征的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并《抽1张卡》，且丢弃我方的1张手牌。若是通过《处决》效果进行攻击，则可以将该数码宝贝以需支付的进化费用-2进化成手牌中拥有“幽灵型”特征的数码宝贝卡牌。",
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
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_GHOST_ATTACKS_CAPTURE.stage(),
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

    // A [Ghost] Digimon that can attack.
    static GHOST: CardDef = CardDef {
        number: "T-GHOST",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GHOST],
        properties: &[Property::Execute],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: memory ≤ 2 sets it to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-068"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Your Turn]: a [Ghost] Digimon attacks → suspend Violet → ＜Draw 1＞ + trash 1 hand card.
    #[test]
    fn ghost_attack_suspends_draws_and_trashes() {
        let reg = Registry::new(vec![&CARD, &GHOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-068"], false)); // Violet (unsuspended)
        g.players[0].battle.push(inst(2, &["T-GHOST"], false)); // a [Ghost] attacker (unsuspended)
        g.players[0].hand = vec!["T-PLAIN".into()]; // the mandatory trash target
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let hand_before = 1usize;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Violet suspended as the cost"
        );
        // Drew 1 (deck -1) and trashed 1 hand card → trash grew.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "a hand card was trashed"
        );
        let _ = hand_before;
    }

    // A higher [Ghost] Digimon the attacker can digivolve into (over T-GHOST, a Lv.4 Purple).
    static WOULD_PAYMENT_GATE: PromptRef = PromptRef::new(
        "Would digivolve payment observer",
        "進化コスト確認",
        "進化費用確認",
        "进化费用确认",
    );

    // A real Would window observer: it has no reduction of its own, so the final price proves
    // Violet's typed PrintedCost(-2) remains the only cost modification.
    static WOULD_PAYMENT_WATCHER: CardDef = CardDef {
        number: "T-WATCH",
        name: "Would payment watcher",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let _ = ctx.pick_yesno_prompt(&WOULD_PAYMENT_GATE)?;
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // The cost is intentionally impossible: the suspended Tamer cannot pay a second Suspend.
    // The normal digivolve control below proves a failed Would cost neither grants nor leaks -1.
    static FAILED_WOULD_PAYMENT: CardDef = CardDef {
        number: "T-FAILED-WOULD",
        name: "Failed would payment",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: ctx
                            .self_iid
                            .clone()
                            .map(|iid| vec![crate::OpData::Suspend { iid }])
                            .unwrap_or_default(),
                        replace: crate::ReplaceData::ReduceDigivolveCost(1),
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static GHOST_HIGH: CardDef = CardDef {
        number: "T-GHOSTH",
        name: "GhostLord",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::GHOST],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-PLAIN"], false));
        g.players[0].security = vec![SecCard::down("EX11-068".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-068")),
            "Violet Inboots entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Your Turn] ＜Execute＞ rider (Q5938): when `current_attack.by_execute` is true, after the
    // Draw+trash the attacker may digivolve into a [Ghost] hand card at -2 cost.
    #[test]
    fn execute_attack_offers_discounted_ghost_digivolve() {
        let reg = Registry::new(vec![&CARD, &GHOST, &GHOST_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-068"], false)); // Violet (unsuspended)
        g.players[0].battle.push(inst(2, &["T-GHOST"], false)); // the [Ghost] attacker
        g.players[0].hand = vec!["T-GHOSTH".into()]; // a [Ghost] hand card whose line accepts iid 2
        g.players[0].deck = vec!["T-GHOST".into(); 3];
        // Mark the in-flight attack as an ＜Execute＞ attack.
        g.current_attack = Some(
            crate::AttackState::declared(1, 2, crate::AttackTargetData::Player)
                .with_by_execute(true),
        );
        // answers: yes to suspend gate, trash the (empty-of-target) hand — but hand has the digivolve
        // card; the trash pick would take it, so give the trash a separate card. Re-seed the hand with
        // a filler + the [Ghost] card, trash the filler (index 0), then yes+pick the [Ghost] digivolve.
        g.players[0].hand = vec!["T-GHOST".into(), "T-GHOSTH".into()];
        // suspend yes / trash index 0 (the filler) / execute-digivolve yes / pick the [Ghost] card.
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-068".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 2,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenYouAttack,
            None,
            None,
            None,
            &answers,
            0,
        );
        match execute_after_trash(&ctx, ctx.game.test_reference(2), 0, true).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        target: expected_instance_0,
                        payment: Payment::PrintedCost { discount: 2 },
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                "the ＜Execute＞ rider uses its own typed -2 normal payment, got {ops:?}"
            ),
            other => panic!("expected typed digivolve op, got {other:?}"),
        }
    }

    // The complete Engine path keeps the rider behind Draw → trash: the Would pause is reached
    // only after the new card is in hand and the selected old card is in trash, then pays 4 - 2.
    #[test]
    fn execute_draw_trash_reaches_scoped_printed_cost_payment() {
        let reg = Registry::new(vec![
            &CARD,
            &GHOST,
            &GHOST_HIGH,
            &PLAIN,
            &WOULD_PAYMENT_WATCHER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-068"], false));
        g.players[0].battle.push(inst(2, &["T-GHOST"], false));
        g.players[0].battle.push(inst(3, &["T-WATCH"], false));
        g.players[0].hand = vec!["T-PLAIN".into(), "T-GHOSTH".into()];
        g.players[0].deck = vec!["T-PLAIN".into()];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        g.players[1].deck = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_draw_then_trash = false;
        let mut saw_payment = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&WOULD_PAYMENT_GATE))
            {
                assert!(saw_draw_then_trash);
                assert!(e.game().players[0].trash.iter().any(|c| c == "T-PLAIN"));
                assert!(e.game().players[0].hand.iter().any(|c| c == "T-PLAIN"));
                assert!(e.game().current_attack().is_some_and(|a| a.by_execute));
                saw_payment = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    let player = labels
                        .iter()
                        .position(|label| label.en == "player")
                        .expect("＜Execute＞ must offer the player target");
                    e.answer_choice(Answer::Number(player as i32))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE) =>
                {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseCards { options, .. }
                    if d.prompt.label.as_ref() == Some(&TRASH_PICK) =>
                {
                    assert!(options.iter().any(|c| c == "T-PLAIN"));
                    assert!(options.iter().any(|c| c == "T-GHOSTH"));
                    assert_eq!(
                        options.len(),
                        3,
                        "Draw completed before the mandatory trash"
                    );
                    saw_draw_then_trash = true;
                    let old = options
                        .iter()
                        .position(|c| c == "T-PLAIN")
                        .expect("old hand card");
                    e.answer_choice(Answer::Indices(vec![old]))
                }

                DecisionKind::ChooseCards { options, .. }
                    if d.prompt.label.as_ref() == Some(&EXECUTE_DIGIVOLVE_PICK) =>
                {
                    assert_eq!(options, ["T-GHOSTH"]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&WOULD_PAYMENT_GATE) =>
                {
                    assert!(saw_draw_then_trash);
                    assert!(e.game().players[0].trash.iter().any(|c| c == "T-PLAIN"));
                    assert!(e.game().players[0].hand.iter().any(|c| c == "T-PLAIN"));
                    assert!(e.game().current_attack().is_some_and(|a| a.by_execute));
                    saw_payment = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle, "bounded Execute path must settle");
        assert!(saw_draw_then_trash && saw_payment);
        assert_eq!(
            e.committed().memory,
            -5,
            "the scoped rider paid its printed 4 minus 2"
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "T-GHOSTH"),
            "the selected hand card really digivolved before ＜Execute＞ deleted the attacker",
        );
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|c| c == "T-GHOSTH"),
            "the discounted target did not remain in hand",
        );
    }

    #[test]
    fn winning_execute_attack_does_not_delete_the_winner() {
        let reg = Registry::new(vec![&CARD, &GHOST, &PLAIN]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 30;
        game.players[0].battle.push(inst(1, &["EX11-068"], false));
        game.players[0].battle.push(inst(2, &["T-GHOST"], false));
        game.players[0].hand = vec!["T-PLAIN".into()];
        game.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::Pass);
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChooseMode { labels, .. } => Answer::Number(
                    labels
                        .iter()
                        .position(|label| label.en == "player")
                        .unwrap() as i32,
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                _ => crate::card_test_choices::first_complete_selection(&decision.kind),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            engine.committed().result,
            Some(GameResult::Win { player: 0 })
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|inst| inst.iid == 2)
        );
        assert!(engine.committed().current_attack().is_none());
    }

    #[test]
    fn failed_would_payment_does_not_discount_the_next_normal_digivolve() {
        let reg = Registry::new(vec![&GHOST, &GHOST_HIGH, &FAILED_WOULD_PAYMENT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-GHOST"], false));
        g.players[0].battle.push(inst(3, &["T-FAILED-WOULD"], true));
        g.players[0].hand = vec!["T-GHOSTH".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::Idle,
        );
        assert_eq!(
            e.committed().memory,
            6,
            "failed Would Suspend grants no -1 and leaks none"
        );
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some("T-GHOSTH"),
            "the next ordinary digivolve paid its unchanged printed cost",
        );
    }

    // REVERT-PROOF: the SAME [Ghost] attack with `by_execute = false` does NOT offer the digivolve.
    #[test]
    fn non_execute_attack_no_discounted_digivolve() {
        let reg = Registry::new(vec![&CARD, &GHOST, &GHOST_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-068"], false));
        g.players[0].battle.push(inst(2, &["T-GHOST"], false));
        g.players[0].hand = vec!["T-GHOST".into(), "T-GHOSTH".into()];
        g.players[0].deck = vec!["T-GHOST".into(); 3];
        // a normal attack (not ＜Execute＞)
        g.current_attack = Some(crate::AttackState::declared(
            1,
            2,
            crate::AttackTargetData::Player,
        ));
        // suspend yes / trash index 0 — no execute-digivolve prompt is offered.
        let answers = [Answer::Bool(true), Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-068".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 2,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenYouAttack,
            None,
            None,
            None,
            &answers,
            0,
        );
        assert!(matches!(
            execute_after_trash(&ctx, ctx.game.test_reference(2), 0, false).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // Negative: a non-[Ghost] Digimon attacking does NOT fire the box.
    #[test]
    fn non_ghost_attack_no_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-068"], false));
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false));
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("a non-[Ghost] attack must not offer the suspend gate")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Violet stays unsuspended — no trigger"
        );
    }
}
