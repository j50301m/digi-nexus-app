//! BT7-105 Pride Memory Boost!（プライド・メモリーブースト！！） — Black Option, play cost 4.
//! Effect: [Main] Reveal the top 3 cards of your deck. You may play 1 black Digimon card with a play
//!         cost of 4 or less among them without paying its memory cost. Trash the remaining cards.
//!         Then, place this card in your battle area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_105::PLAY_PICK;

fn black_digimon_le4(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.printed_colors().contains(&Color::Black) && d.is_play_cost_at_most(4)
}

fn main_body(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            // "You may play 1 … among them" — the gate is offered only when one exists.
            let chosen: Vec<DeckOffset> = if !reveal.iter().any(black_digimon_le4) {
                Vec::new()
            } else {
                ctx.for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        black_digimon_le4,
                        0,
                        1,
                        &PLAY_PICK,
                    ),
                )?
            };
            let mut ops: Vec<Op> = chosen
                .into_iter()
                .map(|offset| Op::PlayRevealedCardWithPayment {
                    batch: batch.clone(),
                    offset,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    enters_suspended: false,
                })
                .collect();
            ops.push(Op::TrashRevealed { batch }); // "Trash the remaining cards."
            // "Then, place this card in your battle area." (always — Q1670)
            Ok(Outcome::then_sequence(ops, |_ctx, _applied| {
                Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
            }))
        },
    ))
}

use crate::decision::prompt::catalog::bt7_105::DELAY_GATE;

const DELAY_GAIN_TWO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-105",
    name: "プライド・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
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
                "[Main] Reveal the top 3 cards of your deck. You may play 1 black Digimon card with a play cost of 4 or less among them without paying its memory cost. Trash the remaining cards. Then, place this card in your battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の黒の登場コスト4以下のデジモンカード1枚をコストを支払わずに登場できる。残ったカードは破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。其中1張黑色登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于4的黑色数码宝贝卡牌。丢弃剩余的卡牌。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.) ・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリーを+2する。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌并发动以下效果。此效果无法在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_GAIN_TWO_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black Digimon with play cost 3 — the play-from-revealed target; also a §4-22 black source.
    static BLACK3: CardDef = CardDef {
        number: "T-BK3",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A black Digimon with play cost 6 — NOT a legal target (cost > 4); a §4-22 source.
    static BLACK6: CardDef = CardDef {
        number: "T-BK6",
        name: "Bigblackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // printed DP so a FILLER-topped field attacker isn't trashed by §17-1-3-2-1
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: reveal 3 (a black ≤4 on top), opt in → play it free; the other 2 revealed are trashed;
    // the Option is placed in the battle area.
    #[test]
    fn main_plays_black_le4_trashes_rest_and_places() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &BLACK6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-105".into()];
        g.players[0].battle.push(inst(1, &["T-BK6"])); // a black source for §4-22
        // deck top→down: T-BK3 (playable), T-FILL, T-BK6. (`Vec` tail = top.)
        g.players[0].deck = vec!["T-BK6".into(), "T-FILL".into(), "T-BK3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BK3")),
            "the black ≤4 Digimon was played from the revealed cards"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "remaining revealed trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BK6"),
            "remaining revealed trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-105")),
            "the Option was placed in the battle area"
        );
    }

    // Q1670: declining (or no legal target) still places the Option; all revealed cards are trashed.
    #[test]
    fn main_declines_still_places_and_trashes_all() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-105".into()];
        g.players[0].battle.push(inst(1, &["T-BK3"])); // black source for §4-22
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-BK3".into()]; // a playable on top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline the play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-FILL" || *x == "T-BK3")
                .count(),
            3,
            "all revealed trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-105")),
            "still placed in the battle area (Q1670)"
        );
    }

    // ＜Delay＞: a placed Option (prior turn) → trash it, gain 2.
    #[test]
    fn delay_trashes_and_gains_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(inst(1, &["BT7-105"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "trashed by ＜Delay＞"
        );
        assert_eq!(c.memory, 2, "gained 2 memory");
    }

    // [Security]: place the Option in the owner's battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT7-105".into()];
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
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-105")),
            "placed in battle from security"
        );
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(inst(1, &["BT7-105"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT7-105"));
        assert_eq!(c.memory, 0, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
