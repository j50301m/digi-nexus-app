//! BT24-083 Hiroko Sagisaka（鷺坂ヒロコ） — Tamer / Red / play 3 / [TS].
//! [Effect]
//!   [Start of Your Turn] If you have 4 or less memory, by returning this Tamer to the bottom of
//!     the deck, you may play 1 [Hiroko Sagisaka] or 1 [TS] trait Digimon card with 5000 DP or
//!     less from your hand without paying the cost.
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [TS] trait among them to
//!     the hand. Return the rest to the bottom of the deck.
//! [Security] Play this card without paying the cost.
//!
//! References: Q5666, Q5667.

use crate::card_query::catalog::bt24_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_083::PLAY_PICK;
use crate::decision::prompt::catalog::bt24_083::RETURN_GATE;

/// The hand play OR-set: [Hiroko Sagisaka] (exact, any card type) OR a [TS] Digimon with
/// printed DP ≤ 5000.
fn hiroko_or_ts_le5000(d: &impl CardTraits) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
        || (d.is_digimon_card()
            && d.dp().matches(|v| v <= 5000)
            && crate::card_query::catalog::bt24_083::PRINTED_1.matches(&d))
}

/// The free-play candidates in hand, with their hand indices.
fn playable_hand_cards(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| hiroko_or_ts_le5000(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Start of Your Turn]`: memory ≤ 4 → by returning this Tamer to the deck bottom, play 1
/// qualifying hand card free.
const START_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // Q5666: "4 or less memory" from the controller's point of view.
        if ctx.memory_for(p) > 4 {
            return false;
        }
        // §15-7-4: the self-return cost is always payable, so the gate is always offered once the
        // printed memory condition holds. §15-7-5: the hand pool is read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = playable_hand_cards(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

/// `[On Play]`: reveal the top 3, add 1 [TS]-trait card, rest to the deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, |r| r.matches_trait(&query::PRINTED_1))?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-083",
    name: "鷺坂ヒロコ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TS],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 4 or less memory, by returning this Tamer to the bottom of the deck, you may play 1 [Hiroko Sagisaka] or 1 [TS] trait Digimon card with 5000 DP or less from your hand without paying the cost.",
                "【自分のターン開始時】メモリーが4以下なら、このテイマーをデッキの下に戻すことで、自分の手札から、「鷺坂ヒロコ」か特徴に「TS」を持つDP5000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合開始時】若記憶體在4以下，將此馴獸師放回卡組下面，從我方手牌中，1張「鷺坂弘子」或擁有「TS」特徵DP值5000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合开始时】若内存值不多于4，则可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，不支付费用登场1张“鹭坂弘子”或拥有“TS”特征且DP不高于5000的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [TS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Unsuspend),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_TURN_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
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

    static TS3: CardDef = CardDef {
        number: "T-TS3",
        name: "Ts3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // [TS] but DP 6000 — over the 5000 cap, never a start-of-turn candidate.
    static TS6K: CardDef = CardDef {
        number: "T-TS6K",
        name: "Ts6kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn] with memory ≤ 4: the Tamer returns to the deck bottom and the
    // ≤5000-DP [TS] Digimon is played free (the 6000-DP one is never offered).
    #[test]
    fn start_of_turn_plays_ts_digimon_free() {
        for take in [true, false] {
            let reg = Registry::new(vec![&CARD, &TS3, &TS6K, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Unsuspend;
            g.turn_count = 3;
            g.memory = 3;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["BT24-083"]));
            g.players[0].hand = vec!["T-TS6K".into(), "T-TS3".into()];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut saw_benefit = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&PLAY_PICK) {
                    saw_benefit = true;
                    assert_eq!(
                        e.game().players[0].deck.first().map(|card| card.as_str()),
                        Some("BT24-083")
                    );
                    if !take {
                        r = e.answer_choice(Answer::Indices(vec![]));
                        continue;
                    }
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { options, .. } => {
                        assert_eq!(
                            options,
                            vec!["T-TS3".to_string()],
                            "only the ≤5000-DP [TS] Digimon qualifies"
                        );
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert!(saw_benefit);
            assert_ne!(r, StepResult::AwaitDecision);
            let c = e.committed();
            if !take {
                assert!(c.players[0].hand.iter().any(|x| x == "T-TS3"));
                assert!(c.players[0].battle.is_empty());
                continue;
            }

            assert_eq!(
                c.players[0].deck.first().map(|card| card.as_str()),
                Some("BT24-083"),
                "the Tamer went to the deck bottom"
            );
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-TS3")),
                "the [TS] Digimon was played for free"
            );
        }
    }

    // Memory > 4 → the whole box is silent (Q5666 gate).
    #[test]
    fn start_of_turn_memory_over_four_silent() {
        let reg = Registry::new(vec![&CARD, &TS3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 5; // 5 on p0's side — over the gate
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-083"]));
        g.players[0].hand = vec!["T-TS3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stayed on the field"
        );
        assert_eq!(c.players[0].hand.len(), 1, "nothing was played");
    }

    // §15-7-4/-5: the hand holds only an over-cap [TS] Digimon → the gate is still offered;
    // answering yes really returns this Tamer to the deck bottom and the play is skipped.
    #[test]
    fn the_return_gate_is_offered_with_no_playable_hand_card() {
        let reg = Registry::new(vec![&CARD, &TS6K, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-083"]));
        g.players[0].hand = vec!["T-TS6K".into()]; // DP 6000 — over the cap
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&RETURN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with no playable hand card");
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT24-083"),
            "the cost was really paid — the Tamer went to the deck bottom"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TS6K"),
            "the over-cap [TS] Digimon stayed in hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [On Play]: reveal 3, add the 1 [TS] card, the rest return to the deck BOTTOM.
    #[test]
    fn on_play_reveals_three_adds_ts_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &TS3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        // Deck tail = top: reveal order is T-TS3 (top), T-FILL, T-FILL.
        g.players[0].deck = vec![
            "T-FILL".into(), // stays under everything
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TS3".into(), // the top — the [TS] add
        ];
        g.players[0].hand = vec!["BT24-083".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-TS3".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TS3"),
            "the [TS] card was added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "the 2 non-picked reveals returned to the deck"
        );
    }

    // Box coverage: [Security] (effect[2]) — the checked security card plays itself free.
    #[test]
    fn security_plays_itself_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 20;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT24-083".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-083")),
            "the security Tamer played itself for free"
        );
        assert!(c.players[0].security.is_empty(), "left the security stack");
    }
}
