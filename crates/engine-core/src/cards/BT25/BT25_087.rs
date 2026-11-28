//! BT25-087 Thomas H. Norstein（トーマ・H・ノルシュタイン） — Tamer / Blue / play cost 4 / [DATA SQUAD] / R.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When effects add cards to your opponent's hand, by suspending this Tamer,
//!     you may place the top 2 cards of your deck face down under this Tamer.
//!   [Your Turn] [Once Per Turn] When any of your Digimon would digivolve into a [DATA SQUAD]
//!     trait Digimon card, by trashing the bottom face-down card from under any of your
//!     Tamers, reduce the cost by 1.
//! [Security] Play this card without paying the cost.
//! (ja) 【自分のターン開始時】メモリーが2以下なら、3にする。
//!   【お互いのターン】相手の手札が効果で増えたとき、このテイマーをレストさせることで、自分の
//!   デッキの上から2枚をこのテイマーの下に裏向きで置ける。
//!   【自分のターン】[ターン1回]自分のデジモンが特徴「セイバーズ」を持つデジモンカードに進化する
//!   とき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-1。
//!   【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! References: Q6255, Q6409-Q6413, Q6413, Q6414, §1-3-2, §15-14-1, §15-7, §15-7-5, §16-10, §8-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_087::DIGIVOLVE_COST_GATE;
use crate::decision::prompt::catalog::bt25_087::PLACE_GATE;
use crate::decision::prompt::catalog::bt25_087::STORE_GATE;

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

/// `[All Turns]`: when effects add cards to your opponent's hand, by suspending this Tamer,
/// you may place the top 2 cards of your deck face down under this Tamer.
const OPPONENT_HAND_GREW_STORE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // M8 delivers this ONLY to the hand-grower's OPPONENT — defensive re-check that the grower
        // is the controller's opponent and that something was actually added (BT11-090 convention).
        let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
            return false;
        };
        if player == ctx.controller || count == 0 {
            return false;
        }
        // §15-7-2 fail-closed: an unpayable suspend is never offered. §15-7-5 (ruling 99): how many
        // cards the deck still holds is the benefit's own business and does not withhold the offer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        // "the top 2 cards" — one op per card (Q6413: placed 1 at a time from the deck top);
        // each is a no-op on an empty deck (§1-3-2 do-what-you-can).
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

