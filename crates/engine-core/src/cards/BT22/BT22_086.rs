//! BT22-086 Yao Qinglan（姚青嵐） — Tamer / Blue / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1
//!     [Yao Qinglan] from your hand without paying the cost. Then, if you don't have a Digimon, you
//!     may play 1 [Sangomon] from your trash without paying the cost.
//!   [All Turns] When effects add digivolution cards to any of your Digimon with [Aqua] or [Sea
//!     Animal] in any of their traits, by suspending this Tamer, ＜Draw 1＞.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4956 — the "Then" ([Sangomon]) part can only be processed if you RETURN this card to the
//!   bottom of the deck (the shared §15-7 cost). Q5558 — the [Yao Qinglan] played by this effect can
//!   NOT re-activate its own [Start of Your Main Phase].

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_086::COST_GATE;

use crate::decision::prompt::catalog::bt22_086::YAO_PICK;

use crate::decision::prompt::catalog::bt22_086::DRAW_GATE;
use crate::decision::prompt::catalog::bt22_086::SANGO_PICK;

/// Hand indices holding a card named `name` (alias-aware exact name).
fn zone_named(cards: CardNumbers<'_>, ctx: &Ctx, name: &crate::NameRef) -> Vec<usize> {
    cards
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| name.matches(&d)))
        .map(|(i, _)| i)
        .collect()
}

/// `[Start of Your Main Phase]`: return this Tamer to the deck bottom → play [Yao Qinglan] from hand
/// and/or [Sangomon] from trash, both free.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Start of YOUR Main Phase]
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-5: returning this Tamer is always payable, and whether either clause can resolve is the
        // benefit's business — both are read in the continuation (Q4956: both still need the cost).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            let yao = zone_named(
                ctx.game.own_hand(),
                ctx,
                &crate::card_query::catalog::bt22_086::NAME_EXACT_1,
            );
            // (A) "you may play 1 [Yao Qinglan] from your hand without paying the cost."
            if !yao.is_empty()
                && let Some(&pos) = ctx
                    .for_play(
                        p,
                        CardZone::Hand,
                        ctx.pick_from_cards_prompt(
                            yao.iter()
                                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                                .collect(),
                            0,
                            1,
                            &YAO_PICK,
                        ),
                    )?
                    .first()
                && let Some(&index) = yao.get(pos)
            {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Hand,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
            if ops.is_empty() {
                play_sangomon(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, |ctx, _| play_sangomon(ctx)))
            }
        }),
    }),
};

fn play_sangomon(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // (B) "Then, if you don't have a Digimon, you may play 1 [Sangomon] from your trash."
    let no_digimon = ctx.all_digimons(Filter::your_digimon()).is_empty();
    let sango = zone_named(
        ctx.game.trash(p),
        ctx,
        &crate::card_query::catalog::bt22_086::NAME_EXACT_2,
    );
    if no_digimon
        && !sango.is_empty()
        && let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(
                    sango
                        .iter()
                        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                        .collect(),
                    0,
                    1,
                    &SANGO_PICK,
                ),
            )?
            .first()
        && let Some(&index) = sango.get(pos)
    {
        ops.push(Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        });
    }
    Ok(ops_or_nothing(ops))
}

