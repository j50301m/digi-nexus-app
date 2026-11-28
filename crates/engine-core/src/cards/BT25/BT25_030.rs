//! BT25-030 Elecmon（エレキモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Mammal]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By adding your top security card to the hand, gain 1 memory.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may add your top security card to the hand. Then, if
//!     you have 0 security cards, ＜Recovery +1＞.
//! Security: (none)
//! (ja) 【自分のメインフェイズ開始時】自分のセキュリティを上から1枚手札に加えることで、メモリー+1。
//!   [Inherited]【アタック時】[ターン1回]自分のセキュリティを上から1枚手札に加えられる。その後、
//!   自分のセキュリティが0枚なら、≪リカバリー+1≫。
//! Q&A: Q6297 — at 0 security the inherited effect can still be activated and performed WITHOUT
//!   adding a card; the "Then, if you have 0 security cards" condition then holds, so
//!   ＜Recovery +1＞ fires.
//!
//! - effect[0] `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`, turn-player-only by
//!   emit): §15-7-2 "by [cost], [effect]" — offered only while the cost is payable (security ≥ 1);
//!   yes/no gate → `Op::MoveToHand { zone: Security }` (top = the `Vec` tail, BT11-033 idiom;
//!   Q2070: an add-to-hand never activates the card's `[Security]` effect — only a §13 check
//!   does) → `Op::GainMemory { +1 }`. The removal broadcasts `Event::SecurityRemoved` from the
//!   op (feeds `WhenSecurityRemoved` reactors — no special-casing here).
//! - Inherited `[When Attacking][OPT]` (`When::WhenAttacking`, `ActiveAt::Inherited`): only the
//!   ADD is optional — "Then, if you have 0 security cards, ＜Recovery +1＞" is an independent
//!   step read on the POST-add stack (`Outcome::then_sequence`). The effect activates either way, so a
//!   declined add still spends the [Once Per Turn] use (§15-14-1). At 0 security (Q6297) there is
//!   nothing to add and no prompt, and the Recovery fires unconditionally
//!   (`Op::ToSecurityFromDeck`, §16-6). With ≥1
//!   security: yes/no gate → add (post-add 0 ⇒ Recovery follows); a decline leaves the stack
//!   non-zero, so nothing happens and the OPT is not burned (`Outcome::Nothing`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_030::ADD_GATE;
use crate::decision::prompt::catalog::bt25_030::MEMORY_GATE;

/// `[Start of Your Main Phase]`: by adding the top security card to the hand, gain 1 memory.
static START_OF_MAIN_PAY_SECURITY_GAIN_MEMORY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MEMORY_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }
    }),
});

