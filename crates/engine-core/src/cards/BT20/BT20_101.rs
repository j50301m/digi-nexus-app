//! BT20-101 Zephagamon ACE（ゼファーガモンACE） — Digimon / Green / Lv.6 / DP 13000 / play cost 8 / Mega / Data /
//!   [Magic Knight]·[Vortex Warriors]·[LIBERATOR].
//! Digivolve: Green Lv.5: Cost 5.
//! [Special Digivolution Condition] [Digivolve] Play cost 10 or higher Lv.6 w/[Vortex Warriors] trait:
//!   Cost 1
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞
//!   ＜Piercing＞ ＜Vortex＞ ＜Blocker＞
//!   [All Turns] [Once Per Turn] When any Digimon suspend, this Digimon may unsuspend.
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. Then, for every 2 suspended Digimon, you
//!     may return 1 of your opponent's suspended Digimon to the bottom of the deck.
//!   (Rule) Trait: Has [Bird Dragon] Type.
//! [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4415, Q4416, Q5100, §16-26, §2-3-1-4, §2-3-5-1.

use crate::cards::prelude::*;

// Q4416: either player's Digimon. The side belongs in the wording — a player reading "1 Digimon"
// assumes their own and stops looking at the opponent's board.
use crate::decision::prompt::catalog::bt20_101::SUSPEND_PICK;
// The zh slots said "the opponent SUSPENDS Digimon" — the state adjective 休息狀態／休息状态 had
// been swapped for the verb phrase, which turns the card's own noun into someone taking an action.
// Wording re-derived from this card's printed text.
use crate::decision::prompt::catalog::bt20_101::RETURN_PICK;
use crate::decision::prompt::catalog::bt20_101::UNSUSPEND_GATE;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT20-101");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (Q4416 — either player's); then for
/// every 2 suspended Digimon, you may return 1 opponent suspended Digimon to the deck bottom.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // Q4416 / §1-3-3: either player's Digimon, including an already-rested one.
    let suspend_cands = ctx.all_digimons(Filter::any_digimon());
    if suspend_cands.is_empty() {
        return bottom_per_two_suspended(ctx);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(suspend_cands, 0, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return bottom_per_two_suspended(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        |ctx, _applied| bottom_per_two_suspended(ctx),
    ))
}

