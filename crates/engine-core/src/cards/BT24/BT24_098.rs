//! BT24-098 Invasion of the Titans（タイタン族の侵攻） — Option / Purple / play cost 3 / [Titan]·[TS].
//! [Effect]
//!   [Main] ＜Draw 2＞ and trash 2 cards in your hand. Then, place this card in the battle area.
//!   [Your Turn] When any of your [Titan] trait Digimon are played, ＜Delay＞.
//!     ・If your opponent has 5 or more memory, you may play 1 level 5 or lower Digimon card with
//!       the [Titan] trait from your trash without paying the cost.
//! [Security] [Security] You may play 1 level 4 or lower [Titan] trait Digimon card from your
//!   hand or trash without paying the cost. Then, add this card to the hand.
//! Q&A: Q5709 — "opponent has 5 or more memory" = the gauge at 5+ on the OPPONENT's side.
//!   Q5710 — the memory gate is read at ＜Delay＞ ACTIVATION: you may still trash this card even
//!     when the play half is dead (the trash-cost is offered regardless; the play is then
//!     skipped).
//!
//! References: §16-17, §3-1-2-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_098::DELAY_GATE;
use crate::decision::prompt::catalog::bt24_098::TRASH_PICK;

use crate::decision::prompt::catalog::bt24_098::PLAY_PICK;
use crate::decision::prompt::catalog::bt24_098::SEC_GATE;

/// A [Titan]-trait Digimon (rule-trait view).
fn titan_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && matches_titan_digimon(d)
}

fn field_titan_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && matches_titan_digimon(d)
}

fn matches_titan_digimon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_098::TRAIT_EXACT_1.matches(&d)
}
/// The ＜Delay＞ play target: Lv≤5 [Titan] Digimon.
fn titan_le5(d: LiveCard<'_>) -> bool {
    titan_digimon(&d) && d.is_level_at_most(5)
}
/// The `[Security]` play target: Lv≤4 [Titan] Digimon.
fn titan_le4(d: LiveCard<'_>) -> bool {
    titan_digimon(&d) && d.is_level_at_most(4)
}

/// effect[0] `[Main]`: ＜Draw 2＞ and trash 2 (both mandatory), then place this Option in battle.
fn main_draw_trash_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            let mut ops = Vec::new();
            if !hand.is_empty() {
                // "trash 2 cards in your hand" — mandatory (forced down to what exists, §1-3-2).
                let indices = ctx.pick_from_cards_prompt(hand, 2, 2, &TRASH_PICK)?;
                if !indices.is_empty() {
                    ops.push(Op::TrashFromHand { player: p, indices });
                }
            }
            ops.push(Op::PlaceThisOptionInBattle);
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// effect[1] `[Your Turn]` triggered ＜Delay＞: your [Titan] Digimon is played → trash this
/// Option; if the opponent has ≥5 memory, optionally free-play a Lv≤5 [Titan] from the trash.
fn delay_play_titan_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "any of YOUR [Titan] trait Digimon are played".
        if player != ctx.controller
            || !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| field_titan_digimon(&d))
        {
            return false;
        }
        true
    })
}

