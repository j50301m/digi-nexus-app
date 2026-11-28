//! BT17-093 Tai Kamiya & Kari Kamiya（八神太一＆八神ヒカリ） — Tamer / White / play 3.
//! [Effect] [All Turns] When your breeding area is hatched in, by suspending this Tamer, gain 1 memory.
//!   [End of Your Turn] By returning this Tamer to the bottom of the deck, ＜Draw 1＞. Then, you may
//!     play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name from your hand without paying
//!     the cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q2877 — only a §6-4 HATCH triggers the `[All Turns]` box; an effect that "plays into an empty
//!     breeding space without paying the cost" is NOT a hatch and does not trigger it.
//!   Q2878 — playing a fresh copy of this card via the `[End of Your Turn]` box does NOT let the new
//!     copy use its own `[End of Your Turn]` (that timing already passed).
//!
//! - `[Security]`: play this Tamer for free.
//!
//! References: §15-7

use crate::card_query::catalog::bt17_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_093::HATCH_GATE;
use crate::decision::prompt::catalog::bt17_093::RETURN_GATE;

/// "a Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name" (alias-aware, §A7).
fn tai_or_kari_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (query::NAME_CONTAINS_1.matches(&d) || query::NAME_CONTAINS_2.matches(&d))
}

/// `[All Turns]` `When::WhenHatched`: when YOUR breeding area is hatched in, by suspending this
/// Tamer, gain 1 memory.
const ON_HATCH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Hatched { player } = ctx.event.clone() else {
            return false;
        };
        if player != ctx.controller {
            return false; // "YOUR breeding area"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7: "by suspending this Tamer" — unavailable if it is already suspended.
        if is_suspended(ctx.game, me) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HATCH_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Hatched { player: _ } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

/// `[End of Your Turn]`: by returning this Tamer to the deck bottom, ＜Draw 1＞. Then, you may play 1
/// [Tai Kamiya]/[Kari Kamiya] Tamer from hand for free.
const END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost: return THIS Tamer to the deck bottom (the gate IS the optional cost).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }],
                |ctx, _| play_one_card_from_zones_step(ctx, &[Zone::Hand], tai_or_kari_tamer),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-093",
    name: "八神太一＆八神ヒカリ",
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
                "[End of Your Turn] By returning this Tamer to the bottom of the deck, ＜Draw 1＞. Then, you may play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name from your hand without paying the cost.",
                "【自分のターン終了時】このテイマーをデッキの下に戻すことで、≪1ドロー≫。その後、自分の手札から、名称に「八神太一」/「八神ヒカリ」を含むテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方回合結束時】將此馴獸師放回卡組下面，並《1抽》。之後，從我方手牌中，1張名稱包含「八神太一」/「八神嘉兒」的馴獸師卡不需耗費消耗值即可登場。",
                "【我方的回合结束时】可将此驯兽师放回到卡组最下方，并《抽1张卡》。此后，可以从我方的手牌中，不支付费用登场1张名称中包含“八神太一”/“八神光”的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your breeding area is hatched in, by suspending this Tamer, gain 1 memory.",
                "【お互いのターン】自分の育成エリアに孵化したとき、このテイマーをレストさせることで、メモリー+1。",
                "【雙方回合】在我方育成區孵化時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当在我方的养成区中孵化时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenHatched,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_HATCH_STAGES,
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

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        dp: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static TAI_TAMER: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns] When your breeding area is hatched in → suspend this Tamer → +1 memory.
    // Drives a real §6-4 breeding-phase hatch through the public Engine: AdvancePhase out of the
    // Breeding phase raises the breeding mode pick (answer "hatch"), then the suspend gate.
    #[test]
    fn hatch_suspends_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-093"]));
        g.players[0].egg_deck = vec!["T-EGG".into()];
        g.players[0].breeding = Vec::new(); // empty → hatchable
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The breeding mode pick: choose "hatch" (mode 1 = hatch, since 0 = nothing).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the suspend gate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.memory > before, "gained 1 memory from the hatch trigger");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "this Tamer was suspended as the cost"
        );
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "the egg is in the breeding area"
        );
    }

    // REVERT-PROOF: an already-suspended Tamer can't pay the suspend cost → no memory gain.
    #[test]
    fn hatch_does_nothing_when_already_suspended() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 50;
        let mut me = inst(1, &["BT17-093"]);
        me.suspended = true;
        g.players[0].battle.push(me);
        g.players[0].egg_deck = vec!["T-EGG".into()];
        g.players[0].breeding = Vec::new();
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().memory,
            before,
            "already suspended → no memory gain"
        );
    }

    // [End of Your Turn]: return this Tamer to the deck bottom → ＜Draw 1＞ → play a [Tai Kamiya] Tamer.
    #[test]
    fn end_of_turn_returns_self_draws_and_plays_tai_tamer() {
        let reg = Registry::new(vec![&CARD, &TAI_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-093"]));
        g.players[0].hand = vec![]; // only the just-drawn Tai can be played
        g.players[0].deck = vec!["T-TAI".into(), "T-TAI".into()]; // ＜Draw 1＞ source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // hand over → [End of Your Turn]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        assert!(
            c.players[0].deck.first().map(|card| card.as_str()) == Some("BT17-093")
                || c.players[0]
                    .deck
                    .iter()
                    .any(|card| card.number() == &"BT17-093".to_string()),
            "this Tamer returned to the deck bottom"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-093")),
            "this Tamer left the battle area"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAI")),
            "a [Tai Kamiya] Tamer was played for free"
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
        g.players[0].security = vec!["BT17-093".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-093")),
            "Tai & Kari was played from security for free"
        );
    }
}
