//! BT25-074 Tankdramon（タンクドラモン） — Digimon / Black·Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Machine]/[D-Brigade]/[ACCEL].
//! Digivolve: Black·Purple Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[D-Brigade]/[ACCEL] trait: Cost 3
//!   (a trait-OR = TWO single-trait lines, same cost).
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] Reveal the top 3 cards of your deck.
//!     You may play 1 play cost 12 or lower [D-Brigade] or [ACCEL] trait Digimon card among them
//!     with the cost reduced by 5. Trash the rest.
//!   [All Turns] [Once Per Turn] When any of your [D-Brigade] or [ACCEL] trait Digimon are
//!     played, 1 of your opponent's Digimon can't digivolve until their turn ends.
//! [Inherited]
//!   [Opponent's Turn] This Digimon with [Chaosmon] in its name or the [D-Brigade] or [ACCEL]
//!     trait gains ＜Reboot＞ and ＜Blocker＞.
//! [Security] (none)
//! Q6369: this card's All Turns effect also triggers from its own play.

use crate::card_query::catalog::bt25_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_074::NO_DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt25_074::PLAY_GATE;

/// A [D-Brigade] or [ACCEL] trait card (exact trait, oracle `digi_types` spelling).
fn d_brigade_or_accel(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt25_074::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt25_074::TRAIT_EXACT_2.matches(&d)
}

/// A play cost 12 or lower [D-Brigade]/[ACCEL] trait Digimon card.
fn le_cost12_brigade_accel_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && d.is_play_cost_at_most(12) && d_brigade_or_accel(d)
}

fn reveal_play_discounted(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let mut ops = Vec::new();
            if reveal.iter().any(le_cost12_brigade_accel_digimon)
                && let Some(&offset) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &reveal,
                            le_cost12_brigade_accel_digimon,
                            0,
                            1,
                            &PLAY_GATE,
                        ),
                    )?
                    .first()
            {
                ops.push(Op::PlayRevealedCardWithPayment {
                    batch: batch.clone(),
                    offset,
                    payment: Payment::PrintedCost { discount: 5 },
                    trigger_on_play: true,
                    enters_suspended: false,
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// `[All Turns][OPT]` `When::WhenPlayed`: when any of YOUR [D-Brigade]/[ACCEL] Digimon are
/// played, 1 opponent Digimon can't digivolve until their turn ends (mandatory).
fn when_own_brigade_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "any of YOUR … Digimon"
        }
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d_brigade_or_accel(&d)) {
            return false;
        }
        true
    })
}

