//! BT16-096（警視庁生活安全部サイバー犯罪課捜査第11係デジモン犯罪対策チーム） Metropolitan Police Department, Community Safety Bureau, Cyber Crime Division,
//!   Investigation Unit 11, Digimon Crime Response Team — Option / Black / play cost 3 · [DigiPolice]
//! [Effect]
//!   [Main] Reveal the top 3 cards of your deck. Add 1 card with the [D-Brigade] or [DigiPolice] trait
//!     among them to the hand. Return the rest to the top of the deck. Then, place this card in the
//!     battle area.
//!   [Main] ＜Delay＞
//!     ・Reveal the top 3 cards of your deck. You may play 1 card with the [D-Brigade] or [DigiPolice]
//!       trait and a play cost of 4 or less among them without paying the cost. Trash the rest.
//! [Inherited] (none)
//! [Security] Reveal the top 3 cards of your deck. Add 1 card with the [D-Brigade] or [DigiPolice]
//!   trait among them to the hand. Return the rest to the top of the deck. Then, place this card in
//!   the battle area.
//! Q&A: (no official Q&A).
//!
//! Whole-card ownership. The A8 ＜Delay＞ option shape (BT15-096 template):
//!
//! References: §16-17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_096::ADD_PICK;
use crate::decision::prompt::catalog::bt16_096::DELAY_GATE;
use crate::decision::prompt::catalog::bt16_096::DELAY_PLAY_PICK;

/// A card with the [D-Brigade] or [DigiPolice] TRAIT (TRAIT = `base_traits`, NOT attribute).
fn brigade_or_police(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt16_096::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt16_096::TRAIT_EXACT_2.matches(&d)
}

/// [D-Brigade]/[DigiPolice] with a current play cost of 4 or less — the ＜Delay＞ play candidate.
fn brigade_or_police_le4(d: &impl CardTraits) -> bool {
    (d.is_digimon_card() || d.is_tamer_card()) && brigade_or_police(d) && d.is_play_cost_at_most(4)
}

fn reveal_add_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckTop,
        |ctx, batch| {
            let selected = pick_cards_from_revealed_where(
                ctx,
                &ctx.revealed(&batch.clone()),
                brigade_or_police,
                1,
                1,
                &ADD_PICK,
            )?;
            if selected.is_empty() {
                return return_then_place(ctx, batch);
            }
            Ok(Outcome::then_sequence(
                vec![Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: selected,
                }],
                move |ctx, _| return_then_place(ctx, batch),
            ))
        },
    ))
}