/// `[Your Turn][OPT]` WouldDigivolve reducer: your Digimon digivolving into a [DATA SQUAD]
/// trait Digimon card — by the under-Tamer face-down trash, reduce the cost by 1.
static WOULD_DIGIVOLVE_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller || !your_digimon_is_digivolving(ctx) {
            return false; // [Your Turn], one of your Digimon
        }
        let Event::WouldDigivolve { into, .. } = &ctx.event else {
            return false;
        };

        if !ctx.registry.get(into).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && data_squad(&d, &crate::card_query::catalog::bt25_087::TRAIT_EXACT_1)
        }) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_COST_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-087",
    name: "トーマ・H・ノルシュタイン",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::DATA_SQUAD],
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
                "[All Turns] When effects add cards to your opponent's hand, by suspending this Tamer, you may place the top 2 cards of your deck face down under this Tamer.",
                "【お互いのターン】相手の手札が効果で増えたとき、このテイマーをレストさせることで、自分のデッキの上から2枚をこのテイマーの下に裏向きで置ける。",
                "【雙方回合】對方的手牌因效果增加時，使此馴獸師休息，可以從我方卡組上面將2張卡片背面朝上放置在此馴獸師下面。",
                "【双方的回合】当对方的手牌因效果而增加时，可将此驯兽师转换为休息状态，并可以将我方卡组最上方的2张卡牌正面朝下置于此驯兽师最下方。",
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
                "[Your Turn] [Once Per Turn] When any of your Digimon would digivolve into a [DATA SQUAD] trait Digimon card, by trashing the bottom face-down card from under any of your Tamers, reduce the cost by 1.",
                "【自分のターン】[ターン1回]自分のデジモンが特徴「セイバーズ」を持つデジモンカードに進化するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-1。",
                "【我方回合】［每回合1次］我方數碼寶貝進化成擁有「拯救隊」特徵的數碼寶貝卡時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-1。",
                "【我方的回合】[每回合1次]当我方数码宝贝将要进化成拥有“拯救队”特征的数码宝贝卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-1。",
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
            When::OpponentCardAddedToHand,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPPONENT_HAND_GREW_STORE_STAGES,
            },
        ),
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_DIGIVOLVE_DISCOUNT_STAGES,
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

    // An opponent Digimon whose [Main] EFFECT draws its controller 1 card — the M8 emitter.
    static DRAWER: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A blue Lv.3 digivolve source.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue Lv.4 [DATA SQUAD] digivolve target, printed digivolve cost 3.
    static DS4: CardDef = CardDef {
        number: "T-DS4",
        name: "Squad4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DRAWER, &SRC3, &DS4, &FILL])
    }

    // [All Turns]: the OPPONENT's effect grows their own hand → Thomas (the hand-grower's
    // opponent) suspends and stores the top 2 deck cards face down.
    #[test]
    fn opponent_effect_hand_growth_stores_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-087"], false));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(9, &["T-DRAW"], false));
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
            StepResult::AwaitDecision,
            "Thomas's store gate pauses (chooser = p0)"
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
        let thomas = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("thomas");
        assert!(thomas.suspended, "the suspend cost was paid");
        assert_eq!(
            thomas.stored_facedown().len(),
            2,
            "top 2 cards stored face down"
        );
        assert_eq!(c.players[0].deck.len(), 1, "taken from the deck top");
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "the opponent's effect draw resolved"
        );
    }

    // §15-7-4/-5 (ruling 99): with an EMPTY deck there is nothing to store, yet the suspend
    // offer stands; answering yes really suspends Thomas and stores nothing.
    #[test]
    fn the_store_gate_is_offered_with_an_empty_deck() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-087"], false));
        g.players[0].deck = Vec::new();
        g.players[1].battle.push(inst(9, &["T-DRAW"], false));
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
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
        let thomas = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("thomas");
        assert!(thomas.suspended, "the cost really was paid");
        assert!(
            thomas.stored_facedown().is_empty(),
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
        g.players[0].battle.push(inst(1, &["BT25-087"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(9, &["T-DRAW"], false));
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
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
        let thomas = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("thomas");
        assert!(thomas.suspended, "the suspend cost stays paid");
        assert!(thomas.stored_facedown().is_empty(), "nothing was placed");
        assert_eq!(c.players[0].deck.len(), 3, "the deck is untouched");
    }

    // The rule turn-draw is NOT an effect add — no offer (the M8 boundary, 「効果で増えた」).
    #[test]
    fn rule_turn_draw_does_not_fire_the_store() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-087"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // p0 passes; p1's turn runs Unsuspend→Draw→…→Main. The p1 TURN draw grows p1's hand
        // but must not fire Thomas (a rule draw, not an effect).
        assert_eq!(
            e.act(Action::Pass),
            StepResult::Idle,
            "no store gate pauses"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stored_facedown().is_empty() && !i.suspended),
            "nothing stored off the rule draw"
        );
    }

    // The [Your Turn][OPT] reducer: digivolving into a [DATA SQUAD] card with a stored
    // face-down card pays the trash → cost 3 − 1 = 2; the OPT is spent for the turn.
    #[test]
    fn data_squad_digivolve_discount_with_opt() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        let mut thomas = inst(1, &["BT25-087"], false);
        thomas.set_stored_facedown(vec!["T-FILL".into(), "T-FILL".into()]);
        g.players[0].battle.push(thomas);
        g.players[0].battle.push(inst(2, &["T-SRC3"], false));
        g.players[0].battle.push(inst(3, &["T-SRC3"], false));
        g.players[0].hand = vec!["T-DS4".into(), "T-DS4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the §15-7 cost gate pauses");
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid 3 − 1 = 2");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stored_facedown().len() == 1),
            "one stored card paid the cost (trashed face up)"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "Q6412: face up in trash"
        );
        // The 2nd digivolve the same turn: the OPT key is spent — full cost, no window.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 3,
            }),
            StepResult::Idle,
            "OPT spent — no second window"
        );
        assert_eq!(
            e.committed().memory,
            10 - 2 - 3,
            "the 2nd digivolve pays the full 3"
        );
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-FILL"], false));
        g.players[0].security = vec![SecCard::down("BT25-087".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-087")),
            "Thomas entered play for free from security"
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
        g.phase = Phase::Unsuspend; // advancing out of Unsuspend fires [Start of Your Turn]
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-087"], false));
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
