//! BT25-090 Tomoro Tenma（天馬トモロウ） — Tamer / Green / play cost 4 / [Glowing Dawn]·[BEATBREAK] / R.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When any Digimon suspend, by suspending this Tamer, you may place the top 2
//!     cards of your deck face down under this Tamer.
//!   [Your Turn] [Once Per Turn] When you would use [Glowing Dawn] trait Option cards, by
//!     trashing the bottom face-down card from under any of your Tamers, reduce the cost by 1.
//! [Security] Play this card without paying the cost.
//! (ja) 【自分のターン開始時】メモリーが2以下なら、3にする。
//!   【お互いのターン】デジモンがレストしたとき、このテイマーをレストさせることで、自分の
//!   デッキの上から2枚をこのテイマーの下に裏向きで置ける。
//!   【自分のターン】[ターン1回]自分が特徴「グローイングドーン」を持つオプションカードを使用する
//!   とき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-1。
//!   【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! References: Q6255, Q6424-Q6428, Q6428, Q6429, §1-3-9, §1-3-2, §15-7, §15-7-5, §16-10, §4-22, §4-6-2, §9-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_090::PLACE_GATE;
use crate::decision::prompt::catalog::bt25_090::STORE_GATE;
use crate::decision::prompt::catalog::bt25_090::USE_COST_GATE;

/// `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[All Turns]`: when any DIGIMON suspends (either side, any cause), by suspending this
/// Tamer, you may place the top 2 cards of your deck face down under this Tamer.
const ANY_DIGIMON_SUSPENDED_STORE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "any DIGIMON suspend" — a Tamer suspend (incl. this box's own cost) never fires it.
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| m.facts.is_digimon) {
            return false;
        }
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&STORE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // 「置ける」: the placement is the player's choice once the suspend is paid (Q6255
            // for the same 「〜することで、〜できる」 shape); declining keeps the cost paid.
            if !ctx.pick_yesno_prompt(&PLACE_GATE)? {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![
                Op::PlaceUnderTamerFacedownFromDeckTop { tamer: me.clone() },
                Op::PlaceUnderTamerFacedownFromDeckTop { tamer: me },
            ]))
        }),
    }),
};