/// "Then, for every 2 suspended Digimon, you may return 1 of your opponent's suspended Digimon to
/// the bottom of the deck." — both the count and the candidate list are READ on the board the
/// suspend left. §15-15-5-3: a Digimon that "isn't affected by your effects" can be chosen by the
/// suspend and never become suspended, so it counts for neither.
fn bottom_per_two_suspended(ctx: &Ctx) -> RunResult {
    let total_suspended = ctx
        .all_digimons(Filter::any_digimon())
        .into_iter()
        .filter(|iid| is_suspended(ctx.game, iid))
        .count();
    let n = (total_suspended / 2) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let return_cands: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    if return_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "up to N" mass pick — label only, no yes/no gate (0 = decline).
    let cap = n.min(return_cands.len() as u8);
    let ops: Vec<Op> = Simultaneous::ReturnToDeck {
        targets: ctx.pick_from_iids_prompt(return_cands, 0, cap, &RETURN_PICK)?,
        top: false,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[All Turns][OPT]`: when ANY Digimon (Q4415 — either player's) becomes suspended, this Digimon may
/// unsuspend.
fn on_any_suspend_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-101",
    name: "ゼファーガモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // (a) the printed standard Green Lv.5 cost-5 line.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // (b) N9 [Special Digivolution Condition]: "Play cost 10 or higher Lv.6 w/[Vortex Warriors]:
        // Cost 1" — the play-cost half is the typed bound, read as the source's CURRENT cost
        // (ADR-0012 operation 1).
        DigivolveReq {
            colors: &[],
            level: Some(6),
            cost: 1,
            traits: &["ヴォルテクスウォリアー"],
            source_play_cost: Some(PlayCostBound::AtLeast(10)),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAGIC_KNIGHT,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["鳥竜型"],
    also_named: &["ゼファーガモン"],
    properties: &[
        Property::Piercing,
        Property::Vortex,
        Property::Blocker,
        Property::BlastDigivolve,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon suspend, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]デジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, for every 2 suspended Digimon, you may return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【登場時】【進化時】デジモン1体をレストできる。その後、レスト状態のデジモン2体ごとに、レスト状態の相手のデジモン1体をデッキの下に戻せる。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。之後，每有2隻休息狀態的數碼寶貝，可將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，场上每存在2只休息状态的数码宝贝，可以将对方1只休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_suspend_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.5 source for the regular digivolve line.
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A play-cost-11 Lv.6 [Vortex Warriors] source — satisfies ONLY the N9 play-cost line.
    static VORTEX6: CardDef = CardDef {
        number: "T-V6",
        name: "Vortex6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow], // NOT green — proves the N9 line has no colour requirement
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11), // ≥10 → the bound is satisfied
        traits: &[crate::TypeTrait::VORTEX_WARRIORS],
        ..CardDef::EMPTY
    };
    // A Tamer whose `[Main]` takes iid 1's play cost down by 2 (the BT16-060 / EX10-033 shape).
    static COST_CUTTER: CardDef = CardDef {
        number: "T-CUT",
        name: "Cuttermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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
                        crate::OpData::ModifyPlayCost {
                            iid: ctx.game.test_reference(1),
                            delta: -2,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A play-cost-9 Lv.6 [Vortex Warriors] source — FAILS the N9 ≥10 gate.
    static VORTEX6_LOW: CardDef = CardDef {
        number: "T-V6L",
        name: "Vortex6Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(9), // <10 → the bound is NOT satisfied
        traits: &[crate::TypeTrait::VORTEX_WARRIORS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_two_digivolve_lines_no_and() {
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Vortex));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(CARD.rule_traits.contains(&"鳥竜型"));
        assert!(crate::test_name_is(&CARD, "ゼファーガモン"));
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "regular Green Lv.5 + the N9 play-cost line"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND digivolve line"
        );
        // The regular line: green Lv.5 cost 5.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(5) && r.cost == 5)
        );
        // The N9 line: the ≥10 play-cost bound, Lv.6, [Vortex Warriors], cost 1, no colour.
        let n9 = CARD
            .digivolve
            .iter()
            .find(|r| r.source_play_cost == Some(PlayCostBound::AtLeast(10)))
            .expect("N9 line");
        assert_eq!(n9.level, Some(6));
        assert_eq!(n9.cost, 1);
        assert_eq!(n9.colors, &[] as &[Color]);
        assert!(n9.traits.contains(&"ヴォルテクスウォリアー"));
    }

    // N9: a play-cost-11 Lv.6 [Vortex Warriors] source digivolves into Zephagamon ACE for
    // cost 1. REVERT-PROOF: a play-cost-9 source can't use the cost-1 line (only the colour-failing
    // regular line, which it also fails → no digivolve).
    #[test]
    fn n9_play_cost_line_cost_one() {
        let reg = Registry::new(vec![&CARD, &VORTEX6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-V6"], false)); // play-cost-11 Lv.6 [Vortex Warriors]
        g.players[0].hand = vec!["BT20-101".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Multiple satisfied lines would raise ChooseMode; the source meets only the N9 line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the [When Digivolving] suspend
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-101")),
            "digivolved into Zephagamon ACE via the N9 play-cost line"
        );
        assert_eq!(c.memory, 4, "the N9 line cost 1 (memory 5 → 4)");
    }

    // REVERT-PROOF: a play-cost-9 Lv.6 [Vortex Warriors] source FAILS the ≥10 bound AND the
    // green regular line (it is yellow) → the digivolve is illegal (a no-op).
    #[test]
    fn n9_below_ten_cannot_use_line() {
        let reg = Registry::new(vec![&CARD, &VORTEX6_LOW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-V6L"], false));
        g.players[0].hand = vec!["BT20-101".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // No legal digivolve line → the action is a no-op (no decision raised).
        assert_eq!(
            r,
            StepResult::Idle,
            "a play-cost-9 source can't use the ≥10 cost-1 line"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT20-101"),
            "the ACE stayed in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-V6L"))
        );
    }

    // ADR-0012 operation 1: the ≥10 bound reads the source's CURRENT play cost. The same
    // printed-11 source as `n9_play_cost_line_cost_one`, but an effect has taken it to 9 —
    // §2-3-5-1 makes a digivolve line a predicate over the source's INFORMATION, and EX10-033
    // Q5100 shows "play cost N or less" reading the modified number, so the line no longer
    // accepts it.
    //
    // REVERT-PROOF: swap `from.play_cost()` for `from.printed_play_cost()` in
    // `digivolve_line_ok`'s `source_play_cost` clause and this fails (the reduced source
    // digivolves anyway).
    #[test]
    fn n9_bound_reads_the_cost_the_source_has_now() {
        let reg = Registry::new(vec![&CARD, &VORTEX6, &COST_CUTTER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-V6"], false)); // printed play cost 11
        g.players[0].battle.push(inst(2, &["T-CUT"], false));
        g.players[0].hand = vec!["BT20-101".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // An effect takes the source to 9 (`Op::ModifyPlayCost`, the real path — a card file
        // cannot reach `Instance::buffs`, and should not: this exercises the shipped op).
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // The source is yellow, so the regular green line fails too → no legal line at all.
        assert_eq!(
            r,
            StepResult::Idle,
            "a source reduced to 9 no longer satisfies \"play cost 10 or higher\""
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT20-101"),
            "the ACE stayed in hand"
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 1),
            9,
            "the source really was at 9 (the fixture reduced it, not the gate)"
        );
    }

    // §15-15-5-3: a Digimon may be CHOSEN by "you may suspend 1 Digimon" and still not become
    // suspended, so the "for every 2 suspended Digimon" count is 1 and no return is offered.
    // Reverting the two-step split predicts the suspend, counts 2, and deck-bottoms one anyway.
    #[test]
    fn a_suspend_that_never_landed_does_not_count() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-101".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // already suspended
        let mut foe = inst(11, &["T-OPP"], false); // the suspend target — but it cannot suspend
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].battle.len(),
            2,
            "only 1 Digimon is really suspended, so 'for every 2' returns nothing"
        );
    }

    // [On Play]: suspend 1 Digimon (here an opp), then with 2 suspended total return 1 opp suspended to
    // the deck bottom.
    #[test]
    fn on_play_suspends_then_returns_per_two() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Zephagamon ACE played from hand (an [On Play]).
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // a digivolve source NOT needed here
        g.players[0].hand = vec!["BT20-101".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // p1 has TWO opp Digimon: one already suspended (iid 10), one unsuspended (iid 11 — suspended
        // by the effect). Total suspended after = 2 → n = 1 return.
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend gate → yes
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    // suspend pick (min 1, choose iid 11) OR the up-to-1 return pick (choose iid 10/11).
                    if options.contains(&11) && min >= 1 {
                        e.answer_choice(Answer::Iids(vec![11]))
                    } else if let Some(&first) = options.first() {
                        e.answer_choice(Answer::Iids(vec![first]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // One opponent Digimon was returned to the deck bottom (2 suspended → 1 return).
        let opp_left = c.players[1].battle.len();
        assert_eq!(
            opp_left, 1,
            "one opponent suspended Digimon returned to the deck bottom"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-OPP"),
            "the returned Digimon went to the deck"
        );
    }

    // box #0 {Hand}[Counter] ＜Blast Digivolve＞: a legal green Lv.5 source digivolves into Zephagamon
    // ACE for free during an opponent's attack (a counter window).
    #[test]
    fn counter_blast_digivolve_from_field_source() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // legal Blast source (green Lv.5)
        g.players[0].hand = vec!["BT20-101".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.timing == Some(EffectTiming::Counter) =>
                {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the suspend / unsuspend gates
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT20-101")),
            "blast-digivolved into Zephagamon ACE for free"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT20-101"),
            "left hand"
        );
    }

    // box #2 [When Digivolving]: suspend 1 Digimon, driven via a real digivolve.
    #[test]
    fn when_digivolving_suspends_one() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // the digivolve source
        g.players[0].hand = vec!["BT20-101".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // an unsuspended opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the suspend
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the opponent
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
                .map(|i| i.suspended)
                .unwrap_or(false),
            "the opponent Digimon was suspended by the re-activated digivolve box"
        );
    }

    // [All Turns][OPT]: a suspended Zephagamon ACE may unsuspend when ANY Digimon suspends (Q4415).
    #[test]
    fn unsuspends_when_any_digimon_suspends() {
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUSP",
            name: "Suspmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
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
                    run: |ctx| {
                        let t = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-101"], true)); // Zephagamon ACE suspended
        g.players[1].battle.push(inst(2, &["T-SUSP"], false));
        g.players[1].battle.push(inst(3, &["T-SUSP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "Zephagamon ACE unsuspended off an opponent's suspend (Q4415)"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_rested_suspend_target_keeps_actual_count_and_printed_return_state()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for selected in [Some(2), Some(10), None] {
            // Trusted snapshot: two rested allies, one rested and two active opposing Digimon.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(2, &["ST4-06"], true),
                state_instance(3, &["ST4-06"], true),
            ];
            game.players[1].battle = vec![
                state_instance(10, &["ST1-03"], false),
                state_instance(11, &["ST1-03"], true),
                state_instance(12, &["ST1-03"], false),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("any suspend selection")?;
            let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() else {
                return Err("any selection".into());
            };
            assert_eq!(options, &vec![2, 3, 30, 10, 11, 12]);
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    Answer::Iids(selected.into_iter().collect())
                )?,
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("printed rested return selection")?;
            assert_eq!(d.prompt.label.as_ref(), Some(&*RETURN_PICK));
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = d.kind.selection_kind()
            else {
                return Err("return selection".into());
            };
            assert_eq!(
                options,
                &if selected == Some(10) {
                    vec![10, 11]
                } else {
                    vec![11]
                }
            );
            assert_eq!((*min, *max), (0, if selected == Some(10) { 2 } else { 1 }));
            let result = state_selection_answer(&mut engine, &registry, Answer::Iids(vec![11]))?;
            if selected == Some(10) {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    engine
                        .decision()
                        .ok_or("derived active self gate")?
                        .prompt
                        .label
                        .as_ref(),
                    Some(&*UNSUSPEND_GATE)
                );
                assert_eq!(
                    state_selection_answer(&mut engine, &registry, Answer::Bool(false))?,
                    StepResult::Idle
                );
            } else {
                assert_eq!(result, StepResult::Idle);
            }
            assert_eq!(engine.committed().memory, 2);
            assert!(
                !engine.committed().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11)
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .map(|i| i.suspended),
                Some(selected == Some(10))
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 12)
                    .map(|i| i.suspended),
                Some(false)
            );
            for iid in [2, 3] {
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(true)
                );
            }
        }
        Ok(())
    }

    #[test]
    fn state_selection_active_self_can_spend_opt_without_changing_orientation()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept) in [(false, true), (true, true), (false, false)] {
            // Trusted snapshot: old Togemon attacks cause two ordinary suspend events.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(1, &[CARD.number], rested),
                state_instance(2, &["ST4-06"], false),
                state_instance(3, &["ST4-06"], false),
            ];
            game.players[1].security = vec!["ST1-03".into(); 3];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 2,
                        target: crate::AttackTargetData::Player
                    })
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine
                    .decision()
                    .ok_or("self optional activation")?
                    .prompt
                    .label
                    .as_ref(),
                Some(&*UNSUSPEND_GATE)
            );
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Bool(accept))?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .map(|i| i.suspended),
                Some(rested && !accept)
            );
            assert_eq!(
                engine
                    .committed()
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == CARD.number)
                    .map(|(_, count)| *count)
                    .sum::<u8>(),
                u8::from(accept)
            );
            let result = state_input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 3,
                    target: crate::AttackTargetData::Player,
                }),
            );
            if accept {
                assert_eq!(result, StepResult::Idle);
            } else {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    state_selection_answer(&mut engine, &registry, Answer::Bool(true))?,
                    StepResult::Idle
                );
            }
        }
        Ok(())
    }
}
