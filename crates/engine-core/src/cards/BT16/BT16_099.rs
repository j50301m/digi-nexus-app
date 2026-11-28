//! BT16-099 The Demon Wolf of the Castle of Nine Wolves（九狼城の魔狼） — Option / Purple / play cost 3 · [SoC]
//! [Effect]
//!   [Main] Reveal the top 3 cards of your deck. Add 1 card with the [SoC] trait among them to the
//!     hand. Return the rest to the bottom of the deck. If this effect added to a hand, trash 1 card in
//!     your hand. Then, place this card in the battle area.
//!   [Main] ＜Delay＞
//!     ・You may play 1 card with the [SoC] trait from your trash with the play cost reduced by 2.
//! [Inherited] (none)
//! [Security] Reveal the top 3 cards of your deck. Add 1 card with the [SoC] trait among them to the
//!   hand. Return the rest to the bottom of the deck. If this effect added to a hand, trash 1 card in
//!   your hand. Then, place this card in the battle area.
//! Q&A: (no official Q&A).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_099::ADD_PICK;
use crate::decision::prompt::catalog::bt16_099::DELAY_GATE;
use crate::decision::prompt::catalog::bt16_099::DELAY_PLAY_PICK;
use crate::decision::prompt::catalog::bt16_099::TRASH_HAND_PICK;

/// A card with the [SoC] TRAIT (exact `"SoC"`, the Sword-of-Chronos / Doru line — `base_traits`).
fn soc(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt16_099::TRAIT_EXACT_1.matches(&d)
}

/// An [SoC] card the ＜Delay＞ can play: "登場" puts a Digimon or a Tamer onto the field — an Option
/// is used, never played, so it is no candidate.
fn soc_playable(d: &impl CardTraits) -> bool {
    soc(d) && (d.is_digimon_card() || d.is_tamer_card())
}

fn reveal_add_trash_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let add = pick_cards_from_revealed_where(ctx, &reveal, soc, 1, 1, &ADD_PICK)?;
            if add.is_empty() {
                return return_then_trash_and_place(batch, false);
            }
            Ok(Outcome::then_sequence(
                vec![Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: add,
                }],
                move |_, applied| return_then_trash_and_place(batch, applied.count(0) > 0),
            ))
        },
    ))
}

fn return_then_trash_and_place(batch: RevealBatch, added: bool) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        }],
        move |ctx, _| {
            if added {
                let hand = ctx.game.own_hand().to_vec();
                let indices = ctx.pick_from_cards_prompt(hand, 1, 1, &TRASH_HAND_PICK)?;
                if !indices.is_empty() {
                    return Ok(Outcome::then_sequence(
                        vec![Op::TrashFromHand {
                            player: ctx.controller,
                            indices,
                        }],
                        |_, _| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
                    ));
                }
            }
            Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
        },
    ))
}