/// `[Your Turn][OPT]` WouldBeUsed window: your [Glowing Dawn] Option use — by the under-Tamer
/// face-down trash, reduce the use cost by 1.
static WOULD_USE_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::WouldBeUsed { player, card } = &ctx.event else {
            return false;
        };
        if *player != ctx.controller {
            return false; // "when YOU would use"
        }

        if !ctx.registry.get(card).is_some_and(|d| {
            d.is_option_card()
                && glowing_dawn(&d, &crate::card_query::catalog::bt25_090::TRAIT_EXACT_1)
        }) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&USE_COST_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceUseCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-090",
    name: "天馬トモロウ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::GLOWING_DAWN, crate::TypeTrait::BEATBREAK],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any Digimon suspend, by suspending this Tamer, you may place the top 2 cards of your deck face down under this Tamer.",
                "【お互いのターン】デジモンがレストしたとき、このテイマーをレストさせることで、自分のデッキの上から2枚をこのテイマーの下に裏向きで置ける。",
                "【雙方回合】數碼寶貝休息時，使此馴獸師休息，可以從我方卡組上面將2張卡片背面朝上放置在此馴獸師下面。",
                "【双方的回合】当数码宝贝转换为休息状态时，可将此驯兽师转换为休息状态，并可以将我方卡组最上方的2张卡牌正面朝下置于此驯兽师最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you would use [Glowing Dawn] trait Option cards, by trashing the bottom face-down card from under any of your Tamers, reduce the cost by 1.",
                "【自分のターン】[ターン1回]自分が特徴「グローイングドーン」を持つオプションカードを使用するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-1。",
                "【我方回合】［每回合1次］使用我方擁有「灼熱黎明」特徵的行動卡時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-1。",
                "【我方的回合】[每回合1次]当我方将要使用拥有“光辉黎明”特征的选项卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-1。",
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
                run: |ctx| start_of_turn_set_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ANY_DIGIMON_SUSPENDED_STORE_STAGES,
            },
        ),
        Effect::staged(
            When::WouldBeUsed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_USE_DISCOUNT_STAGES,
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

    // A green [Glowing Dawn] Option, use cost 4, no-op [Main].
    static GD_OPT: CardDef = CardDef {
        number: "T-GDOPT",
        name: "Dawnoption",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer security filler.
    static TFILL: CardDef = CardDef {
        number: "T-TFL",
        name: "Tamerfill",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GD_OPT, &ATTACKER, &TFILL, &FILL])
    }

    // [All Turns]: an attack DECLARATION suspends your own Digimon → the store fires; paying
    // suspends Tomoro and stores 2. Tomoro's own cost suspend (a Tamer) re-fires nothing —
    // proven by the single gate (a re-fire would pause a second time).
    #[test]
    fn attack_declaration_suspend_fires_the_store_once() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-090"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e)
                && e.decision().expect("d").prompt.label.as_ref() == Some(&STORE_GATE)
            {
                gates += 1;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if e.decision().expect("d").prompt.label.as_ref() == Some(&STORE_GATE) {
                        gates += 1;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            gates, 1,
            "the Tamer-suspend cost did NOT re-fire the Digimon gate"
        );
        let c = e.committed();
        let tomoro = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tomoro");
        assert!(tomoro.suspended, "the suspend cost was paid");
        assert_eq!(
            tomoro.stored_facedown().len(),
            2,
            "top 2 cards stored face down"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the attack still resolved"
        );
    }

    // 「置ける」: after the suspend is paid the placement may still be declined; the cost stays paid.
    #[test]
    fn declining_the_placement_keeps_the_suspend_paid_and_the_deck_intact() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-090"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut declined = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().expect("d").prompt.label.clone();
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&PLACE_GATE) => {
                    declined = true;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(declined, "the placement was asked after the suspend");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tomoro = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tomoro");
        assert!(tomoro.suspended, "the suspend cost stays paid");
        assert!(tomoro.stored_facedown().is_empty(), "nothing was placed");
        assert_eq!(c.players[0].deck.len(), 3, "the deck is untouched");
    }

    // The opponent's Digimon suspending also fires ("any Digimon", both sides): the OPPONENT's
    // attack declaration suspends THEIR Digimon → Tomoro's controller gets the gate.
    #[test]
    fn opponent_suspend_fires_too() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-090"], false));
        g.players[0].security = vec![SecCard::down("T-TFL".into())];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(9, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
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
                .is_some_and(|i| i.suspended && i.stored_facedown().len() == 2),
            "the opponent-side suspend fired the store"
        );
    }

    // §15-7-4/-5 (ruling 99): with an EMPTY deck there is nothing to store, yet the suspend
    // offer stands; answering yes really suspends Tomoro and stores nothing.
    #[test]
    fn the_store_gate_is_offered_with_an_empty_deck() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-090"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false));
        g.players[0].deck = Vec::new();
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&STORE_GATE)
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
                        == Some(&STORE_GATE)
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
        assert!(saw_gate, "the gate was offered with an empty deck");
        let c = e.committed();
        let tomoro = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tomoro");
        assert!(tomoro.suspended, "the cost really was paid");
        assert!(
            tomoro.stored_facedown().is_empty(),
            "an empty deck stored nothing"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // The B2 WouldBeUsed reducer: a [Glowing Dawn] Option use with a stored card pays the
    // trash → cost 4 − 1 = 3; the OPT is spent, so a second use pays the full 4.
    #[test]
    fn gd_option_use_discount_with_opt() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        let mut tomoro = inst(1, &["BT25-090"], false);
        tomoro.set_stored_facedown(vec!["T-FILL".into(), "T-FILL".into()]);
        g.players[0].battle.push(tomoro);
        g.players[0].hand = vec!["T-GDOPT".into(), "T-GDOPT".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the §15-7 cost gate pauses");
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "paid 4 − 1 = 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stored_facedown().len() == 1),
            "one stored card paid the cost"
        );
        // The 2nd use the same turn: the OPT key is spent — full cost, no window.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle,
            "OPT spent — no second window"
        );
        assert_eq!(
            e.committed().memory,
            10 - 3 - 4,
            "the 2nd use pays the full 4"
        );
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free. Tomoro is still in
    // security when the attack declaration suspends the attacker, so effect[1] never sees it.
    #[test]
    fn security_plays_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-ATK"], false));
        g.players[0].security = vec![SecCard::down("BT25-090".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-090")),
            "Tomoro entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Start of Your Turn]: at 2 or less memory the marker is set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-090"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().memory >= 3,
            "memory set to at least 3 from ≤2"
        );
    }
}
