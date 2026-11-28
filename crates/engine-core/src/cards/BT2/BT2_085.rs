//! BT2-085 Joe Kido（城戸丈） — Blue Tamer, play cost 3.
//! Effect: [Your Turn] When one of your opponent's digivolution cards is trashed, you may
//!         suspend this Tamer to gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7-2, §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_085::SUSPEND_GATE;

// [Your Turn] When one of your OPPONENT's digivolution cards is trashed, you may suspend this
// Tamer to gain 1 memory.
const OPPONENT_DIGIVOLUTION_TRASHED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
            return false;
        };
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        // "your OPPONENT's digivolution cards": the trashed cards were the opponent's.
        if !hosts
            .iter()
            .any(|(_, facts)| facts.owner == 1 - ctx.controller)
        {
            return false;
        }
        let Some(tamer) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended Tamer (or one under a "can't suspend" lock) can't
        // pay the suspend cost → don't offer it.
        if is_suspended(ctx.game, &tamer) || ctx.restricted(&tamer, Restriction::Suspend) {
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
    number: "BT2-085",
    name: "城戸丈",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Your Turn] When one of your opponent's digivolution cards is trashed, you may suspend this Tamer to gain 1 memory.",
                "【自分のターン】相手のデジモンの進化元を破棄したとき、このテイマーをレストさせることで、メモリーを+1する。",
                "【我方回合】廢除對方數碼寶貝的進化元時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当对方数码宝贝的进化源被丢弃时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::DigivolutionCardTrashed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPPONENT_DIGIVOLUTION_TRASHED_STAGES,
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

    // A Lv.5 Digimon with a digivolution card under it; bouncing it trashes that card.
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A no-color Option that returns 1 of the opponent's Digimon to hand (an effect bounce).
    fn bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashBottomDigivolution {
                iid: ctx.game.test_reference(t),
                count: Declared::Fixed(1),
            },
        ]))
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TOP5, &UNDER, &BOUNCER])
    }

    // N2: on p0's turn, p0 directly trashes p1's bottom digivolution card → Joe Kido's
    // reactor fires; suspending Joe gains 1 memory.
    #[test]
    fn gains_memory_when_opponent_digivolution_card_trashed() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // p0's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-085"])); // Joe Kido
        g.players[0].hand = vec!["T-BNC".into()];
        // p1's Digimon with a digivolution card under it (bouncing it trashes that under-card).
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-TOP5"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Bounce p1's Digimon (iid 10).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Joe Kido's "suspend to gain 1 memory?" → yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Trash effect cost 0; +1 from Joe Kido → memory 6.
        assert_eq!(c.memory, 6, "+1 memory from Joe Kido's reactor");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Joe Kido was suspended as the cost"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UNDER"),
            "the digivolution card was trashed"
        );
    }

    // effect[1] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-TOP5"]));
        g.players[0].security = vec!["BT2-085".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-085")),
            "the Tamer played from security for free"
        );
    }

    // N2 negative: when it is YOUR OWN digivolution card that is trashed, Joe Kido does NOT react.
    #[test]
    fn does_not_react_to_own_digivolution_card_trash() {
        // A self-bouncing Option so the trashed under-card is p0's OWN digivolution card.
        let reg = Registry::new(vec![&CARD, &TOP5, &UNDER, &SELF_BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-085"]));
        g.players[0].hand = vec!["T-SBN".into()];
        g.players[0].battle.push(inst(10, &["T-UNDER", "T-TOP5"])); // p0's own stack
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // No reactor (own card trashed) → memory unchanged, Joe unsuspended.
        assert_eq!(c.memory, 5, "own digivolution card trash → no memory gain");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
    }

    // A no-color Option that returns 1 of YOUR OWN Digimon to hand (for the negative test).
    fn self_bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashBottomDigivolution {
                iid: ctx.game.test_reference(t),
                count: Declared::Fixed(1),
            },
        ]))
    }
    static SELF_BOUNCER: CardDef = CardDef {
        number: "T-SBN",
        name: "SelfBouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| self_bounce(ctx),
        })],
        ..CardDef::EMPTY
    };
}
