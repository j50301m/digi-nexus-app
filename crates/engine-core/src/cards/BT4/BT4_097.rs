//! BT4-097 Kari Kamiya（八神ヒカリ） — Purple Tamer, play cost 3.
//! Effect: [All Turns] When a card is removed from your security stack, you may suspend this Tamer
//!           to gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[1] `[Security]`: play this card for free.
//!
//! References: Q1248, Q1253, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_097::SUSPEND_GATE;

const ON_OWN_SECURITY_REMOVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        if !players.contains(&ctx.controller) {
            return false; // "removed from YOUR security stack"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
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
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT4-097",
    name: "八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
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
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When a card is removed from your security stack, you may suspend this Tamer to gain 1 memory.",
                "【お互いのターン】自分のセキュリティが減ったとき、このテイマーをレストさせることで、メモリーを+1する。",
                "【雙方回合】我方安全區卡片減少時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当我方的安防卡牌减少时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OWN_SECURITY_REMOVED_STAGES,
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

    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: on the OPPONENT's turn, their attack checks (removes) one of YOUR security cards
    // → Kari offers the suspend gate; yes gains 1 memory.
    #[test]
    fn own_security_removed_lets_kari_suspend_for_memory() {
        let reg = Registry::new(vec![&CARD, &ATK, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they attack into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -2; // 2 on p1's side
        g.players[0].battle.push(stack_of(1, &["BT4-097"])); // p0's Kari
        g.players[0].security = vec!["T-SEC".into()]; // p0's security (gets checked)
        g.players[1].battle.push(stack_of(10, &["T-ATK"])); // p1's attacker
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                e.answer_choice(Answer::Bool(true)) // suspend Kari for +1
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Kari suspended"
        );
        assert_eq!(crate::memory_from(c, 0) - before, 1, "+1 memory");
    }

    // effect[1] [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-ATK"]));
        g.players[0].security = vec!["BT4-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT4-097")),
            "Kari was played from security for free"
        );
    }

    // Negative: when the OPPONENT's security is removed, Kari (p0's) does not react.
    #[test]
    fn opponent_security_removed_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &ATK, &SEC]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — p0 attacks into p1's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT4-097"])); // p0's Kari
        g.players[0].battle.push(stack_of(2, &["T-ATK"])); // p0's attacker
        g.players[1].security = vec!["T-SEC".into()]; // p1's security
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "opponent security removal does not trigger Kari");
    }
}
