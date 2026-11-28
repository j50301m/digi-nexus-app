//! BT8-090 Kari Kamiya（八神ヒカリ） — Yellow Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [Your Turn] When a card is added to your security stack, you may suspend this Tamer to
//!         gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership. THREE boxes:
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_090::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_CARD_ADDED_TO_SECURITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [Your Turn]: only on the controller's own turn.
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        // "added to YOUR security stack": the event's `player` must be the controller.
        let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended Tamer (or one under a "can't suspend" lock) can't pay.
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
    number: "BT8-090",
    name: "八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[Your Turn] When a card is added to your security stack, you may suspend this Tamer to gain 1 memory.",
                "【自分のターン】自分のセキュリティが増えたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方安全區卡片增加時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方的安防卡牌增加时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
            When::CardAddedToSecurity,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_CARD_ADDED_TO_SECURITY_STAGES,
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

    // A yellow Option whose [Main] does ＜Recovery 1＞ (top of deck → security top) — the canary that
    // adds a card to the controller's security stack, firing the M2 trigger.
    static RECOVERY_OPT: CardDef = CardDef {
        number: "T-REC",
        name: "Recmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A yellow Digimon to satisfy the §4-22 colour requirement of the Option.
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: 1 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three_when_low() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1; // ≤ 2
        g.players[0].battle.push(on_field(1, "BT8-090"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }

    // [Start of Your Turn]: with 3 memory the set does NOT fire (only "2 or less").
    #[test]
    fn start_of_turn_no_set_when_memory_above_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "BT8-090"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "unchanged (already > 2)");
    }

    // [Your Turn] M2: using the ＜Recovery 1＞ Option adds a card to p0's security → Kari offers the
    // suspend gate; yes suspends Kari and gains 1 memory. Net memory: 5 − 1 (Option) + 1 (Kari) = 5.
    #[test]
    fn card_added_to_security_lets_kari_suspend_for_memory() {
        let reg = Registry::new(vec![&CARD, &RECOVERY_OPT, &YEL]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT8-090")); // Kari (unsuspended)
        g.players[0].battle.push(on_field(2, "T-YEL")); // §4-22 colour source
        g.players[0].hand = vec!["T-REC".into()];
        g.players[0].deck = vec!["T-YEL".into(); 2]; // ＜Recovery＞ source
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
                e.answer_choice(Answer::Bool(true))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(
            saw_gate,
            "Kari offered the suspend gate when a card was added to security"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery 1＞ added a card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Kari suspended"
        );
        assert_eq!(c.memory, 5, "−1 (Option) +1 (Kari) = net 5");
    }

    // [Your Turn] M2 negative: an already-suspended Kari can't pay the suspend cost (no gate, no gain).
    #[test]
    fn suspended_kari_cannot_pay() {
        let reg = Registry::new(vec![&CARD, &RECOVERY_OPT, &YEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        let mut kari = on_field(1, "BT8-090");
        kari.suspended = true; // already suspended ⇒ fail-closed
        g.players[0].battle.push(kari);
        g.players[0].battle.push(on_field(2, "T-YEL"));
        g.players[0].hand = vec!["T-REC".into()];
        g.players[0].deck = vec!["T-YEL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "a suspended Kari is never offered the gate");
        assert_eq!(
            e.committed().memory,
            4,
            "only the Option's −1 (no Kari gain)"
        );
    }

    // [Your Turn] M2 scope: when the OPPONENT (p1) adds to THEIR OWN security on THEIR turn, Kari
    // (p0) must not fire — both guards reject: it isn't p0's turn (`game.turn != controller`) AND the
    // event's `player` (1) ≠ Kari's controller (0). Driven through the engine so `pending` is drained.
    #[test]
    fn opponent_security_add_does_not_trigger_kari() {
        let reg = Registry::new(vec![&CARD, &RECOVERY_OPT, &YEL]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // deep on p1's side so p1 can act
        g.players[0].battle.push(on_field(1, "BT8-090")); // Kari belongs to p0
        g.players[1].battle.push(on_field(2, "T-YEL")); // p1's §4-22 colour source
        g.players[1].hand = vec!["T-REC".into()];
        g.players[1].deck = vec!["T-YEL".into(); 2]; // ＜Recovery＞ source for p1
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "Kari is not offered the gate for an opponent-side security add"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Kari (p0) did not suspend"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's stack did grow"
        );
    }

    // box #2 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &YEL]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-YEL")); // attacker
        g.players[0].security = vec!["BT8-090".into()];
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
                .any(|i| i.stack() == vec!["BT8-090".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }
}