fn return_then_place(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let to_top_offsets = ctx
        .revealed(&batch.clone())
        .iter()
        .map(|card| card.offset)
        .collect();
    Ok(Outcome::Sequence(vec![
        Op::ReturnRevealed {
            batch,
            to_top_offsets,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

const DELAY_REVEAL_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::reveal(
                ctx.controller,
                3,
                RevealRemainder::Trash,
                |ctx, batch| {
                    let selected = ctx.for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &ctx.revealed(&batch.clone()),
                            brigade_or_police_le4,
                            0,
                            1,
                            &DELAY_PLAY_PICK,
                        ),
                    )?;
                    let mut ops = Vec::new();
                    if let Some(&offset) = selected.first() {
                        ops.push(Op::PlayRevealedCard {
                            batch: batch.clone(),
                            offset,
                            trigger_on_play: true,
                            enters_suspended: false,
                        });
                    }
                    ops.push(Op::TrashRevealed { batch });
                    Ok(Outcome::Sequence(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-096",
    name: "警視庁生活安全部サイバー犯罪課捜査第11係デジモン犯罪対策チーム",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::DIGIPOLICE],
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
                "[Security] Reveal the top 3 cards of your deck. Add 1 card with the [D-Brigade] or [DigiPolice] trait among them to the hand. Return the rest to the top of the deck. Then, place this card in the battle area.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つカード1枚を手札に加える。残りはデッキの上に戻す。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方卡組最上面翻開3張卡片。將其中1張擁有「D-旅團」/「數對」特徵的卡片加入手牌。其餘卡片放回卡組上面。之後，將此卡片放置在戰鬥區。",
                "【安防】翻开我方卡组最上方的3张卡牌。将其中1张拥有“D-旅团”/“数码部队”特征的卡牌加入手牌。剩余的卡牌放回到卡组最上方。此后，将此卡牌置于战斗区。",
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [D-Brigade] or [DigiPolice] trait among them to the hand. Return the rest to the top of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つカード1枚を手札に加える。残りはデッキの上に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「D-旅團」/「數對」特徵的卡片加入手牌。其餘卡片放回卡組上面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“D-旅团”/“数码部队”特征的卡牌加入手牌。剩余的卡牌放回到卡组最上方。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞・Reveal the top 3 cards of your deck. You may play 1 card with the [D-Brigade] or [DigiPolice] trait and a play cost of 4 or less among them without paying the cost. Trash the rest.",
                "【メイン】≪ディレイ≫・自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【主要】《延遲》・從我方卡組最上面翻開3張卡片。其中1張擁有「D-旅團」/「數對」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。廢除其餘卡片。",
                "【主要】《延迟》\n·翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“D-旅团”/“数码部队”特征且登场费用不高于4的卡牌。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_add_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_REVEAL_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static POLICE: CardDef = CardDef {
        number: "T-POL",
        name: "Policemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static BRIGADE5: CardDef = CardDef {
        number: "T-BR5",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8), // > 4 → NOT a ＜Delay＞ play candidate
        traits: &[crate::TypeTrait::D_BRIGADE],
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
    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &POLICE, &BRIGADE5, &FILLER, &BLACK3])
    }

    // [Main]: reveal 3 → add 1 DigiPolice → rest to deck top → place in battle.
    #[test]
    fn main_adds_one_rest_to_top_and_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B3")); // black §4-22
        g.players[0].hand = vec!["BT16-096".into()];
        // The unexposed bottom prefix must remain below the returned cards.
        g.players[0].deck = vec![
            "T-B3".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-POL".into(),
        ];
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
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-POL".to_string()),
            "DigiPolice added to hand"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "fillers back on top"
        );
        assert_eq!(c.players[0].deck, ["T-B3", "T-FILL", "T-FILL"]);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-096")),
            "the Option placed in battle"
        );
    }

    // ＜Delay＞ (a later turn): reveal 3, play a ≤cost-4 DigiPolice free, trash the rest.
    #[test]
    fn delay_plays_le4_brigade_police() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        let mut opt = inst(1, "BT16-096").with_effect_placement();
        opt.entered_turn = 4; // placed a PRIOR turn (lock cleared)
        g.players[0].battle.push(opt);
        // deck top→bottom: POLICE (cost 3, playable), BRIGADE5 (cost 8, NOT a candidate), FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-BR5".into(), "T-POL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "Delay owns the revealed cards before the play choice"
                    );
                    assert_eq!(e.game().players[0].trash, vec![CARD.number.to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-POL")),
            "the ≤cost-4 DigiPolice played for free"
        );
        // The rest (Brigade5 cost 8 + Filler) were trashed.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BR5"),
            "the > cost-4 Brigade trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the filler trashed"
        );
    }

    // [Security]: same reveal-add + place in battle.
    #[test]
    fn security_reveals_and_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-B3")); // p1 attacker
        g.players[0].security = vec!["BT16-096".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-POL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-POL".to_string()),
            "[Security] added the DigiPolice"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-096")),
            "[Security] placed the Option in p0's battle area"
        );
    }
    #[test]
    fn delay_cost_and_play_are_separate_choices_and_options_are_not_playable() {
        static TAMER: CardDef = CardDef {
            number: "T-POL-TAMER88",
            name: "Police Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::DIGIPOLICE],
            ..CardDef::EMPTY
        };
        for pay in [false, true] {
            for play in [false, true] {
                let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 5;
                g.next_iid = 30;
                let mut delay = inst(1, CARD.number).with_effect_placement();
                delay.entered_turn = 4;
                g.players[0].battle.push(delay);
                g.players[0].deck = vec![
                    CARD.number.into(),
                    FILLER.number.into(),
                    TAMER.number.into(),
                ];
                let mut e = Engine::new(g, &reg);
                assert_eq!(
                    e.act(Action::ActivateMain { iid: 1 }),
                    StepResult::AwaitDecision
                );
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::Optional { .. }
                ));
                let mut result = e.answer_choice(Answer::Bool(pay));
                if pay {
                    assert_eq!(result, StepResult::AwaitDecision);
                    let DecisionKind::ChooseCards { options, min, .. } =
                        &e.decision().unwrap().kind
                    else {
                        panic!("play choice");
                    };
                    assert_eq!(*min, 0);
                    assert_eq!(options, &vec![TAMER.number.to_string()]);
                    assert!(e.game().players[0].deck.is_empty());
                    result = e.answer_choice(Answer::Indices(if play { vec![0] } else { vec![] }));
                }
                assert_eq!(result, StepResult::Idle);
                let g = e.committed();
                assert_eq!(g.players[0].battle.iter().any(|i| i.iid == 1), !pay);
                assert_eq!(
                    g.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number)),
                    pay && play
                );
                assert_eq!(g.players[0].deck.len(), if pay { 0 } else { 3 });
                assert_eq!(
                    g.players[0].trash.len(),
                    if pay { if play { 3 } else { 4 } } else { 0 }
                );
                assert!(g.players[0].hand.is_empty());
            }
        }
    }
}