/// `[All Turns]` (`When::AnyUnderPlaced`): when an effect adds digivolution cards to one of your
/// [Aqua]/[Sea Animal] Digimon, by suspending this Tamer, ＜Draw 1＞.
const ON_UNDER_PLACED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::UnderPlaced { host, .. } = ctx.event.clone() else {
            return false;
        };
        // "any of your Digimon with [Aqua] or [Sea Animal] in any of their traits" (the sweep only reaches
        // the host owner's own board, so the host is already ours). §2-3-2-4 contains, so [Aquabeast]
        // and [Ancient Aquabeast] qualify alongside [Aquatic] / [Sea Animal].
        let trait_ok = top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            has_aqua_trait(&d, &crate::card_query::catalog::bt22_086::TRAIT_CONTAINS_1)
        });
        if !trait_ok {
            return false;
        }
        // §15-7 "by suspending this Tamer" (fail-closed when suspended / restricted).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DRAW_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-086",
    name: "姚青嵐",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Yao Qinglan] from your hand without paying the cost. Then, if you don't have a Digimon, you may play 1 [Sangomon] from your trash without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「姚青嵐」1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから、「サンゴモン」1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「姚青嵐」不需耗費消耗值即可登場。之後，若場上不存在我方的數碼寶貝，從我方廢卡區中，1張「珊瑚獸」不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，不支付费用登场1张“姚青岚”。此后，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张“珊瑚兽”。",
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
                "[All Turns] When effects add digivolution cards to any of your Digimon with [Aqua] or [Sea Animal] in any of their traits, by suspending this Tamer, ＜Draw 1＞.",
                "【お互いのターン】特徴に「水棲」を含む自分のデジモンの進化元が効果で増えたとき、このテイマーをレストさせることで、≪1ドロー≫。",
                "【雙方回合】我方含有「水棲」特徵的數碼寶貝的進化元因效果而增加時，使此馴獸師休息，並《1抽》。",
                "【双方的回合】当我方特征中包含“水栖”的数码宝贝的进化源因效果而增加时，可将此驯兽师转换为休息状态，并《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_UNDER_PLACED_STAGES,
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

    static SANGOMON: CardDef = CardDef {
        number: "T-SAN",
        name: "サンゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    // A card whose [Main] places trash card 0 under host iid 1 (drives When::AnyUnderPlaced by effect).
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AQUATIC],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: 0,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: return self to deck bottom, play a fresh [Yao Qinglan] from hand.
    #[test]
    fn recurs_self_from_hand() {
        let reg = Registry::new(vec![&CARD, &SANGOMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-086"], false)); // the Tamer on the field
        g.players[0].hand = vec!["BT22-086".into()]; // a copy in hand
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires [Start of Your Main Phase]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // The old instance (iid 1) left; a new Yao Qinglan is on the field; deck bottom has a Yao.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-086")),
            "a fresh Yao Qinglan is in play"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT22-086"),
            "the old one to deck bottom"
        );
    }

    // §15-7-5: with neither a [Yao Qinglan] in hand nor a [Sangomon] in the trash, the return is
    // still offered — putting this Tamer on the bottom of the deck is worth doing on its own.
    #[test]
    fn the_cost_gate_is_offered_with_neither_card_to_play() {
        let reg = Registry::new(vec![&CARD, &SANGOMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-086"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to play");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "the cost was really paid — the Tamer left the field"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT22-086"),
            "it went to the bottom of the deck"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [All Turns]: an effect adds a digivolution card under an [Aqua] Digimon → suspend Tamer, ＜Draw 1＞.
    #[test]
    fn draws_on_under_placed_for_aqua() {
        let reg = Registry::new(vec![&CARD, &SANGOMON, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SAN"], false)); // the [Aqua] host (gets a card placed under)
        g.players[0].battle.push(inst(2, &["BT22-086"], false)); // the Tamer observer
        g.players[0].battle.push(inst(3, &["T-PLC"], false)); // the placer
        g.players[0].trash = vec!["T-SAN".into()]; // the card to place under
        g.players[0].deck = vec!["T-SAN".into(); 3]; // for the ＜Draw 1＞
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ from the AnyUnderPlaced trigger"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // §2-3-2-4 「特徴に「水棲」を含む」 is a CONTAINS match: [Aquabeast] (水棲獣人型) is 水棲 too,
    // so the same trigger has to see it. An exact [Aquatic]/[Sea Animal] comparison never fires
    // here and the player is never even offered the draw.
    #[test]
    fn draws_for_an_aquabeast_host() {
        static AQUABEAST: CardDef = CardDef {
            number: "T-ABS",
            name: "Aquabeastmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::AQUABEAST],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SANGOMON, &PLACER, &AQUABEAST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-ABS"], false)); // 水棲獣人型 host
        g.players[0].battle.push(inst(2, &["BT22-086"], false));
        g.players[0].battle.push(inst(3, &["T-PLC"], false));
        g.players[0].trash = vec!["T-SAN".into()];
        g.players[0].deck = vec!["T-SAN".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "an [Aquabeast] host is 水棲 — the ＜Draw 1＞ fires"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // [Security] (effect index 2): a checked Yao Qinglan is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false)); // attacker
        g.players[0].security = vec!["BT22-086".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-086".to_string()]),
            "Yao Qinglan entered the field as a Tamer from security"
        );
    }
    #[test]
    fn first_play_finishes_before_second_gate_and_declining_it_keeps_the_tail() {
        let reg = Registry::new(vec![&CARD, &SANGOMON]);
        for accept_first in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Breeding;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT22-086"], false));
            g.players[0].hand = vec!["BT22-086".into()];
            g.players[0].trash = vec!["T-SAN".into()];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::AdvancePhase);
            let mut saw_second = false;
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                if e.decision()
                    .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                    && (d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DRAW_GATE))
                {
                    result = e.resume(Answer::Optional(None));
                    continue;
                }
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&COST_GATE) =>
                    {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min: 0, .. }
                        if d.prompt.label.as_ref() == Some(&YAO_PICK) =>
                    {
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        e.answer_choice(Answer::Indices(if accept_first {
                            vec![0]
                        } else {
                            vec![]
                        }))
                    }
                    DecisionKind::ChooseCards { min: 0, .. }
                        if d.prompt.label.as_ref() == Some(&SANGO_PICK) =>
                    {
                        saw_second = true;
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        assert_eq!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 40 && i.stack() == vec!["BT22-086".to_string()]),
                            accept_first
                        );
                        assert_eq!(e.game().players[0].hand.len(), usize::from(!accept_first));
                        assert_eq!(e.game().players[0].trash, vec!["T-SAN".to_string()]);
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&DRAW_GATE) =>
                    {
                        e.answer_choice(Answer::Bool(false))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert!(saw_second);
            assert_eq!(result, StepResult::Idle);
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack() == vec!["T-SAN".to_string()])
            );
            assert_eq!(
                e.committed().players[0]
                    .deck
                    .first()
                    .map(|card| card.as_str()),
                Some("BT22-086")
            );
            assert_eq!(e.committed().memory, 5);
        }
    }
}
