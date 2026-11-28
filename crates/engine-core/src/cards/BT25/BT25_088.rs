//! BT25-088 Kyo Sawashiro（沢城キョウ） — Tamer / Yellow / play cost 4 / [Glowing Dawn]·[BEATBREAK] / R.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When your security stack is removed from, by suspending this Tamer, you may
//!     place the top 2 cards of your deck face down under this Tamer.
//!   [Your Turn] [Once Per Turn] When any of your [Glowing Dawn] trait cards would be played,
//!     by trashing the bottom face-down card from under any of your Tamers, reduce the cost by 1.
//! [Security] Play this card without paying the cost.
//! (ja) 【自分のターン開始時】メモリーが2以下なら、3にする。
//!   【お互いのターン】自分のセキュリティが減ったとき、このテイマーをレストさせることで、自分の
//!   デッキの上から2枚をこのテイマーの下に裏向きで置ける。
//!   【自分のターン】[ターン1回]特徴「グローイングドーン」を持つ自分のカードが登場するとき、
//!   自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-1。
//!   【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! References: Q6415, Q6416-Q6420, Q6421, §15-16, §16-10.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_088::PLACE_GATE;
use crate::decision::prompt::catalog::bt25_088::PLAY_COST_GATE;
use crate::decision::prompt::catalog::bt25_088::STORE_GATE;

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

/// `[All Turns]`: when YOUR security stack is removed from, by suspending this Tamer, you may
/// place the top 2 cards of your deck face down under this Tamer.
const SECURITY_REMOVED_STORE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // Broadcast scope: "YOUR security stack" (the emit is cause-agnostic — your own effects
        // removing your security fire it too).
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        if !players.contains(&ctx.controller) {
            return false;
        }
        // §15-7-2 fail-closed: an unpayable suspend is never offered. §15-7-5 (ruling 99): how many
        // cards the deck still holds is the benefit's own business and does not withhold the offer.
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

