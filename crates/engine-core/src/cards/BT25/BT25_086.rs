//! BT25-086 Dan Yuki（結城ダン） — Tamer / Red / play cost 3 / [ADAMAS]·[TS] / R.
//! [Effect]
//!   [Start of Your Main Phase] If you have 4 or less memory, gain 1 memory.
//!   [End of Your Turn] By suspending this Tamer, 1 of your [TS] trait Digimon gets +1000 DP
//!     for the turn for each memory your opponent has. After, that Digimon may attack.
//! [Security] Play this card without paying the cost.
//! (ja) 【自分のメインフェイズ開始時】メモリーが4以下なら、メモリー+1。
//!   【自分のターン終了時】このテイマーをレストさせることで、ターン終了まで、特徴「TS」を持つ
//!   自分のデジモン1体を相手側のメモリー1ごとに、DP+1000。さらに、そのデジモンでアタックできる。
//!   【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! References: Q6405, Q6406, Q6407, Q6408, §15-7, §15-7-5, §16-16, §7-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_086::DP_TARGET;
use crate::decision::prompt::catalog::bt25_086::SUSPEND_GATE;

/// `[Start of Your Main Phase]`: if you have 4 or less memory, gain 1 memory (Q6405 — read
/// from the controller's view).
fn start_of_main_gain(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[End of Your Turn]`: by suspending this Tamer, 1 of your [TS] trait Digimon gets +1000 DP
/// for the turn for each memory your opponent has; after, that Digimon may attack.
const END_OF_TURN_BOOST_AND_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended / suspend-restricted Tamer can't pay.
        // §15-7-5 (ruling 99): whether any [TS] Digimon is there to receive the boost is the
        // benefit's own business — the pool is read after the cost, and never withholds the offer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let ts_filter = Filter::your_digimon()
                .with_trait(&crate::card_query::catalog::bt25_086::TRAIT_EXACT_1);

            let Some(target) = ctx.pick_digimon_prompt(ts_filter, false, &DP_TARGET)? else {
                return Ok(Outcome::Nothing);
            };
            let mut ops: Vec<Op> = Vec::new();
            // "for each memory your opponent has" — the opponent's own view (Q6406), floored at 0.
            let opp_memory = ctx.memory_for(ctx.controller ^ 1).max(0);
            if opp_memory > 0 {
                ops.push(Op::ModifyDp {
                    iid: target.clone(),
                    delta: 1000 * opp_memory,
                    duration: Duration::ThisTurn, // "for the turn"
                });
            }
            // "After, that Digimon may attack." — optional, player-or-Digimon, sickness binds.
            // Q6408: a 2nd copy's grant resolving mid-attack is engine-gated to a no-op.
            ops.push(Op::EndOfTurnAttack {
                attacker: target,
                suspend: true,
            });
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-086",
    name: "結城ダン",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "【セキュリティ】このカードをコストを支払わず登場させる。",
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
                "[End of Your Turn] By suspending this Tamer, 1 of your [TS] trait Digimon gets +1000 DP for the turn for each memory your opponent has. After, that Digimon may attack.",
                "【自分のターン終了時】このテイマーをレストさせることで、ターン終了まで、特徴「TS」を持つ自分のデジモン1体を相手側のメモリー1ごとに、DP+1000。さらに、そのデジモンでアタックできる。",
                "【我方回合結束時】使此馴獸師休息，在回合結束前，對方的記憶體每有1，我方1隻擁有「TS」特徵的數碼寶貝的DP值+1000。而且，可以使用該數碼寶貝進行攻擊。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，并选择我方1只拥有“TS”特征的数码宝贝，直到回合结束为止，对方的内存值每有1点，被选中的数码宝贝DP+1000。接着，可以用该数码宝贝进行攻击。",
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
                run: |ctx| start_of_main_gain(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_BOOST_AND_ATTACK_STAGES,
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

    // A [TS] Digimon at 3000 DP — the boost target / attacker.
    static TSDIG: CardDef = CardDef {
        number: "T-TSD",
        name: "TSdigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A 5000 DP security Digimon: 3000 loses to it, 3000 + 3000 wins — the buff's canary.
    static SEC5: CardDef = CardDef {
        number: "T-SEC5",
        name: "Sec5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TSDIG, &SEC5, &FILL])
    }

    // [End of Your Turn]: passing sets memory to −3 (opponent view: 3) → the picked [TS]
    // Digimon gets +3000 DP (3000 → 6000) and its granted attack beats a 5000 DP security
    // Digimon — the buff is proven end-to-end by the battle result.
    #[test]
    fn end_of_turn_boost_wins_the_security_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-086"], false));
        g.players[0].battle.push(inst(2, &["T-TSD"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC5".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3]; // the handover rule draw needs a deck
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&SUSPEND_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&DP_TARGET) =>
                {
                    assert_eq!(options, vec![2]);
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                // The EndOfTurnAttack target offer — attack the player.
                DecisionKind::ChooseMode { labels, .. } => {
                    let idx = labels.iter().position(|l| l.en == "player").unwrap_or(0);
                    e.answer_choice(Answer::Number(idx as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Dan Yuki suspended as the cost"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "6000 DP (3000 + 3×1000) survived the 5000 DP security Digimon"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the granted end-of-turn attack checked security"
        );
    }

    // D6 (Q6408): TWO copies both trigger at turn end — the 1st grant attacks; the 2nd
    // resolves MID-ATTACK (before the counter timing — its cost/boost half still applies)
    // but its attack declaration is a no-op: exactly ONE target offer, exactly ONE security
    // check. The 2nd copy boosts a DIFFERENT (still unsuspended) [TS] Digimon, so ONLY the
    // in-flight gate stops its attack. Revert-proof: without the gate the 2nd grant nests a
    // second attack (a second target offer + a second security check).
    #[test]
    fn second_copys_grant_cannot_declare_mid_attack() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-086"], false));
        g.players[0].battle.push(inst(3, &["BT25-086"], false));
        g.players[0].battle.push(inst(2, &["T-TSD"], false));
        g.players[0].battle.push(inst(4, &["T-TSD"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![
            SecCard::down("T-SEC5".into()),
            SecCard::down("T-SEC5".into()),
        ];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut target_offers = 0;
        let mut dp_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // 1st copy boosts iid 2 (which attacks); the 2nd boosts the still-unsuspended
                // iid 4 — the ONLY thing stopping its attack is the D6 in-flight gate.
                DecisionKind::ChooseDigimon { .. } => {
                    dp_picks += 1;
                    e.answer_choice(Answer::Iids(vec![if dp_picks == 1 { 2 } else { 4 }]))
                }
                DecisionKind::ChooseMode { labels, .. } => {
                    target_offers += 1;
                    let idx = labels.iter().position(|l| l.en == "player").unwrap_or(0);
                    e.answer_choice(Answer::Number(idx as i32))
                }
                // Picker (two BT25-086 instances): default queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            target_offers, 1,
            "Q6408: the 2nd grant may resolve but can't DECLARE — no second target offer"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "exactly ONE security check — one attack total"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .is_some_and(|i| i.suspended),
            "the 2nd copy still paid (its DP boost half resolved)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .is_some_and(|i| !i.suspended),
            "the 2nd boosted Digimon never declared (still unsuspended)"
        );
    }

    // §15-7-4/-5 (ruling 99): with NO [TS] Digimon to boost the gate is still offered, and
    // answering yes really suspends Dan Yuki (the payload simply finds nobody).
    #[test]
    fn the_suspend_gate_is_offered_without_a_ts_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-086"], false));
        g.players[0].battle.push(inst(2, &["T-FILL"], false)); // not [TS]
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC5".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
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
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate was offered with no [TS] Digimon");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert_eq!(c.players[1].security.len(), 1, "no attack was granted");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Q6407 / §15-7-2: a suspended Dan can't pay — no question at turn end, no attack.
    #[test]
    fn suspended_dan_offers_nothing_at_turn_end() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-086"], true));
        g.players[0].battle.push(inst(2, &["T-TSD"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC5".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle, "no decision offered");
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "no attack happened");
    }

    // [Start of Your Main Phase]: at 4 or less memory, gain 1 (Q6405); the gain is Tamer-
    // sourced (G1-exempt is engine-side — nothing observable here beyond the +1).
    #[test]
    fn start_of_main_gains_1_at_4_or_less() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-086"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 5, "4 ≤ 4 → gained 1");
    }

    // The 5-memory edge: above the printed threshold, no gain.
    #[test]
    fn start_of_main_no_gain_above_4() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-086"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 5, "5 > 4 → no gain");
    }

    // [Security]: the Tamer is played for free on a check.
    #[test]
    fn security_plays_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-FILL"], false));
        g.players[0].security = vec![SecCard::down("BT25-086".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-086")),
            "Dan Yuki entered play for free from security"
        );
    }
}
