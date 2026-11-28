//! BT8-106 Senbon Dokkān（千本爆砕） — Black Option, play cost 9.
//! Effect: [Main] Reveal the top 3 cards of your deck. You may play any number of Digimon cards with
//!         [Mamemon] in their names whose play costs add up to 15 or less among them without paying
//!         their memory costs. Delete 1 of your opponent's Digimon with a memory cost of 6 or less
//!         for each Digimon played with this effect. Trash the remaining cards.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.

use crate::card_query::catalog::bt8_106 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_106::DELETE_PICK;
use crate::decision::prompt::catalog::bt8_106::PLAY_PICK;

/// "a Digimon card with [Mamemon] in its name" — the play-from-revealed candidate (alias-aware, so a
/// "(Rule) Name: Also treated as [Mamemon]" card like Thundermon qualifies via `also_named`).
fn mamemon_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_MAMEMON)
}

fn main_senbon(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Pick a subset of the revealed [Mamemon] Digimon (0..=N). Q1786: any number, including
            // none. The pick primitive enforces only COUNT, so the play-cost SUM ≤ 15 is re-validated
            // here; an over-cap answer re-invokes the pick (the rejected answer is consumed, the next
            // one is read).
            let chosen_offsets: Vec<DeckOffset> = loop {
                // Ruling 57 (1): a card with NO play cost cannot be an ADDEND of a play-cost total
                // (Q856, Q2807), so it is not a candidate at all.
                let picked = ctx.for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        |r| mamemon_digimon(r) && r.play_cost().exists(),
                        0,
                        reveal.len().min(u8::MAX as usize) as u8,
                        &PLAY_PICK,
                    ),
                )?;
                let sum: CardNumber<i32> = picked
                    .iter()
                    .filter_map(|&o| revealed_at(&reveal, o))
                    .map(|r| r.play_cost())
                    .sum();
                if sum.matches(|s| s <= 15) {
                    break picked;
                }
            };
            let plays: Vec<Op> = Simultaneous::PlayWithoutPaying {
                sources: chosen_offsets
                    .into_iter()
                    .map(|offset| PlaySource::Revealed {
                        batch: batch.clone(),
                        offset,
                    })
                    .collect(),
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            }
            .into_ops();
            if plays.is_empty() {
                return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
            }
            Ok(Outcome::then_sequence(plays, move |ctx, applied| {
                // "Delete 1 of your opponent's Digimon with a play cost of 6 or less for EACH Digimon
                // played" — one labeled single-pick per play that really entered (Q1787: play cost),
                // each a DISTINCT target, chosen on the board the plays left.
                let played = applied.played().len();
                let reveal = ctx.revealed(&batch);
                let mut chosen: Vec<Iid> = Vec::new();
                for _ in 0..played {
                    let pool: Vec<Iid> = ctx
                        .game
                        .legal(
                            ctx.registry,
                            &Filter::opponent_digimon().max_play_cost(6),
                            p,
                        )
                        .into_iter()
                        .filter(|iid| !chosen.contains(iid))
                        .collect();
                    if pool.is_empty() {
                        break;
                    }
                    let pick = ctx.with_revealed(
                        &reveal,
                        ctx.pick_from_iids_prompt(pool, 1, 1, &DELETE_PICK),
                    )?;
                    if let Some(iid) = pick.first().cloned() {
                        chosen.push(iid);
                    }
                }
                let mut ops = Simultaneous::Delete { targets: chosen }.into_ops();
                ops.push(Op::TrashRevealed { batch });
                Ok(Outcome::Sequence(ops))
            }))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-106",
    name: "千本爆砕",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(9),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Reveal the top 3 cards of your deck. You may play any number of Digimon cards with [Mamemon] in their names whose play costs add up to 15 or less among them without paying their memory costs. Delete 1 of your opponent's Digimon with a memory cost of 6 or less for each Digimon played with this effect. Trash the remaining cards.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の名称に「マメモン」を含むデジモンカードを登場コスト合計15までコストを支払わずに登場できる。この効果で登場したデジモン1体につきコスト6以下の相手のデジモン1体を消滅させる。残ったカードは破棄する。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中名稱包含「豆豆獸」的數碼寶貝在登場消耗值合計15以內不需耗費消耗值即可登場。每有1隻以此效果登場的數碼寶貝就消滅對方1隻登場消耗值6以下的數碼寶貝。廢除其餘卡片。",
                "【主要】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中登场费用合计最多15，且名称中包含“豆豆兽”的数码宝贝卡牌。通过此效果登场的数码宝贝每有1只，消灭对方1只费用不高于6的数码宝贝。丢弃剩余的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_senbon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_senbon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Mamemon] Digimon, play cost 6.
    static MAME6: CardDef = CardDef {
        number: "T-M6",
        name: "マメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // Another [Mamemon] Digimon, play cost 11 (BanchoMamemon-ish) — name CONTAINS "Mamemon".
    static MAME11: CardDef = CardDef {
        number: "T-M11",
        name: "バンチョーマメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A non-Mamemon Digimon among the reveal (gets trashed).
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon with play cost ≤ 6 (a delete target) and one > 6 (not a target).
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: reveal 3 [M6, M11, OTHER]; play both Mamemon (6 + 11 = 17 > 15 NOT ok → play just M6),
    // delete 1 opponent ≤6-cost Digimon, trash the unplayed (M11 + OTHER).
    // Here we choose only M6 (cost 6 ≤ 15): 1 play → 1 delete; M11 + OTHER trashed.
    #[test]
    fn main_plays_one_mamemon_deletes_one_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &BLK, &MAME6, &MAME11, &OTHER, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BLK")); // §4-22 black colour
        g.players[0].hand = vec!["BT8-106".into()];
        // deck top (tail) → revealed offset 0 = M6, offset 1 = M11, offset 2 = OTHER.
        g.players[0].deck = vec!["T-OTH".into(), "T-M11".into(), "T-M6".into()];
        g.players[1].battle.push(inst(10, "T-O6")); // a ≤6-cost delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // play pick: choose only the M6 candidate (index 0 of the candidate list).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // delete pick: the cost-6 opponent.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // M6 was played to p0's field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-M6")),
            "the chosen Mamemon was played for free"
        );
        // The opponent's ≤6-cost Digimon was deleted (1 play → 1 delete).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "1 opponent ≤6-cost deleted"
        );
        // The unplayed revealed cards (M11, OTHER) went to the TRASH.
        assert!(c.players[0].trash.iter().any(|x| x == "T-M11"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-OTH"));
    }

    // [Main]: play BOTH Mamemon when their printed costs sum ≤ 15 (M6 + a cost-5 Mamemon) → 2 plays,
    // 2 deletes.
    #[test]
    fn main_plays_two_mamemon_when_sum_within_15() {
        static MAME5: CardDef = CardDef {
            number: "T-M5",
            name: "メタルマメモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLK, &MAME6, &MAME5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[0].hand = vec!["BT8-106".into()];
        // revealed: offset0 = M6, offset1 = M5, offset2 = OPP6 (a non-controlled card, just a filler
        // Digimon that's NOT Mamemon → trashed).
        g.players[0].deck = vec!["T-O6".into(), "T-M5".into(), "T-M6".into()];
        g.players[1].battle.push(inst(10, "T-O6"));
        g.players[1].battle.push(inst(11, "T-O6"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // play pick: choose BOTH Mamemon candidates (indices 0 and 1; sum 6 + 5 = 11 ≤ 15).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = *options.first().expect("a delete target");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Both Mamemon played.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-M6"))
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-M5"))
        );
        // 2 plays → 2 opponent ≤6-cost Digimon deleted.
        assert!(c.players[1].battle.is_empty(), "2 deletes for 2 plays");
    }

    // [Main]: an over-cap subset (6 + 11 = 17 > 15) is rejected — the play pick re-raises.
    #[test]
    fn main_rejects_over_cap_play_subset() {
        let reg = Registry::new(vec![&CARD, &BLK, &MAME6, &MAME11, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[0].hand = vec!["BT8-106".into()];
        g.players[0].deck = vec!["T-BLK".into(), "T-M11".into(), "T-M6".into()]; // reveal M6, M11, BLK
        g.players[1].battle.push(inst(10, "T-O6"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Choose BOTH Mamemon (6 + 11 = 17 > 15) → rejected, still awaiting the play pick.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision,
            "over-cap subset re-raises the pick"
        );
        // Nothing was played / deleted yet.
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-M6"))
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no delete while pending"
        );
    }

    // [Security]: activates the [Main] (reveal + play Mamemon + delete + trash).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLK, &MAME6, &OTHER, &OPP6]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-BLK")); // p1 attacker
        g.players[0].security = vec!["BT8-106".into()]; // p0 security
        // p0's deck top reveals: offset0 = M6, offset1 = OTHER, offset2 = OTHER.
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into(), "T-M6".into()];
        g.players[1].battle.push(inst(10, "T-O6")); // a ≤6-cost delete target on p1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play M6
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // [Security] played M6 for p0 and deleted the p1 ≤6-cost Digimon.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-M6")),
            "[Security] activated [Main] — Mamemon played"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6-cost opponent was deleted"
        );
    }
}