/// `[Your Turn][OPT]` WouldBePlayed window: your [Glowing Dawn] trait card's play — by the
/// under-Tamer face-down trash, reduce the play cost by 1.
static WOULD_BE_PLAYED_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller
            || !own_play_matches(ctx, None, |d| {
                glowing_dawn(&d, &crate::card_query::catalog::bt25_088::TRAIT_EXACT_1)
            })
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_COST_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-088",
    name: "沢城キョウ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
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
                "[All Turns] When your security stack is removed from, by suspending this Tamer, you may place the top 2 cards of your deck face down under this Tamer.",
                "【お互いのターン】自分のセキュリティが減ったとき、このテイマーをレストさせることで、自分のデッキの上から2枚をこのテイマーの下に裏向きで置ける。",
                "【雙方回合】我方安全區卡片減少時，使此馴獸師休息，可以從我方卡組上面將2張卡片背面朝上放置在此馴獸師下面。",
                "【双方的回合】当我方的安防卡牌减少时，可将此驯兽师转换为休息状态，并可以将我方卡组最上方的2张卡牌正面朝下置于此驯兽师最下方。",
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
                "[Your Turn] [Once Per Turn] When any of your [Glowing Dawn] trait cards would be played, by trashing the bottom face-down card from under any of your Tamers, reduce the cost by 1.",
                "【自分のターン】[ターン1回]特徴「グローイングドーン」を持つ自分のカードが登場するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-1。",
                "【我方回合】［每回合1次］我方擁有「灼熱黎明」特徵的卡片登場時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-1。",
                "【我方的回合】[每回合1次]当我方将要登场拥有“光辉黎明”特征的卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-1。",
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
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SECURITY_REMOVED_STORE_STAGES,
            },
        ),
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_BE_PLAYED_DISCOUNT_STAGES,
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

    // A [Glowing Dawn] trait Digimon, play cost 4 — the reducer's subject.
    static GD4: CardDef = CardDef {
        number: "T-GD4",
        name: "Dawn4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A plain yellow Digimon — the trait-scope control.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer security filler: a checked one neither battles nor fires [Security].
    static TFILL: CardDef = CardDef {
        number: "T-TFL",
        name: "Tamerfill",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GD4, &PLAIN4, &ATTACKER, &TFILL, &FILL])
    }

    // [All Turns]: the opponent's attack checks (removes from) YOUR security → the store gate
    // fires for the defender; paying stores the top 2 deck cards.
    #[test]
    fn security_check_fires_the_store() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-088"], false));
        g.players[0].security = vec![SecCard::down("T-TFL".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(9, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the store gate pauses (chooser = p0)"
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("d").prompt.label.as_ref(),
            Some(PLACE_GATE.text()),
            "the placement is asked only after the suspend is paid"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        let kyo = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("kyo");
        assert!(kyo.suspended, "the suspend cost was paid");
        assert_eq!(
            kyo.stored_facedown().len(),
            2,
            "top 2 cards stored face down"
        );
        assert_eq!(c.players[0].deck.len(), 1);
        assert!(
            c.players[0].security.is_empty(),
            "the check removed the card"
        );
    }

    // §15-7-4/-5 (ruling 99): with an EMPTY deck there is nothing to store, yet the suspend
    // offer stands; answering yes really suspends Kyo and stores nothing.
    #[test]
    fn the_store_gate_is_offered_with_an_empty_deck() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-088"], false));
        g.players[0].security = vec![SecCard::down("T-TFL".into())];
        g.players[0].deck = Vec::new();
        g.players[1].battle.push(inst(9, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the store gate still pauses with an empty deck"
        );
        let d = e.decision().expect("d").clone();
        assert_eq!(d.prompt.label.as_ref(), Some(STORE_GATE.text()));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("d").prompt.label.as_ref(),
            Some(PLACE_GATE.text()),
            "the placement is asked only after the suspend is paid"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        let kyo = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("kyo");
        assert!(kyo.suspended, "the cost really was paid");
        assert!(
            kyo.stored_facedown().is_empty(),
            "an empty deck stored nothing"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // 「置ける」: after the suspend is paid the placement may still be declined; the cost stays paid.
    #[test]
    fn declining_the_placement_keeps_the_suspend_paid_and_the_deck_intact() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-088"], false));
        g.players[0].security = vec![SecCard::down("T-TFL".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(9, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("d").prompt.label.as_ref(),
            Some(PLACE_GATE.text())
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        let kyo = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("kyo");
        assert!(kyo.suspended, "the suspend cost stays paid");
        assert!(kyo.stored_facedown().is_empty(), "nothing was placed");
        assert_eq!(c.players[0].deck.len(), 3, "the deck is untouched");
    }

    // The [Your Turn][OPT] reducer: a [Glowing Dawn] play with a stored card pays the trash →
    // cost 4 − 1 = 3; the OPT is spent, so a second play the same turn pays the full 4.
    #[test]
    fn gd_play_discount_with_opt() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        let mut kyo = inst(1, &["BT25-088"], false);
        kyo.set_stored_facedown(vec!["T-FILL".into(), "T-FILL".into()]);
        g.players[0].battle.push(kyo);
        g.players[0].hand = vec!["T-GD4".into(), "T-GD4".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
        // The 2nd play the same turn: the OPT key is spent — full cost.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "OPT spent — no second window"
        );
        assert_eq!(
            e.committed().memory,
            10 - 3 - 4,
            "the 2nd play pays the full 4"
        );
    }

    // Scope: a NON-[Glowing Dawn] play never opens the window even with a payable cost.
    #[test]
    fn non_gd_play_opens_no_window() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        let mut kyo = inst(1, &["BT25-088"], false);
        kyo.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(kyo);
        g.players[0].hand = vec!["T-PL4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no window for a traitless play"
        );
        assert_eq!(e.committed().memory, 10 - 4, "the full play cost was paid");
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free. The empty deck keeps
    // effect[1]'s removed-from store fail-closed, so this drives the [Security] box alone.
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
        g.players[0].security = vec![SecCard::down("BT25-088".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-088")),
            "Kyo entered play for free from security"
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
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-088"], false));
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