const DELAY_PLAY_TITAN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // Q5710: the trash-cost is offered even when the play half is dead (memory < 5 / no
        // candidate) — the player may still choose to trash this card.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // "If your opponent has 5 or more memory" — read LIVE at activation (Q5709/Q5710).
            if ctx.memory_for(1 - p) >= 5 {
                let cands: Vec<(usize, CardId)> = ctx
                    .game
                    .trash(p)
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| ctx.registry.get(c).is_some_and(titan_le5))
                    .map(|(i, c)| (i, c.clone()))
                    .collect();
                if !cands.is_empty() {
                    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
                    if let Some((index, _)) = ctx
                        .for_play(
                            p,
                            CardZone::Trash,
                            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                        )?
                        .first()
                        .and_then(|&j| cands.get(j).cloned())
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
                }
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// effect[2] `[Security]`: gated free Lv≤4 [Titan] play (hand/trash), then add this card to hand.
fn security_play_add_self(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        titan_le4,
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    // "Then, add this card to the hand." — unconditional.
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-098",
    name: "タイタン族の侵攻",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TITAN, crate::TypeTrait::TS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Draw 2＞ and trash 2 cards in your hand. Then, place this card in the battle area.",
                "【メイン】≪2ドロー≫し、自分の手札2枚を破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】《2抽》、廢除我方手牌2張。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽2张卡》，并丢弃我方的2张手牌。e此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 4 or lower [Titan] trait Digimon card from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。此后，此卡牌加入手牌。",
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
                "[Your Turn] When any of your [Titan] trait Digimon are played, ＜Delay＞.・If your opponent has 5 or more memory, you may play 1 level 5 or lower Digimon card with the [Titan] trait from your trash without paying the cost.",
                "【自分のターン】特徴に「タイタン族」を持つ自分のデジモンが登場したとき、≪ディレイ≫。 ・メモリーが相手側の5以上なら、自分のトラッシュから、特徴に「タイタン族」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合】我方擁有「泰坦族」特徵的數碼寶貝登場時，《延遲》。・若記憶體在對方的5以上，從我方廢卡區中，1張擁有「泰坦族」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合】当我方拥有“泰坦族”特征的数码宝贝登场时，《延迟》。\n·若内存值为对方的5或更多，则可以从我方的废弃区中，不支付费用登场1张拥有“泰坦族”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_trash_place(ctx),
        }),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(delay_play_titan_trigger)),
                stages: &DELAY_PLAY_TITAN_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TITAN3: CardDef = CardDef {
        number: "T-TI3",
        name: "Titan3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    static TITAN5: CardDef = CardDef {
        number: "T-TI5",
        name: "Titan5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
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

    // [Main]: draw 2, trash 2 (the just-drawn cards are legal picks), place in battle.
    #[test]
    fn main_draws_two_trashes_two_places() {
        let reg = Registry::new(vec![&CARD, &FILLER, &TITAN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // purple §4-22 field card
        g.players[0].hand = vec!["BT24-098".into(), "T-TI3".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Candidates: [T-TI3 (hand), T-FILL, T-FILL (the two to-be-drawn)] — trash the
                // two just-drawn cards (post-draw indices 1 and 2).
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 3, "hand remainder + the 2 to-be-drawn cards");
                    e.answer_choice(Answer::Indices(vec![1, 2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-TI3".to_string()],
            "kept the original hand card"
        );
        assert_eq!(c.players[0].deck.len(), 1, "drew 2 of 3");
        assert_eq!(c.players[0].trash.len(), 2, "trashed exactly 2");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-098")),
            "the Option placed in battle"
        );
    }

    // ＜Delay＞: playing a [Titan] whose cost pushes the opponent to 5+ memory (Q5709: read at
    // activation, AFTER the play paid) → trash the Option and free-play the [Titan] from trash.
    #[test]
    fn delay_plays_titan_from_trash_when_opp_memory_high() {
        let reg = Registry::new(vec![&CARD, &TITAN3, &TITAN5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 1; // playing the cost-7 [Titan] lands the opponent at 6 memory (≥ 5)
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-098"]).with_effect_placement()); // placed a previous turn
        g.players[0].hand = vec!["T-TI5".into()];
        g.players[0].trash = vec!["T-TI3".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3]; // the turn flips after the -6 memory play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TI3")),
            "the Lv≤5 [Titan] was played from the trash for free"
        );
    }

    // Q5710: with opponent memory < 5 the trash-cost gate is STILL offered, but no play follows.
    #[test]
    fn delay_low_memory_trash_only() {
        let reg = Registry::new(vec![&CARD, &TITAN3, &TITAN5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3; // 3 on p0's side → opponent memory NEGATIVE (< 5)
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-098"]).with_effect_placement());
        g.players[0].hand = vec!["T-TI3".into()];
        g.players[0].trash = vec!["T-TI5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut saw_play_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DELAY_GATE) {
                saw_gate = true;
                r = e.answer_choice(Answer::Bool(true));
                continue;
            }
            if d.prompt.label.as_ref() == Some(&PLAY_PICK) {
                saw_play_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            saw_gate,
            "the trash-cost is offered even with the play half dead (Q5710)"
        );
        assert!(!saw_play_gate, "no play offer below 5 opponent memory");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TI5"),
            "the [Titan] stayed in the trash"
        );
    }

    // [Security]: free-play a Lv≤4 [Titan] from the trash, then this card goes to the hand.
    #[test]
    fn security_plays_titan_then_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &TITAN3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].trash = vec!["T-TI3".into()];
        g.players[1].security = vec![SecCard::down(("BT24-098".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TI3")),
            "the defender played the Lv≤4 [Titan] from the trash"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT24-098"),
            "this card was then added to the hand (unconditional)"
        );
        assert!(
            c.players[1].trash.iter().all(|x| x != "BT24-098"),
            "not trashed by the check"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash-2 picks out of the hand ＜Draw 2＞ produced. With an empty
    // hand the continuation trashes nothing and only places this Option — the deck is never read.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT24-098".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            main_draw_trash_place(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        let crate::OutcomeData::Sequence(tail) = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause") else {
            panic!("the place always happens");
        };
        assert!(
            matches!(tail.as_slice(), [crate::OpData::PlaceThisOptionInBattle]),
            "an empty hand has nothing to trash; the deck top is not a candidate: {tail:?}"
        );
    }
}
