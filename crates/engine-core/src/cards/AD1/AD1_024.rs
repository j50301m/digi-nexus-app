//! AD1-024 Imperialdramon: Fighter Mode（インペリアルドラモン：ファイターモード） — Digimon / Blue·Green / Lv.6 / DP 13000 / play 13 /
//!   Mega / Free / [Ancient Dragonkin]/[Hero].
//! Digivolve (standard): Blue·Green Lv.5: Cost 5 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] [Imperialdramon: Dragon Mode]: Cost 1/Lv.5 w/[Hero] trait: Cost 5
//! [Effect]
//!   ＜Security A. +1＞ ＜Blocker＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] Return 1 of your opponent's lowest DP
//!     Digimon to the bottom of the deck.
//!   [All Turns] [Once Per Turn] When Digimon are played or digivolve, you may suspend 1 of your
//!     opponent's Digimon and unsuspend this Digimon. Then, if played or digivolved by effects,
//!     you may return 1 of your opponent's suspended Digimon to the bottom of the deck.
//! [Inherited] / [Security] (none)
//! Q&A: Q6115 — the `[All Turns]` box ALSO triggers on this card's OWN play / the digivolve into
//!   it, and that arrival's cause feeds the "if played or digivolved by effects" rider. Q6518 —
//!   after suspending an opponent Digimon with this effect, the unsuspend is NOT declinable (one
//!   bonded package; "must also unsuspend if it is possible to do so"). Q6519 — the ONE
//!   `[Once Per Turn]` burns on the first activation regardless of cause (a non-effect activation
//!   spends it for later effect triggers too).
//!   Q6916 — with NO suspendable opponent Digimon the unsuspend may still happen alone; when one
//!   exists, suspending it is REQUIRED to unsuspend (no suspend-less unsuspend).
//!
//! References: §15-14, §2-3-1-2.
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_024::RETURN_LOWEST_PICK;

use crate::decision::prompt::catalog::ad1_024::BOTTOM_PICK;
use crate::decision::prompt::catalog::ad1_024::SUSPEND_PICK;
use crate::decision::prompt::catalog::ad1_024::UNSUSPEND_ALONE_GATE;

/// box1 (both timings, one shared OPT key): mandatory return of 1 opponent lowest-effective-DP
/// Digimon to the deck bottom (live minimum, tie → labeled pick).
fn return_lowest_dp(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    let dp_of = |iid: Iid| ctx.game.dp(ctx.registry, &iid);
    let min_dp = CardNumber::lowest(pool.iter().map(|i| dp_of(i.clone())));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let lowest: Vec<Iid> = pool
        .into_iter()
        .filter(|i| dp_of(i.clone()) == min_dp)
        .collect();
    let Some(t) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &RETURN_LOWEST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: t,
        top: false,
    }]))
}

/// box2 `[All Turns][OPT]` (`When::AnyPlayedOrAnyDigivolved`): optional bonded
/// suspend-1-opponent + unsuspend-self (Q6518/Q6916), then the by-effect return rider.
fn any_played_or_digivolved(ctx: &Ctx) -> RunResult {
    // The A4 provenance flag on the JUST-fired event (play or digivolve, either player) —
    // Q6115: the broadcast includes this card's own arrival.
    let by_effect = match ctx.event.clone() {
        Event::CardsPlayed { .. } => ctx.event.effect_plays().next().is_some(),
        Event::Digivolved { by_effect, .. } => by_effect,
        _ => return Ok(Outcome::Nothing),
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // Q6916 "a Digimon that can suspend": unsuspended AND not under a Restriction::Suspend lock.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon().suspended(false))
        .into_iter()
        .filter(|i| !ctx.restricted(i, Restriction::Suspend))
        .collect();
    if !cands.is_empty() {
        // With a suspendable opponent Digimon the halves are BONDED (Q6518/Q6916): accepting
        // means suspend 1 AND unsuspend this Digimon; no suspend-less unsuspend exists.
        {
            if let Some(s) = ctx
                .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::Suspend { iid: s });
                ops.push(Op::Unsuspend { iid: me });
            }
        }
    } else if ctx.pick_yesno_prompt(&UNSUSPEND_ALONE_GATE)? {
        // Q6916: with no suspendable opponent Digimon the unsuspend may still happen alone.
        ops.push(Op::Unsuspend { iid: me });
    }
    if ops.is_empty() {
        return return_after_suspend(ctx, by_effect);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        return_after_suspend(ctx, by_effect)
    }))
}

