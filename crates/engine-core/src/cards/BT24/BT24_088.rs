//! BT24-088 Asuna Shiroki（城木明日奈） — Tamer / Purple / play 3 / [TS].
//! [Effect]
//!   [Start of Your Turn] If you have 4 or less memory, by returning this Tamer to the bottom of
//!     the deck, you may play 1 [Asuna Shiroki] or 1 level 4 or lower Digimon card with the [TS]
//!     trait or [Three Musketeers] in its text from your trash without paying the cost.
//!   [On Play] By trashing 1 card with [Three Musketeers] in its text or the [TS] trait from your
//!     hand, ＜Draw 2＞.
//! [Security] Play this card without paying the cost.
//!
//! References: Q5676, Q5677, Q5678, Q5679.

use crate::card_query::catalog::bt24_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_088::PLAY_PICK;
use crate::decision::prompt::catalog::bt24_088::RETURN_GATE;
use crate::decision::prompt::catalog::bt24_088::TRASH_GATE;
use crate::decision::prompt::catalog::bt24_088::TRASH_PICK;

/// The hand-cost filter: "[Three Musketeers] in its text (Q5677) or the [TS] trait" — any type.
fn musketeers_text_or_ts(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt24_088::TEXT_THREEMUSKETEERS.matches(&d)
        || crate::card_query::catalog::bt24_088::TRAIT_EXACT_1.matches(&d)
}

/// The trash-play OR-set (Q5678): [Asuna Shiroki] (any type, any level) OR a Lv≤4 Digimon with
/// the [TS] trait or [Three Musketeers] in its text.
fn asuna_or_le4_ts_musketeers(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
        || (d.printed_card_type() == CardType::Digimon
            && d.is_level_at_most(4)
            && musketeers_text_or_ts(d))
}

/// The free-play candidates in the trash, with their trash indices.
fn trash_play_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(asuna_or_le4_ts_musketeers))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Start of Your Turn]`: memory ≤ 4 → by returning this Tamer to the deck bottom, play 1
/// qualifying card from the TRASH for free.
const START_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        if ctx.memory_for(p) > 4 {
            return false; // Q5676
        }
        // §15-7-4: the self-return cost is always payable, so the gate is always offered once the
        // printed memory condition holds. §15-7-5: the trash pool is read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the trash is read, and chosen from, on the post-cost board.
            let cands = trash_play_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    p,
                    CardZone::Trash,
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
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-088",
    name: "城木明日奈",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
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
                "[Start of Your Turn] If you have 4 or less memory, by returning this Tamer to the bottom of the deck, you may play 1 [Asuna Shiroki] or 1 level 4 or lower Digimon card with the [TS] trait or [Three Musketeers] in its text from your trash without paying the cost.",
                "【自分のターン開始時】メモリーが4以下なら、このテイマーをデッキの下に戻すことで、自分のトラッシュから、「城木明日奈」1枚かLv.4以下の、「三銃士」の記述があるか特徴に「TS」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合開始時】若記憶體在4以下，將此馴獸師放回卡組下面，從我方廢卡區中，1張「城木明日奈」或1張Lv.4以下、有記載「三槍手」或擁有「TS」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合开始时】若内存值不多于4，则可将此驯兽师放回到卡组的最下方，并可以从我方的废弃区中，不支付费用登场1张“城木明日奈”或1张等级不高于Lv.4，且记述有“三枪手”或拥有“TS”特征的数码宝贝卡牌。",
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
                "[On Play] By trashing 1 card with [Three Musketeers] in its text or the [TS] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、「三銃士」の記述があるか特徴に「TS」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張有記載「三槍手」或擁有「TS」特徵的卡片，《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张记述有“三枪手”或拥有“TS”特征的卡牌，并《抽2张卡》。",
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
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| musketeers_text_or_ts(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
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

    static TS4: CardDef = CardDef {
        number: "T-TS4",
        name: "Ts4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A Lv.4 [Three Musketeers]-TRAIT Digimon (the "in its text" trait branch, Q5677).
    static MUSK4: CardDef = CardDef {
        number: "T-MSK4",
        name: "Muskmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A Lv.5 [TS] Digimon — over the level cap, never a trash-play candidate.
    static TS5: CardDef = CardDef {
        number: "T-TS5",
        name: "Ts5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: the Tamer returns to the deck bottom and a Lv≤4 candidate is played
    // from the TRASH free; the Lv.5 [TS] is never offered (Q5678 level cap).
    #[test]
    fn start_of_turn_plays_from_trash() {
        for take in [true, false] {
            let reg = Registry::new(vec![&CARD, &MUSK4, &TS5, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Unsuspend;
            g.turn_count = 3;
            g.memory = 3;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["BT24-088"]));
            g.players[0].trash = vec!["T-TS5".into(), "T-MSK4".into()];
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
                        Some("BT24-088")
                    );
                    if !take {
                        r = e.answer_choice(Answer::Indices(vec![]));
                        continue;
                    }
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { options, .. } => {
                        assert_eq!(
                            options,
                            vec!["T-MSK4".to_string()],
                            "only the Lv≤4 [Three Musketeers]-text Digimon qualifies"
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
                assert_eq!(
                    c.players[0].trash,
                    vec!["T-TS5".to_string(), "T-MSK4".to_string()]
                );
                assert!(c.players[0].battle.is_empty());
                continue;
            }

            assert_eq!(
                c.players[0].deck.first().map(|card| card.as_str()),
                Some("BT24-088"),
                "the Tamer went to the deck bottom"
            );
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-MSK4")),
                "the trash Digimon was played for free"
            );
        }
    }

    // Memory > 4 → the whole box is silent (Q5676).
    #[test]
    fn start_of_turn_memory_over_four_silent() {
        let reg = Registry::new(vec![&CARD, &MUSK4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-088"]));
        g.players[0].trash = vec!["T-MSK4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stayed"
        );
        assert_eq!(c.players[0].trash.len(), 1, "nothing was played");
    }

    // §15-7-4/-5: the trash holds only an over-level [TS] Digimon → the gate is still offered;
    // answering yes really returns this Tamer to the deck bottom and the play is skipped.
    #[test]
    fn the_return_gate_is_offered_with_no_trash_candidate() {
        let reg = Registry::new(vec![&CARD, &TS5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-088"]));
        g.players[0].trash = vec!["T-TS5".into()]; // Lv.5 — over the cap
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert!(saw_gate, "the gate was offered with no trash candidate");
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT24-088"),
            "the cost was really paid — the Tamer went to the deck bottom"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TS5"),
            "the over-level [TS] Digimon stayed in the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [On Play]: trash the [TS] hand card as the cost → ＜Draw 2＞.
    #[test]
    fn on_play_trash_cost_draws_two() {
        let reg = Registry::new(vec![&CARD, &TS4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-088".into(), "T-TS4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-TS4".to_string()],
                        "only the [TS] card is a cost"
                    );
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
            c.players[0].trash.iter().any(|x| x == "T-TS4"),
            "the cost card was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "＜Draw 2＞ resolved (0 left + 2 drawn)"
        );
        assert_eq!(c.players[0].deck.len(), 2, "two cards left the deck");
    }

    // [Security]: the revealed Tamer plays to the defender's field for free (its [On Play] then
    // offers the trash-cost gate — declined here).
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].security = vec![SecCard::down(("BT24-088".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-088")),
            "the Tamer entered the defender's battle area for free"
        );
    }
}