fn when_own_brigade_played(ctx: &Ctx) -> RunResult {
    let dur = until_their_turn_end(ctx);
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &NO_DIGIVOLVE_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid: target,
            restriction: Restriction::Digivolve,
            duration: dur,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[Opponent's Turn]` conditional grant: the host with [Chaosmon] in its name or the
/// [D-Brigade]/[ACCEL] trait gains ＜Reboot＞ and ＜Blocker＞.
fn inherited_reboot_blocker_condition(pctx: &PersistentCtx) -> bool {
    // Judged on the host's CURRENT top (static name/trait reads — no effective-DP/keyword
    // recursion).
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d_brigade_or_accel(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-074",
    name: "タンクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Black·Purple line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[D-Brigade]/[ACCEL] trait: Cost 3 — the
        // trait-OR = two single-trait lines.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["D-ブリガード"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::ACCEL,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Reveal the top 3 cards of your deck. You may play 1 play cost 12 or lower [D-Brigade] or [ACCEL] trait Digimon card among them with the cost reduced by 5. Trash the rest.",
                "【進化時】【アタック時】[ターン1回]自分のデッキの上から3枚オープンする。その中の特徴「D-ブリガード」/「アクセル」を持つ登場コスト12以下のデジモンカード1枚を支払うコスト-5で登場できる。残りは破棄する。",
                "【進化時】【攻擊時】［每回合1次］從我方卡組最上面翻開3張卡片。其中1張擁有「D-旅團」/「加速器」特徵登場消耗值12以下的數碼寶貝卡耗費消耗值-5即可登場。廢除其餘卡片。",
                "【进化时】【攻击时】[每回合1次]翻开我方卡组最上方的3张卡牌。可以以需支付的费用-5登场其中1张拥有“D-旅团”/“ACCEL”特征且登场费用不高于12的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [D-Brigade] or [ACCEL] trait Digimon are played, 1 of your opponent's Digimon can't digivolve until their turn ends.",
                "【お互いのターン】[ターン1回]特徴「D-ブリガード」/「アクセル」を持つ自分のデジモンが登場したとき、相手のターン終了まで、相手のデジモン1体は進化できない。",
                "【雙方回合】［每回合1次］我方擁有「D-旅團」/「加速器」特徵的數碼寶貝登場時，在對方回合結束前，對方1隻數碼寶貝無法進化。",
                "【双方的回合】[每回合1次]当我方拥有“D-旅团”/“ACCEL”特征的数码宝贝登场时，直到对方的回合结束为止，对方的1只数码宝贝无法进化。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| reveal_play_discounted(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(when_own_brigade_played_trigger)),
                run: |ctx| when_own_brigade_played(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_reboot_blocker_condition,
            grants: &[
                Modifier::Keyword(Property::Reboot),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A cost-9 [D-Brigade] Digimon — the reveal box plays it for 9 − 5 = 4.
    static BRIG9: CardDef = CardDef {
        number: "T-BRIG9",
        name: "Brigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    // An [ACCEL] Digimon under the cost line but NOT a Digimon requirement miss — a plain
    // non-trait Digimon that must never be offered.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Chaosmon-named top for the inherited grant.
    static CHAOS: CardDef = CardDef {
        number: "T-CHAOS",
        name: "カオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static UP: CardDef = CardDef {
        number: "T-UP",
        name: "Upmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [When Digivolving][OPT]: reveal 3, play the cost-9 [D-Brigade] card for 9 − 5 = 4, trash
    // the rest. (The digivolve itself: cost 4 + §8-1-3 draw.)
    #[test]
    fn when_digivolving_reveals_and_plays_discounted_rest_to_trash() {
        let reg = Registry::new(vec![&CARD, &BRIG9, &PLAIN, &UP, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-UP"], false));
        g.players[0].hand = vec!["BT25-074".into()];
        // Deck tail = top. The §8-1-3 digivolve draw pops the TAIL first (the top T-FILL), so
        // the box then reveals T-BRIG9, T-PLAIN, T-FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-PLAIN".into(),
            "T-BRIG9".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-BRIG9".to_string()],
                        "only the [D-Brigade]/[ACCEL] Digimon is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4 - 4, "digivolve 4 + discounted play 9−5=4");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-BRIG9")),
            "the revealed card was played"
        );
        // The digivolve drew 1 (deck 4 → 3 pre-reveal), reveal took 3, 1 played, 2 trashed.
        assert_eq!(c.players[0].deck.len(), 0);
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| t.as_str() == "T-PLAIN" || t.as_str() == "T-FILL")
                .count(),
            2,
            "the 2 unplayed reveals were trashed"
        );
    }

    // Q6369: Tankdramon's OWN play fires its [All Turns] box (it carries [D-Brigade]) — the
    // opponent Digimon gets the digivolve lock.
    #[test]
    fn own_play_triggers_the_all_turns_box() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-074".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::state::restriction_active(c, &reg, 10, Restriction::Digivolve),
            "Q6369: the box fired off Tankdramon's own play"
        );
    }

    // The box does NOT fire for a non-[D-Brigade]/[ACCEL] play (no OPT burn either — a later
    // qualifying play the same turn still fires).
    #[test]
    fn non_trait_play_neither_fires_nor_burns_the_opt() {
        let reg = Registry::new(vec![&CARD, &BRIG9, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-074"], false));
        g.players[0].hand = vec!["T-FILL".into(), "T-BRIG9".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        // A plain FILL play: the box must stay silent.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                panic!("a non-trait play must not fire the box");
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        // The [D-Brigade] play the same turn: the OPT was NOT burned → it fires now.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut fired = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => {
                    fired = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(fired, "the qualifying play still fired the un-burned OPT");
    }

    // Inherited: under a [Chaosmon]-named top the host gains ＜Reboot＞+＜Blocker＞ on the
    // OPPONENT'S turn only; under a plain top it gains neither.
    #[test]
    fn inherited_grants_reboot_blocker_under_chaosmon_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &CHAOS, &PLAIN, &FILL]);
        let mut g = base();
        g.turn = 1; // P1's turn — for P0's inherited box this is [Opponent's Turn]
        g.memory = -3; // P1 acts: memory on the P0-view axis goes negative
        g.players[0]
            .battle
            .push(inst(1, &["BT25-074", "T-CHAOS"], false));
        g.players[0]
            .battle
            .push(inst(2, &["BT25-074", "T-PLAIN"], false));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "a plain top gets nothing"
        );
        // On the controller's own turn the grant is off.
        g.turn = 0;
        g.memory = 3;
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Reboot));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn owned_discounted_play_keeps_reveals_through_would_and_does_not_discount_later_play() {
        static WOULD_GATE: PromptRef = PromptRef::new(
            "Reduce this play cost by 1?",
            "この登場コストを1減らす？",
            "使此次登場費用減少 1？",
            "使此次登场费用减少 1？",
        );
        static REDUCER: CardDef = CardDef {
            number: "T-OWNED-REDUCER",
            name: "Owned play reducer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !matches!(ctx.event.single_play(), Some((_, card)) if card == "T-BRIG9")
                        {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if is_suspended(ctx.game, &me) || !ctx.pick_yesno_prompt(&WOULD_GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::Suspend { iid: me }],
                            replace: crate::ReplaceData::ReducePlayCost(1),
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BRIG9, &PLAIN, &FILL, &REDUCER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-074"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-OWNED-REDUCER"], false));
        g.players[0].hand = vec!["T-BRIG9".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-PLAIN".into(),
            "T-BRIG9".into(),
        ];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut saw_would = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&WOULD_GATE))
            {
                saw_would = true;
                assert_eq!(e.game().memory, 10, "Would precedes actual payment");
                assert_eq!(
                    e.game().players[0].hand,
                    ["T-BRIG9"],
                    "the held copy never enters the hand"
                );
                assert_eq!(e.game().players[0].deck, ["T-FILL"]);
                assert!(
                    e.game().players[0].trash.is_empty(),
                    "rest is still held during Would"
                );
                assert_eq!(e.game().players[0].battle.len(), 2);
                e = Engine::restore(e.snapshot(), &reg);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&PLAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!((min, max), (0, 1));
                    assert_eq!(options.len(), 1);
                    assert_eq!(d.prompt.revealed.len(), 3);
                    assert_eq!(e.game().players[0].deck, ["T-FILL"]);
                    assert!(e.game().players[0].trash.is_empty());
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(if true { vec![0] } else { vec![] }))
                }
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&WOULD_GATE) =>
                {
                    saw_would = true;
                    assert_eq!(e.game().memory, 10, "Would precedes actual payment");
                    assert_eq!(
                        e.game().players[0].hand,
                        ["T-BRIG9"],
                        "the held copy never enters the hand"
                    );
                    assert_eq!(e.game().players[0].deck, ["T-FILL"]);
                    assert!(
                        e.game().players[0].trash.is_empty(),
                        "rest is still held during Would"
                    );
                    assert_eq!(e.game().players[0].battle.len(), 2);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => {
                    assert_eq!((min, max), (1, 1));
                    assert_eq!(options, ["T-BRIG9"]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate && saw_would);
        assert_eq!(e.committed().memory, 7, "9 - 5 - 1 was actually paid");
        assert_eq!(e.committed().players[0].battle.len(), 3);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("reducer")
                .suspended
        );
        assert_eq!(e.committed().players[0].trash, ["T-PLAIN", "T-FILL"]);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            -2,
            "the later hand play costs the full 9"
        );
        assert_eq!(e.committed().players[0].battle.len(), 4);
    }

    #[test]
    fn owned_reveal_trashes_rest_after_declined_blocked_or_empty_play() {
        let reg = Registry::new(vec![&CARD, &BRIG9, &PLAIN, &FILL]);
        for mode in 0..4 {
            let mut g = base();
            g.players[0].battle.push(inst(1, &["BT25-074"], false));
            g.players[0].deck = if mode == 3 {
                Vec::new()
            } else {
                vec![
                    "T-FILL".into(),
                    "T-PLAIN".into(),
                    if mode == 2 { "T-PLAIN" } else { "T-BRIG9" }.into(),
                ]
            };
            g.ensure_card_ids();
            let expected = g.players[0].deck.iter().rev().cloned().collect::<Vec<_>>();
            g.cant_play_digimon_by_effect = (mode == 1).then_some(0);
            g.players[1].security = vec![SecCard::down("T-FILL".into())];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut saw_gate = false;
            for _ in 0..15 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChooseCards {
                        options, min, max, ..
                    } if d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLAY_GATE) =>
                    {
                        saw_gate = true;
                        assert_eq!((min, max), (0, 1));
                        assert_eq!(options.len(), 1);
                        assert!(mode < 2);
                        assert!(e.game().players[0].deck.is_empty());
                        assert!(e.game().players[0].trash.is_empty());
                        assert_eq!(d.prompt.revealed.len(), 3);
                        e.answer_choice(Answer::Indices(if mode == 1 { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseCards {
                        options, min, max, ..
                    } => {
                        assert_eq!(mode, 1);
                        assert_eq!((min, max), (1, 1));
                        assert_eq!(options, ["T-BRIG9"]);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(saw_gate, mode < 2);
            assert_eq!(e.committed().memory, 10);
            assert_eq!(e.committed().players[0].battle.len(), 1);
            assert_eq!(
                crate::card_numbers(&e.committed().players[0].trash),
                crate::card_numbers(&expected)
            );
            assert!(e.committed().players[0].deck.is_empty());
            assert_eq!(
                e.events()
                    .iter()
                    .filter(|event| matches!(event,
                        ClientEvent::Revealed { player: 0, cards } if cards == &expected
                    ))
                    .count(),
                usize::from(mode != 3)
            );
        }
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.digivolve.len(), 4, "2 colour lines + 2 trait-OR lines");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["D-ブリガード"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.cost == 3)
        );
        assert!(le_cost12_brigade_accel_digimon(&crate::LiveCard::loose(
            &BRIG9
        )));
        assert!(
            !le_cost12_brigade_accel_digimon(&crate::LiveCard::loose(&PLAIN)),
            "no trait"
        );
    }
}
