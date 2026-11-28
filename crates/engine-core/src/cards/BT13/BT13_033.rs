//! BT13-033 MirageGaogamon: Burst Mode（ミラージュガオガモン：バーストモード） — Digimon / Blue / Lv.7 / DP 15000 / play 15 /
//!   digivolve Blue 5 from Lv.6 / Mega / Data
//! Traits: Beast Knight
//! [Special Digivolution Condition]
//!   [Burst Digivolve] 0 from [MirageGaogamon] by returning 1 [Thomas H. Norstein] to hand
//!   At the end of the burst digivolution turn, trash this Digimon's top card
//! [Effect]
//!   [When Digivolving] Return 1 of your opponent's Digimon to the hand. Then, gain 1 memory for
//!     every 4 cards in your opponent's hand.
//!   [When Attacking] If your opponent has 9 or more cards in their hand, by choosing cards in your
//!     opponent's hand without looking and returning them to the bottom of the deck so that 8 remain,
//!     unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2284 the Burst return-cost can only return YOUR OWN Tamer [Thomas H. Norstein]. Q2285 the CONTROLLER (the
//!   effect's activator) chooses which opponent hand cards return + their order. Q2286 the chooser
//!   selects WITHOUT looking (the faces never reach the chooser); the owner may look before they hit
//!   the deck bottom.
//!
//! References: §15-7-2, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_033::ATTACK_GATE;
use crate::decision::prompt::catalog::bt13_033::RETURN_PICK;

/// [When Digivolving]: return 1 opp Digimon to hand, then gain 1 memory per 4 cards in opp hand.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "Return 1 of your opponent's Digimon to the hand." (a labeled mandatory pick; no candidate skips it)
    let targets = ctx.all_digimons(Filter::opponent_digimon());
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::ReturnToHand { iid: t });
    }
    if ops.is_empty() {
        return memory_per_four_opponent_hand(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        memory_per_four_opponent_hand(ctx)
    }))
}

/// "Then, gain 1 memory for every 4 cards in your opponent's hand." — counted on the hand the
/// return left, so a card that really went back is in it and one that never moved is not.
fn memory_per_four_opponent_hand(ctx: &Ctx) -> RunResult {
    let gain = (ctx.game.hand_len(1 - ctx.controller) / 4) as i32;
    if gain == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: gain,
    }]))
}

/// [When Attacking]: if opp hand ≥ 9, blind-return opp hand to the deck bottom until 8 remain, then
/// unsuspend this Digimon (the §15-7 cost-then-benefit). GG2.
static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ATTACK_GATE),
    payment: CostPlan::One(CostPart::ReturnOpponentHandToLimit { keep: 8 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT13-033",
    name: "ミラージュガオガモン：バーストモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(6),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    burst: Some(BurstReq {
        from_name: "ミラージュガオガモン",
        return_tamer: "トーマ・H・ノルシュタイン",
        cost: 0,
    }),
    traits: &[crate::TypeTrait::BEAST_KNIGHT],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] Return 1 of your opponent's Digimon to the hand. Then, gain 1 memory for every 4 cards in your opponent's hand.",
                "【進化時】相手のデジモン1体を手札に戻す。その後、相手の手札4枚ごとに、メモリー+1。",
                "【進化時】將對方1隻數碼寶貝放回手牌。之後，對方每有4張手牌，記憶體+1。",
                "【进化时】将对方的1只数码宝贝放回到其手牌中。此后，对方每持有4张手牌，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If your opponent has 9 or more cards in their hand, by choosing cards in your opponent's hand without looking and returning them to the bottom of the deck so that 8 remain, unsuspend this Digimon.",
                "【アタック時】相手の手札が9枚以上なら、相手の手札を8枚になるように見ないで選びデッキの下に戻すことで、このデジモンをアクティブにする。",
                "【攻擊時】若對方手牌9張以上時，不查看手牌選擇多餘的手牌放回卡組下面使對手的手牌剩下8張，並將此數碼寶貝置為活動狀態。",
                "【攻击时】若对方持有9张或更多手牌，则可不查看来选择对方手牌放回其卡组最下方直到对方持有的手牌变为8张，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HC: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g
    }

    /// Drive to Idle, answering every yes/no with `gate` and everything else with the default.
    fn settle(e: &mut Engine, mut r: StepResult, gate: bool) {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(e, Answer::Bool(gate))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(e, Answer::Iids(vec![])),
            };
        }
    }

    // [When Attacking] (GG2): opp hand 10 ≥ 9 → blind-return down to 8 (2 returned) + unsuspend self.
    #[test]
    fn when_attacking_blind_returns_to_eight_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &OPP, &HC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-033"], false)); // unsuspended attacker
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended defender to attack
        g.players[1].hand = vec!["T-HC".into(); 10]; // 10 ≥ 9
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        settle(&mut e, r, true);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost took effect — no §15-7-2 line"
        );
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 8, "opp hand reduced to 8");
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 2,
            "2 cards went to the opp deck bottom"
        );
        // The attacker suspended on declaration, then the box re-unsuspended it.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "MirageGaogamon unsuspended itself"
        );
    }

    // [When Attacking]: opp hand 8 (< 9) → no return, no unsuspend (the gate fails).
    #[test]
    fn when_attacking_below_nine_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &HC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-033"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].hand = vec!["T-HC".into(); 8]; // 8 < 9
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        settle(&mut e, r, true);
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 8, "opp hand unchanged (< 9)");
    }

    // §15-7-4: declining the [When Attacking] gate returns nothing and leaves the attacker suspended.
    #[test]
    fn declining_the_attack_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &HC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-033"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].hand = vec!["T-HC".into(); 10];
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        settle(&mut e, r, false);
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 10, "no card was returned");
        assert_eq!(c.players[1].deck.len(), opp_deck_before, "deck untouched");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_none_or(|i| i.suspended),
            "the attacker stayed suspended (no benefit without the cost)"
        );
    }

    // §15-7-2: the blind return is the COST — it must not share an `Ops` batch with the unsuspend,
    // or a barred return would still unsuspend.
    #[test]
    fn the_blind_return_is_the_cost_and_the_unsuspend_is_the_benefit() {
        let reg = Registry::new(vec![&CARD, &OPP, &HC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-033"], true));
        g.players[1].hand = vec!["T-HC".into(); 10];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT13-033".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("the blind return is a §15-7 cost, not part of an `Ops` batch");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::BlindReturnOpponentHandToDeckBottom {
                    chooser: 0,
                    keep: 8
                }]
            ),
            "only the return is the cost: {cost:?}"
        );
    }

    // [When Digivolving]: return 1 opp Digimon to hand, then gain memory per 4 cards in opp hand.
    #[test]
    fn when_digivolving_returns_and_gains_memory() {
        static SRC: CardDef = CardDef {
            number: "T-SRC",
            name: "ミラージュガオガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &HC]);
        let mut g = base();
        g.memory = 5; // the printed digivolve cost is 5 (blue circle, Lv.6, 5) → 5 − 5 = 0
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // the Lv.6 source
        g.players[0].hand = vec!["BT13-033".into()];
        g.players[0].deck = vec!["T-HC".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opp Digimon to return
        g.players[1].hand = vec!["T-HC".into(); 7]; // 7 + 1 returned = 8 → 2 memory (the "then" timing)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Digimon returned to hand"
        );
        // 5 (start) − 5 (printed digivolve cost) + 2 (gain: 8 cards / 4) = 2.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "gained 1 memory per 4 cards (8 → +2)"
        );
    }
}
