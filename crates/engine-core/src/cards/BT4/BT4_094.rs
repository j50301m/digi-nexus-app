//! BT4-094 Tai Kamiya（八神太一） — Yellow Tamer, play cost 3.
//! Effect: [Your Turn] While you have 3 or fewer security cards, all of your Digimon get +1000 DP.
//!         [Your Turn] When an opponent's Digimon is deleted by dropping to 0 DP, you may suspend
//!           this Tamer to gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Q&A references: Q1246.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_094::SUSPEND_GATE;

/// `[Your Turn]` while ≤3 security cards: +1000 DP to all your Digimon (color-agnostic).
fn small_security_dp_condition(pctx: &PersistentCtx) -> bool {
    let sec = pctx.game.security_len(pctx.controller);
    sec <= 3
}

const ON_OPPONENT_DROPPED_TO_ZERO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        if !ctx.event.deletions().iter().any(|m| {
            m.owner != ctx.controller
                && m.cause == Cause::DpZero
                && m.facts.as_ref().is_some_and(|f| f.is_digimon)
        }) {
            return false;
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
    number: "BT4-094",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: small_security_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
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
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an opponent's Digimon is deleted by dropping to 0 DP, you may suspend this Tamer to gain 1 memory.",
                "【自分のターン】相手のデジモンがDPが0になって消滅したとき、このテイマーをレストさせることで、メモリーを+1する。",
                "【我方回合】對方的數碼寶貝DP值變成0後消滅時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当对方的数码宝贝DP变为0被消灭时，可将此驯兽师转换为休息状态，并使内存值+1",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPPONENT_DROPPED_TO_ZERO_STAGES,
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

    static MON: CardDef = CardDef {
        number: "T-MON",
        name: "コエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // a NON-yellow Digimon to prove the color-agnostic buff (Q1246)
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    fn drop_to_zero(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::ModifyDp {
                    iid: ctx.game.test_reference(iid),
                    delta: -9000,
                    duration: crate::DurationData::ThisTurn,
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static DPKILL: CardDef = CardDef {
        number: "T-DPK",
        name: "DpKill",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| drop_to_zero(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Persistent (Q1246): ≤3 security → all your Digimon +1000, regardless of colour.
    #[test]
    fn small_security_grants_plus_1000_any_color() {
        let reg = Registry::new(vec![&CARD, &MON, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT4-094"])); // Tai
        g.players[0].battle.push(stack_of(2, &["T-MON"])); // a BLUE 4000 Digimon
        g.players[0].security = vec!["T-FILL".into(); 3]; // exactly 3 → active
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "4000 + 1000 (≤3 security)"
        );
        // 4 security → off.
        g.players[0].security = vec!["T-FILL".into(); 4];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "no buff above 3 security"
        );
    }

    // effect[1] [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-ATK"]));
        g.players[0].security = vec!["BT4-094".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT4-094")),
            "Tai was played from security for free"
        );
    }

    // [Your Turn] DpZero reactor: an opponent Digimon dropped to 0 on your turn → suspend Tai, +1.
    #[test]
    fn dp_zero_lets_tai_suspend_for_memory() {
        let reg = Registry::new(vec![&CARD, &MON, &DPKILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["BT4-094"])); // Tai
        g.players[0].hand = vec!["T-DPK".into()];
        g.players[0].security = vec!["T-FILL".into(); 5]; // keep the persistent buff OUT of this test
        g.players[1].battle.push(stack_of(10, &["T-MON"])); // 4000 → -9000 drops to 0
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend Tai
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent dropped to 0"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tai suspended"
        );
        assert_eq!(c.memory, 4, "+1 memory (3 → 4)");
    }
}