fn return_after_suspend(ctx: &Ctx, by_effect: bool) -> RunResult {
    let mut ops = Vec::new();
    if by_effect {
        let rcands = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
        if !rcands.is_empty()
            && let Some(t) = ctx
                .pick_from_iids_prompt(rcands, 0, 1, &BOTTOM_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::ReturnToDeckBottom { iid: t, top: false });
        }
    }
    // Fully declined = not activated: the §15-14-1 key survives (Q6519 bites only on a
    // genuine activation).
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "AD1-024",
    name: "インペリアルドラモン：ファイターモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN, crate::TypeTrait::HERO],
    digivolve: &[
        // §4-24: the printed Blue·Green line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // SDC: [Imperialdramon: Dragon Mode]: Cost 1 — a bare-bracket EXACT-name line
        // (§2-3-1-2, `name_is` alias-aware), no printed level constraint.
        DigivolveReq {
            name_exact: Some("インペリアルドラモン：ドラゴンモード"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.5 w/[Hero] trait: Cost 5.
        DigivolveReq {
            traits: &["ヒーロー"],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::SecurityAttack(1), Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Return 1 of your opponent's lowest DP Digimon to the bottom of the deck.",
                "【進化時】【アタック時】[ターンに1回]最もDPの低い相手のデジモン1体をデッキの下に戻す。",
                "【進化時】【攻擊時】［每回合1次］將對方1隻DP值最低的數碼寶貝放回卡組下面。",
                "【进化时】【攻击时】[每回合1次]将对方1只DP最低的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Digimon are played or digivolve, you may suspend 1 of your opponent's Digimon and unsuspend this Digimon. Then, if played or digivolved by effects, you may return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【お互いのターン】[ターンに1回]デジモンが登場/進化したとき、相手のデジモン1体をレストさせ、このデジモンをアクティブにできる。その後、効果で登場/進化していたなら、レスト状態の相手のデジモン1体をデッキの下に戻せる。",
                "【雙方回合】［每回合1次］數碼寶貝登場/進化時，使對方1隻數碼寶貝休息、此數碼寶貝可置為活動狀態。之後，若以此效果登場/進化，可將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【双方的回合】[每回合1次]当数码宝贝登场/进化时，可以将对方的1只数码宝贝转换为休息状态，并将此数码宝贝转换为活跃状态。此后，若是通过效果登场/进化，则可以将对方1只休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| return_lowest_dp(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::AnyPlayedOrAnyDigivolved,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| any_played_or_digivolved(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG7: CardDef = CardDef {
        number: "T-BIG7",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LOW3: CardDef = CardDef {
        number: "T-LOW3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID5: CardDef = CardDef {
        number: "T-MID5",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The exact-name SDC source (the real Dragon Mode is Lv.6 — a 6-to-6 line).
    static DRAGON: CardDef = CardDef {
        number: "T-DRG",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A P0 [Main] Tamer that effect-plays P0's own trash card 0 for free (a by-effect play —
    // the BT25-077 fixture).
    static REVIVER: CardDef = CardDef {
        number: "T-REV",
        name: "リバイブモン",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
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
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BIG7, &LOW3, &MID5, &FILL, &DRAGON, &REVIVER])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 100;
        g
    }

    // box1 [When Attacking]: the MANDATORY lowest-DP return — the 7000-DP defender is excluded
    // from candidates, the two tied 3000-DP Digimon force the labeled pick, and the picked one
    // goes to the deck BOTTOM (Vec front). The attack still resolves.
    #[test]
    fn when_attacking_returns_lowest_dp_to_deck_bottom() {
        let reg = registry();
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["AD1-024"], false));
        g.players[1].battle.push(inst(20, &["T-BIG7"], true)); // suspended defender, DP 7000
        g.players[1].battle.push(inst(21, &["T-LOW3"], false)); // DP 3000 — tied lowest
        g.players[1].battle.push(inst(22, &["T-LOW3"], false)); // DP 3000 — tied lowest
        g.players[1].deck = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut saw_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(label.as_ref(), Some(RETURN_LOWEST_PICK.text()));
                    assert_eq!(
                        options,
                        vec![21, 22],
                        "only the tied lowest-DP Digimon offered"
                    );
                    saw_pick = true;
                    e.answer_choice(Answer::Iids(vec![21]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_pick, "the mandatory tie pick paused");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the picked lowest-DP Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-LOW3"),
            "returned to the deck BOTTOM (Vec front)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 22),
            "the tied twin stayed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the battle still resolved — the 7000-DP defender lost to 13000"
        );
    }

    // box2 on NORMAL plays: (a) declining the gate = NO unsuspend at all (Q6518 — the halves
    // are bonded) and the OPT key survives; (b) accepting suspends the pick and unsuspends
    // this Digimon; (c) the key is then spent (Q6519) — a third play gets no offer.
    #[test]
    fn normal_play_bonds_suspend_to_unsuspend_and_burns_key_on_activation() {
        let reg = registry();
        let mut g = base();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["AD1-024"], true)); // suspended — wants the unsuspend
        g.players[0].hand = vec!["T-FIL".into(), "T-FIL".into(), "T-FIL".into()];
        g.players[1].battle.push(inst(10, &["T-LOW3"], false));
        g.players[1].battle.push(inst(12, &["T-LOW3"], false));
        g.players[1].battle.push(inst(11, &["T-MID5"], true)); // already suspended — no candidate
        let mut e = Engine::new(g, &reg);
        // (a) decline: nothing happens, the key survives.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Q6518: declining the suspend = no unsuspend either"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "nothing was suspended on the decline"
        );
        // (b) accept on the NEXT play (the key survived the decline): pick 10 → 10 suspends,
        // this Digimon unsuspends.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(label.as_ref(), Some(SUSPEND_PICK.text()));
                    assert_eq!(
                        options,
                        vec![10, 12],
                        "only UNSUSPENDED opponent Digimon offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the picked opponent Digimon suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "this Digimon unsuspended (the bonded package)"
        );
        // (c) Q6519: the key is spent — the third play offers nothing.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("[Once Per Turn] spent — no second offer");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
    }

    // box2 on a BY-EFFECT play: the rider offers the suspended return, and its candidate pool
    // includes the Digimon actually suspended by THIS activation alongside the
    // pre-suspended one.
    #[test]
    fn by_effect_play_offers_suspended_return_including_fresh_suspend() {
        let reg = registry();
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["AD1-024"], true));
        g.players[0].battle.push(inst(2, &["T-REV"], false));
        g.players[0].trash = vec!["T-FIL".into()];
        g.players[1].battle.push(inst(10, &["T-LOW3"], false));
        g.players[1].battle.push(inst(12, &["T-LOW3"], false));
        g.players[1].battle.push(inst(11, &["T-MID5"], true)); // pre-suspended
        g.players[1].deck = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_rider_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // both gates: opt in
                DecisionKind::ChooseDigimon { options, .. }
                    if label == Some(SUSPEND_PICK.text().clone()) =>
                {
                    assert_eq!(options, vec![10, 12]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { mut options, .. }
                    if label == Some(BOTTOM_PICK.text().clone()) =>
                {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .any(|i| i.iid == 10 && i.suspended),
                        "the suspend is real before the return choice"
                    );
                    // The just-suspended 10 joins the pre-suspended 11.
                    options.sort_unstable();
                    assert_eq!(options, vec![10, 11]);
                    saw_rider_pick = true;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_rider_pick, "the by-effect rider offered the return");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the pre-suspended Digimon was returned"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-MID5"),
            "…to the deck BOTTOM"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the suspend half still applied"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "this Digimon unsuspended"
        );
    }

    // Q6115: digivolving INTO this card fires its own [All Turns] box — and the
    // [Imperialdramon: Dragon Mode] exact-name SDC line costs 1. box1 (WhenDigivolving) returns
    // the lowest-DP Digimon; box2 then suspends the survivor.
    #[test]
    fn self_digivolve_via_dragon_mode_line_triggers_both_boxes() {
        let reg = registry();
        let mut g = base();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-DRG"], false));
        g.players[0].hand = vec!["AD1-024".into()];
        g.players[0].deck = vec!["T-FIL".into(), "T-FIL".into()]; // the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-LOW3"], false)); // DP 3000 — the lowest
        g.players[1].battle.push(inst(11, &["T-MID5"], false)); // DP 5000
        g.players[1].deck = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. }
                    if label == Some(RETURN_LOWEST_PICK.text().clone()) =>
                {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. }
                    if label == Some(SUSPEND_PICK.text().clone()) =>
                {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 3 - 1, "the exact-name Dragon Mode line costs 1");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack_top().is_some_and(|t| t == "AD1-024")),
            "digivolved into Fighter Mode"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-LOW3"),
            "box1 returned the lowest-DP Digimon to the deck bottom"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "Q6115: box2 fired on the self-digivolve and suspended the survivor"
        );
    }

    #[test]
    fn static_shape() {
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two §4-24 colour lines + two SDC alternative lines"
        );
        assert!(
            CARD.digivolve.iter().any(|r| r.name_exact
                == Some("インペリアルドラモン：ドラゴンモード")
                && r.cost == 1
                && r.level.is_none()),
            "the bare-bracket exact-name line has no level constraint"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ヒーロー"] && r.level == Some(5) && r.cost == 5)
        );
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!((1..2).all(|i| CARD.effects[0].shares_box_with(&CARD.effects[i])));
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(
            crate::cards::card_st1_03::CARD.play_cost,
            CardNumber::new(3)
        );
        // Q6916's no-suspendable-opponent branch, reached by two real normal plays.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["AD1-024"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0].hand = vec!["ST1-03".into(); 2];
            let mut engine = Engine::new(game, &registry);
            for index in 0..2 {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real play pause").clone();
                    assert_ne!(
                        decision.prompt.label.as_ref(),
                        Some(SUSPEND_PICK.text()),
                        "no opponent can suspend"
                    );
                    let answer =
                        if decision.prompt.label.as_ref() == Some(UNSUSPEND_ALONE_GATE.text()) {
                            gates += 1;
                            assert_eq!(decision.chooser, 0);
                            assert_eq!(decision.prompt.source.as_deref(), Some("AD1-024"));
                            assert!(matches!(
                                decision.kind.selection_kind(),
                                DecisionKind::YesNo | DecisionKind::Confirm
                            ));
                            Answer::Bool(index != 0 || accept_first)
                        } else {
                            match decision.kind.selection_kind() {
                                DecisionKind::ChoosePendingEffect { options } => {
                                    Answer::Number(options.len() as i32)
                                }
                                other => panic!("unexpected formal play choice: {other:?}"),
                            }
                        };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(
                    result,
                    StepResult::Idle,
                    "real pending decision: {:?}",
                    engine.decision()
                );
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "Q6519 spends the actual activation; refusing the whole optional processing does not activate it"
                );
                assert_eq!(engine.game().turn, 0);
                assert_eq!(engine.game().memory, 10 - 3 * (index as i32 + 1));
                assert_eq!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .filter(
                            |instance| instance.stack_top().map(String::as_str) == Some("ST1-03")
                        )
                        .count(),
                    index + 1
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("AD1-024"));
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed play before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }

    #[test]
    fn self_gate_q6916_retains_bonded_suspendable_opponent_processing() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["AD1-024"], suspended));
            game.players[0].hand = vec!["ST1-03".into(); 2];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(11, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            for index in 0..2 {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 }),
                );
                let mut choices = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine
                        .decision()
                        .expect("real bonded-processing pause")
                        .clone();
                    assert_ne!(
                        decision.prompt.label.as_ref(),
                        Some(UNSUSPEND_ALONE_GATE.text()),
                        "a suspendable opponent requires the bonded package"
                    );
                    let answer = if decision.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        choices += 1;
                        assert_eq!(decision.chooser, 0);
                        assert!(
                            matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[9, 10])
                        );
                        if index != 0 || accept_first {
                            Answer::Iids(vec![9])
                        } else {
                            Answer::Iids(vec![])
                        }
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            other => {
                                panic!("unexpected formal bonded-processing choice: {other:?}")
                            }
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(
                    result,
                    StepResult::Idle,
                    "real pending decision: {:?}",
                    engine.decision()
                );
                assert_eq!(choices, if index == 0 || !accept_first { 1 } else { 0 });
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 1
                            && instance.suspended == (index == 0 && suspended && !accept_first))
                );
                assert!(
                    engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 9
                            && instance.suspended == (index != 0 || accept_first))
                );
                assert!(
                    engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 10 && !instance.suspended)
                );
                assert!(
                    engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 11 && instance.suspended)
                );
                assert_eq!(engine.game().memory, 10 - 3 * (index + 1));
            }
        }
    }

    #[test]
    fn self_gate_q6916_treats_a_formally_locked_active_opponent_as_unavailable() {
        use crate::decision::prompt::catalog::ad1_014::{
            LOCK_PICK, UNSUSPEND_GATE as METALGARURUMON_GATE,
        };
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_12::CARD.card_type, CardType::Tamer);
        assert_eq!(crate::cards::card_st2_12::CARD.card_type, CardType::Tamer);
        assert_eq!(crate::cards::card_st1_11::CARD.level, CardNumber::new(6));
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game.players[0]
            .battle
            .push(self_gate_instance(1, &["AD1-024"], false));
        game.players[0]
            .battle
            .push(self_gate_instance(2, &["AD1-014"], false));
        game.players[0]
            .battle
            .push(self_gate_instance(3, &["ST1-12"], false));
        game.players[0]
            .battle
            .push(self_gate_instance(4, &["ST2-12"], false));
        game.players[0].hand = vec!["ST1-03".into()];
        game.players[1]
            .battle
            .push(self_gate_instance(9, &["ST1-11"], false));
        game.players[1].security = vec![SecCard::down("ST1-03".into())];
        let mut engine = Engine::new(game, &registry);
        // AD1-014's real attack installs its printed cannot-suspend effect, using two real Tamer colors.
        let mut result = self_gate_input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            }),
        );
        let mut locks = 0;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("real lock-setting pause").clone();
            let answer = if decision.prompt.label.as_ref() == Some(LOCK_PICK.text()) {
                locks += 1;
                assert!(
                    matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[9])
                );
                Answer::Iids(vec![9])
            } else if decision.prompt.label.as_ref() == Some(METALGARURUMON_GATE.text()) {
                Answer::Bool(false)
            } else {
                match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("unexpected lock-setting choice: {other:?}"),
                }
            };
            result = self_gate_answer(&mut engine, &registry, answer);
        }
        assert_eq!(
            result,
            StepResult::Idle,
            "real pending decision: {:?}",
            engine.decision()
        );
        assert_eq!(locks, 1);
        assert!(
            engine.game().players[1]
                .battle
                .iter()
                .any(|instance| instance.iid == 9 && !instance.suspended)
        );
        let mut result = self_gate_input(
            &mut engine,
            &registry,
            Ok(Action::PlayFromHand { player: 0, idx: 0 }),
        );
        let mut alone_choices = 0;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("real Q6916 pause").clone();
            assert_ne!(
                decision.prompt.label.as_ref(),
                Some(SUSPEND_PICK.text()),
                "the active opponent cannot suspend under its actual printed lock"
            );
            let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_ALONE_GATE.text()) {
                alone_choices += 1;
                assert_eq!(decision.chooser, 0);
                Answer::Bool(true)
            } else {
                match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("unexpected Q6916 choice: {other:?}"),
                }
            };
            result = self_gate_answer(&mut engine, &registry, answer);
        }
        assert_eq!(
            result,
            StepResult::Idle,
            "real pending decision: {:?}",
            engine.decision()
        );
        assert_eq!(alone_choices, 1);
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .any(|instance| instance.iid == 1 && !instance.suspended)
        );
        assert!(
            engine.game().players[1]
                .battle
                .iter()
                .any(|instance| instance.iid == 9 && !instance.suspended)
        );
    }

    #[test]
    fn self_gate_formal_effect_play_keeps_the_post_suspend_return_pool() {
        use crate::decision::prompt::catalog::bt16_092::PLAY_PICK as EFFECT_PLAY_PICK;
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st9_04::CARD.name, "エクスブイモン");
        assert_eq!(
            crate::cards::card_bt16_092::CARD.play_cost,
            CardNumber::new(3)
        );
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game.players[0]
            .battle
            .push(self_gate_instance(1, &["AD1-024"], false));
        game.players[0].hand = vec!["BT16-092".into(), "ST9-04".into(), "ST1-03".into()];
        game.players[1]
            .battle
            .push(self_gate_instance(9, &["ST1-03"], false));
        game.players[1]
            .battle
            .push(self_gate_instance(10, &["ST1-03"], false));
        game.players[1]
            .battle
            .push(self_gate_instance(11, &["ST1-03"], true));
        game.players[1].deck = vec!["ST1-11".into()];
        let mut engine = Engine::new(game, &registry);
        let mut result = self_gate_input(
            &mut engine,
            &registry,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        let mut stages = Vec::new();
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("real effect-play pause").clone();
            let answer = if decision.prompt.label.as_ref() == Some(EFFECT_PLAY_PICK.text()) {
                stages.push("play");
                assert!(
                    matches!(decision.kind.selection_kind(), DecisionKind::ChooseCards { options, .. } if options == &["ST9-04".to_string()])
                );
                Answer::Indices(vec![0])
            } else if decision.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                stages.push("suspend");
                assert!(
                    matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[9, 10])
                );
                Answer::Iids(vec![9])
            } else if decision.prompt.label.as_ref() == Some(BOTTOM_PICK.text()) {
                stages.push("return");
                assert!(
                    matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[9, 11])
                );
                assert!(
                    engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 9 && instance.suspended)
                );
                assert!(
                    engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 10 && !instance.suspended)
                );
                assert_eq!(decision.prompt.source.as_deref(), Some("AD1-024"));
                Answer::Iids(vec![11])
            } else {
                match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("unexpected formal effect-play choice: {other:?}"),
                }
            };
            result = self_gate_answer(&mut engine, &registry, answer);
        }
        assert_eq!(
            result,
            StepResult::Idle,
            "real pending decision: {:?}",
            engine.decision()
        );
        assert_eq!(stages, vec!["play", "suspend", "return"]);
        assert_eq!(
            engine.game().memory,
            7,
            "only the printed Option cost was paid"
        );
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .any(|instance| instance.stack_top().map(String::as_str) == Some("ST9-04"))
        );
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .any(|instance| instance.iid == 1 && !instance.suspended)
        );
        assert!(
            engine.game().players[1]
                .battle
                .iter()
                .any(|instance| instance.iid == 9 && instance.suspended)
        );
        assert!(
            engine.game().players[1]
                .battle
                .iter()
                .any(|instance| instance.iid == 10 && !instance.suspended)
        );
        assert!(
            !engine.game().players[1]
                .battle
                .iter()
                .any(|instance| instance.iid == 11)
        );
        assert_eq!(
            engine.game().players[1]
                .deck
                .first()
                .map(|card| card.number().as_str()),
            Some("ST1-03")
        );
        // Q6519: the effect-play activation also consumed the normal-play use of this frame.
        let mut result = self_gate_input(
            &mut engine,
            &registry,
            Ok(Action::PlayFromHand { player: 0, idx: 0 }),
        );
        for _ in 0..10 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine
                .decision()
                .expect("real later normal-play pause")
                .clone();
            assert_ne!(decision.prompt.label.as_ref(), Some(SUSPEND_PICK.text()));
            assert_ne!(decision.prompt.label.as_ref(), Some(BOTTOM_PICK.text()));
            assert_ne!(
                decision.prompt.label.as_ref(),
                Some(UNSUSPEND_ALONE_GATE.text())
            );
            let DecisionKind::ChoosePendingEffect { options } = decision.kind.selection_kind()
            else {
                panic!("unexpected later normal-play choice");
            };
            result = self_gate_answer(&mut engine, &registry, Answer::Number(options.len() as i32));
        }
        assert_eq!(
            result,
            StepResult::Idle,
            "real pending decision: {:?}",
            engine.decision()
        );
        assert_eq!(engine.game().memory, 4);
    }
}