/// In-battle ＜Delay＞: trash this Option, then optionally play 1 [SoC] from trash at play cost −2.
const DELAY_PLAY_SOC_FROM_TRASH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_self_iid) = ctx.self_iid.clone() else {
            return false;
        };

        // §16-17: trashing this Option is the activation cost (paid once they opt in via the gate).
        // §15-8-4-4-1 / §15-7-5: that cost is the whole declaration test — an empty trash of [SoC]
        // cards is the BENEFIT's candidate set and does not withhold the offer.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the candidates are read on the board the cost left behind.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| soc_playable(&d)))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    p,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index,
                payment: Payment::PrintedCost { discount: 2 }, // "with the play cost reduced by 2"
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-099",
    name: "九狼城の魔狼",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::SOC],
    effect_texts: &[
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
                "[Security] Reveal the top 3 cards of your deck. Add 1 card with the [SoC] trait among them to the hand. Return the rest to the bottom of the deck. If this effect added to a hand, trash 1 card in your hand. Then, place this card in the battle area.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中の特徴に「SoC」を持つカード1枚を手札に加える。残りはデッキの下に戻す。この効果で手札に加えたなら、自分の手札を1枚破棄する。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方卡組最上面翻開3張卡片。將其中1張擁有「SoC」特徵的卡片加入手牌。其餘卡片放回卡組下面。若因此效果加入手牌，廢除我方手牌1張。之後，將此卡片放置在戰鬥區。",
                "【安防】翻开我方卡组最上方的3张卡牌。将其中1张拥有“SoC”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。若通过此效果加入了手牌，则丢弃我方的1张手牌。此后，将此卡牌置于战斗区。",
            ),
        },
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [SoC] trait among them to the hand. Return the rest to the bottom of the deck. If this effect added to a hand, trash 1 card in your hand. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「SoC」を持つカード1枚を手札に加える。残りはデッキの下に戻す。この効果で手札に加えたなら、自分の手札を1枚破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「SoC」特徵的卡片加入手牌。其餘卡片放回卡組下面。若因此效果加入手牌，廢除我方手牌1張。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“SoC”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。若通过此效果加入了手牌，则丢弃我方的1张手牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・You may play 1 card with the [SoC] trait from your trash with the play cost reduced by 2.",
                "【メイン】≪ディレイ≫・自分のトラッシュから、特徴に「SoC」を持つカード1枚を支払う登場コスト-2で登場できる。",
                "【主要】《延遲》・從我方廢卡區中，1張擁有「SoC」特徵的卡片耗費登場消耗值-2即可登場。",
                "【主要】《延迟》\n・可以从我方的废弃区中，以需支付的登场费用-2登场1张拥有“SoC”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_add_trash_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_SOC_FROM_TRASH_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_trash_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOC_DIGI: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURP3: CardDef = CardDef {
        number: "T-P3",
        name: "Purpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &SOC_DIGI, &FILLER, &PURP3])
    }

    // [Main]: reveal 3 → add 1 [SoC] → rest to deck bottom → trash 1 hand card → place in battle.
    #[test]
    fn main_adds_soc_trashes_hand_and_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-P3")); // purple §4-22
        // hand also holds a spare card to trash (besides the Option being used).
        g.players[0].hand = vec!["BT16-099".into(), "T-FILL".into()];
        let deck_before = 5usize;
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-SOC".into(),
        ];
        assert_eq!(g.players[0].deck.len(), deck_before);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut picks = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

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
                DecisionKind::ChooseCards { .. } => {
                    picks += 1;
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&TRASH_HAND_PICK) {
                        assert_eq!(
                            e.game().players[0].hand,
                            ["T-FILL", "T-SOC"],
                            "the real hand contains the actual addition before choosing trash"
                        );
                        assert_eq!(e.game().players[0].deck.len(), 4);
                    }
                    // first pick = add the [SoC] (sole eligible); second pick = trash hand index 0
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            picks >= 2,
            "the add pick AND the trash-1-hand pick both happened"
        );
        let c = e.committed();
        // The [SoC] was added then (since index 0 of the post-add hand = the spare T-FILL/added card),
        // one hand card trashed. Net: T-SOC reached the hand or trash; one card is in trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-099")),
            "the Option placed in battle"
        );
        assert!(
            !c.players[0].trash.is_empty(),
            "a hand card was trashed (an [SoC] was added)"
        );
    }

    // No [SoC] among the revealed → no add, no hand-trash, but still place in battle.
    #[test]
    fn main_no_soc_no_trash_still_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-P3"));
        g.players[0].hand = vec!["BT16-099".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "no hand card trashed (nothing added)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-099")),
            "the Option still placed in battle"
        );
    }

    // ＜Delay＞ (a later turn): trash this Option, play a [SoC] from trash with cost −2.
    #[test]
    fn delay_plays_soc_from_trash_at_discount() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        let mut opt = inst(1, "BT16-099").with_effect_placement();
        opt.entered_turn = 4; // placed a PRIOR turn (lock cleared)
        g.players[0].battle.push(opt);
        g.players[0].trash = vec!["T-SOC".into()]; // a [SoC] Digimon, play cost 5 → 3 after −2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option trashed (＜Delay＞ cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SOC")),
            "the [SoC] played from trash"
        );
        assert_eq!(c.memory, 10 - 3, "play cost 5 reduced by 2 = 3 paid");
    }

    // box2 [Security]: revealed on security off an attack, reveals top 3, adds a [SoC], trashes 1 hand
    // card, then places the Option in battle.
    #[test]
    fn security_adds_soc_trashes_hand_and_places() {
        static OPP_ATTACKER: CardDef = CardDef {
            number: "T-OPP2",
            name: "Oppattacker",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOC_DIGI, &FILLER, &OPP_ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-OPP2")); // attacker
        g.players[1].hand = vec!["T-FILL".into()]; // a spare hand card to trash
        g.players[1].security = vec!["BT16-099".into()];
        g.players[1].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-SOC".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-099")),
            "the Option placed in battle"
        );
        assert!(
            !c.players[1].trash.is_empty(),
            "a hand card was trashed (an [SoC] was added)"
        );
    }

    // §15-7-5: the ＜Delay＞ trash cost is payable, so the [Main] stays declarable and the gate is
    // offered with no [SoC] card in the trash — the Option is trashed and the play finds nothing.
    #[test]
    fn the_delay_gate_is_offered_without_a_soc_card_in_the_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "BT16-099").with_effect_placement());
        g.players[0].trash = vec!["T-FILL".into()]; // no [SoC] to play
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "the [Main] stays declarable — only the §16-17 trash cost decides"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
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
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — the Option left the battle area"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "nothing was played from the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn delay_can_decline_play_after_paying_its_trash() {
        let reg = registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.players[0]
            .battle
            .push(inst(1, "BT16-099").with_effect_placement());
        game.players[0].trash.push("T-SOC".into());
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(engine.game().players[0].battle.is_empty());
        assert!(
            engine.game().players[0]
                .trash
                .iter()
                .any(|c| c == "BT16-099")
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![])),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(engine.committed().players[0].trash, ["T-SOC", "BT16-099"]);
        assert_eq!(engine.committed().memory, 10);
    }
}
