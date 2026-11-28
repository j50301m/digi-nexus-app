//! BT10-090 Zenjiro Tsurugi（剣ゼンジロウ） — Green Tamer, play cost 3, [Xros Heart].
//! Effect:
//!   [On Play] You may play [Ballistamon] from your hand or from under one of your Tamers without
//!     paying its memory cost.
//!   [Your Turn] When you play a Digimon with [Xros Heart] in its traits, by suspending this Tamer,
//!     gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q2022, §15-7.

use crate::card_query::catalog::bt10_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_090::BALLISTA_GATE;
use crate::decision::prompt::catalog::bt10_090::BALLISTA_PICK;
use crate::decision::prompt::catalog::bt10_090::MEMORY_GATE;

/// "1 [Ballistamon]" — name-CONTAINS (alias-aware) Digimon.
fn ballistamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    gated_free_play_from_hand_or_under_tamer(ctx, ballistamon, &BALLISTA_GATE, &BALLISTA_PICK)
}

fn when_you_play_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| crate::card_query::catalog::bt10_090::TRAIT_EXACT_1.matches(&d))
        {
            return false;
        }
        true
    })
}

const WHEN_YOU_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, me) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MEMORY_GATE),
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
    number: "BT10-090",
    name: "剣ゼンジロウ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::XROS_HEART],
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play [Ballistamon] from your hand or from under one of your Tamers without paying its memory cost.",
                "【登場時】自分の手札か自分のテイマーの下から、「バリスタモン」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中或我方馴獸師下面，1張「弩機獸」不需耗費消耗值即可登場。",
                "【登场时】可以从我方手牌中或我方驯兽师的下方，不支付费用登场1张“弩炮兽”。",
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
                "[Your Turn] When you play a Digimon with [Xros Heart] in its traits, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】特徴に「クロスハート」を持つ自分のデジモンが登場したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】使我方1張持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方拥有“Xros Heart”特征的数码宝贝登场时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_you_play_trigger)),
                stages: &WHEN_YOU_PLAY_STAGES,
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

    static BALLISTA: CardDef = CardDef {
        number: "T-BALL",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        inst_stack(iid, &[card])
    }

    fn inst_stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // M9c: the [On Play] free-play source may be a [Ballistamon] stored UNDER one of your Tamers.
    #[test]
    fn on_play_plays_ballistamon_from_under_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BALLISTA, &TAMER]);
        let mut g = game();
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst_stack(1, &["T-BALL", "T-TAM"])); // Ballistamon under a Tamer
        g.players[0].hand = vec!["BT10-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack() == vec!["T-BALL".to_string()]),
            "Ballistamon played from under the Tamer for free"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TAM".to_string()],
            "stored Ballistamon removed from under the Tamer"
        );
    }

    #[test]
    fn on_play_plays_ballistamon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &BALLISTA]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-090".into(), "T-BALL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BALL")),
            "Ballistamon played from hand for free"
        );
    }

    #[test]
    fn playing_xros_heart_suspends_tamer_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &XH]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-090"));
        g.players[0].hand = vec!["T-XH".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Zenjiro suspended (cost)"
        );
        // played a cost-0 Xros Heart Digimon, then +1 memory from the box → net +1.
        assert_eq!(crate::memory_from(c, 0) - before, 1, "gained 1 memory");
    }

    #[test]
    fn security_plays_zenjiro_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT10-090".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-090")),
            "Zenjiro played from security for free"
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
    fn a_suspend_locked_zenjiro_gains_no_memory_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &XH]);
        let mut g = game();
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT10-090")));
        g.players[0].hand = vec!["T-XH".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
                .expect("Zenjiro")
                .suspended
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            0,
            "no memory for an unpaid cost"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT10-090")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
