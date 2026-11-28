//! BT3-096 Mimi Tachikawa（太刀川ミミ） — Purple Tamer, play cost 2.
//! Effect: [All Turns] When a player uses an Option card, you may suspend this Tamer to gain 1
//!           memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_096::SUSPEND_GATE;

const WHEN_OPTION_USED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // "When a player uses an Option card" — EITHER player (no scope on the event's `player`).
        let Event::OptionUsed { .. } = &ctx.event else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7: the "by suspending this Tamer" cost is unavailable if it is already suspended.
        if is_suspended(ctx.game, me) {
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
    number: "BT3-096",
    name: "太刀川ミミ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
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
                "[All Turns] When a player uses an Option card, you may suspend this Tamer to gain 1 memory.",
                "【お互いのターン】自分か相手がオプションカードを使用したとき、このテイマーをレストさせることで、メモリーを+1する。",
                "【雙方回合】我方或對方使用行動卡時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当我方或对方使用选项卡牌时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenOptionUsed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_OPTION_USED_STAGES,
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

    // A purple Option whose [Main] draws 1 — the trigger source (and §4-22 colour for the user).
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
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
    // A purple Digimon — a §4-22 colour source for the opponent's use.
    static PSRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // YOUR Option use offers the gate; paying it suspends Mimi and gains 1 memory.
    #[test]
    fn your_option_use_suspends_mimi_for_memory() {
        let reg = Registry::new(vec![&CARD, &OPT, &PSRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, "BT3-096")); // Mimi
        g.players[0].battle.push(on_field(2, "T-PSRC")); // colour source
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[0].deck = vec!["T-PSRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Pay the cost.
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
                r = e.answer_choice(Answer::Bool(true));
            } else {
                r = e.answer_choice(Answer::Bool(false));
            }
        }
        assert!(saw_gate, "the suspend gate was offered");
        let c = e.committed();
        // memory: 3 − 1 (Option) + 1 (Mimi) + draw 1 (no memory) = 3.
        assert_eq!(c.memory, 3, "−1 use +1 Mimi");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Mimi suspended"
        );
    }

    // The OPPONENT's Option use ALSO offers the gate ("a player uses an Option card").
    #[test]
    fn opponent_option_use_also_offers_the_gate() {
        let reg = Registry::new(vec![&CARD, &OPT, &PSRC]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 uses an Option
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // on p1's side
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, "BT3-096")); // Mimi (p0)
        g.players[1].battle.push(on_field(2, "T-PSRC")); // p1 colour source
        g.players[1].hand = vec!["T-OPT".into()];
        g.players[1].deck = vec!["T-PSRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
                assert_eq!(
                    d.chooser, 0,
                    "Mimi's controller (p0) decides whether to pay"
                );
                r = e.answer_choice(Answer::Bool(true));
            } else {
                r = e.answer_choice(Answer::Bool(false));
            }
        }
        assert!(saw_gate, "the gate fires on the opponent's Option use too");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Mimi suspended"
        );
    }

    // [Security]: a checked Mimi is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PSRC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-PSRC")); // attacker
        g.players[0].security = vec!["BT3-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT3-096".to_string()]),
            "Mimi entered the field as a Tamer from security"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so no memory is gained.
    #[test]
    fn a_suspend_locked_mimi_gains_no_memory_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &OPT, &PSRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT3-096")));
        g.players[0].battle.push(on_field(2, "T-PSRC"));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[0].deck = vec!["T-PSRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, 2, "-1 for the Option, nothing back from Mimi");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Mimi")
                .suspended
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT3-096")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