/// Inherited `[When Attacking][OPT]`: optional add-top-security-to-hand; then, at 0 security,
/// the mandatory ＜Recovery +1＞.
fn inherited_add_security_then_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sec_len = ctx.game.security_len(p);
    if sec_len == 0 {
        // Q6297: nothing to add (no prompt), but the effect still performs — "Then, if you have
        // 0 security cards" holds, so ＜Recovery +1＞ fires unconditionally.
        return Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: p,
            n: 1,
        }]));
    }
    // 「加えられる」is the optional half; 「その後…」is an independent step of the same effect
    // (Q6297: at 0 security the effect activates without adding). The effect activates whether
    // or not the add is taken, so the [Once Per Turn] use is spent either way (§15-14-1).
    if !ctx.pick_yesno_prompt(&ADD_GATE)? {
        // With a card still on the stack the "0 security cards" condition cannot hold.
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![sec_len - 1],
        }],
        move |ctx, _applied| {
            // "Then, if you have 0 security cards" — §15-8-3-7: read on the stack the add left,
            // not forecast from the pre-add count (a prevented add still has a card there).
            Ok(Outcome::Sequence(if ctx.game.security_len(p) == 0 {
                vec![Op::ToSecurityFromDeck { player: p, n: 1 }] // ＜Recovery +1＞ (§16-6)
            } else {
                Vec::new()
            }))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-030",
    name: "エレキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0 (colour-free line).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By adding your top security card to the hand, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分のセキュリティを上から1枚手札に加えることで、メモリー+1。",
                "【我方主要階段開始時】從我方安全區最上面將1張卡片加入手牌，記憶體+1。",
                "【我方的主要阶段开始时】可将我方安防区最上方的1张卡牌加入手牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may add your top security card to the hand. Then, if you have 0 security cards, ＜Recovery +1＞.",
                "【アタック時】[ターン1回]自分のセキュリティを上から1枚手札に加えられる。その後、自分のセキュリティが0枚なら、≪リカバリー+1≫。",
                "【攻擊時】［每回合1次］可以從我方安全區最上面將1張卡片加入手牌。之後，若我方安全區卡片0張，《復活+1》。",
                "【攻击时】[每回合1次]可以将我方安防区最上方的1张卡牌加入手牌。此后，若我方的安防卡牌为0张，则《恢复+1》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_PAY_SECURITY_GAIN_MEMORY_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_add_security_then_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TOP, &FILL])
    }

    // [Start of Your Main Phase], paid: the top security card reaches the hand and 1 memory
    // is gained.
    #[test]
    fn start_of_main_paid_adds_security_and_gains_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-030"]));
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(MEMORY_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert_eq!(c.memory, 1, "gained 1 memory");
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the TOP card left the stack"
        );
        assert_eq!(
            c.players[0].hand.first().map(|card| card.as_str()),
            Some("T-TOP"),
            "the TOP (Vec tail) security card reached the hand"
        );
    }

    // Declined / empty security: no payment, no memory (and 0 security ⇒ no prompt at all).
    #[test]
    fn start_of_main_declined_or_unpayable_does_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-030"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 0);
        assert_eq!(
            c.players[0].security.len(),
            1,
            "declined — the stack is untouched"
        );

        // 0 security: the gate is never offered.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-030"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0);
    }

    // Inherited [When Attacking][OPT]: add the (only) security card to the hand → 0 security →
    // the mandatory ＜Recovery +1＞ places the deck top face down on security.
    #[test]
    fn inherited_add_last_security_then_recovery_refills() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-030", "T-TOP"])); // Elecmon buried under TOP
        g.players[0].security = vec![SecCard::down("T-TOP".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(ADD_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-TOP"),
            "the security card reached the hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "went to 0 → ＜Recovery +1＞ placed 1 back"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.faceup),
            "the recovered card lies face down"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the recovery came from the deck top"
        );
    }

    // Q6297: at 0 security the inherited effect still performs — no add (no prompt), and the
    // "Then, if you have 0 security cards" condition holds → ＜Recovery +1＞ fires.
    #[test]
    fn inherited_at_zero_security_recovery_fires_without_add() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-030", "T-TOP"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "0 security → no add prompt, the Recovery is mandatory"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1＞ fired from 0 (Q6297)"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "nothing was added to the hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the recovery came from the deck top"
        );
    }

    // With 2+ security the add does NOT hit 0 → no Recovery follows.
    #[test]
    fn inherited_add_with_two_security_has_no_recovery() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-030", "T-TOP"]));
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "1 left — no Recovery at non-zero"
        );
        assert_eq!(c.players[0].deck.len(), 3, "the deck is untouched");
    }

    // Declining the optional add with a card still on the stack: the effect activated all the
    // same (§15-14-1), so the [Once Per Turn] use is spent and a second attack asks nothing.
    #[test]
    fn inherited_declined_add_still_spends_the_once_per_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-030", "T-TOP"]));
        g.players[0].security = vec![SecCard::down("T-TOP".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(ADD_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "nothing added, nothing recovered"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(
            c.used_counts()
                .iter()
                .filter(|((_, card, _), _)| card == "BT25-030")
                .map(|(_, n)| *n)
                .sum::<u8>(),
            1,
            "the [Once Per Turn] use was spent by the activation"
        );
        // Unsuspend and attack again this turn: no second offer.
        let mut e2 = Engine::new(
            {
                let mut g = c.clone();
                if let Some(i) = g.players[0].battle.iter_mut().find(|i| i.iid == 1) {
                    i.suspended = false;
                }
                g
            },
            &reg,
        );
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "the use is spent: no add prompt on the second attack"
        );
    }
}
