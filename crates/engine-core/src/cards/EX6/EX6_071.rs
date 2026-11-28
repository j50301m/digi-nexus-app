//! EX6-071 Pandemonium Lost（パンデモニウムロスト） — Purple Option, play cost 6.
//! [Effect]
//!   [Main] If your opponent has 5 or more cards in their hand, they trash 1 card in their hand.
//!     Then, delete 1 of your opponent's Digimon with as high or higher a level as the number of
//!     cards in their hand.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effect.
//! Q&A: Q3821 — the "Then, delete …" part runs REGARDLESS of whether the "if 5 or more" condition
//!   was met (even with < 5 hand, delete a Digimon with level ≥ the opponent's hand count).
//!
//! Whole-card ownership. Boxes:
//! - effect[0] `[Main]` / effect[1] `[Security]` (one shared body):
//!   (1) IF the opponent has ≥ 5 hand cards, they trash 1 (chooser = opponent,
//!   `pick_zone_cards_for` → `Op::TrashFromHand`). This is MANDATORY when ≥ 5 (no "may").
//!   (2) THEN delete 1 opponent Digimon whose level ≥ the opponent's hand count AT THE TIME OF THE
//!   DELETE (Q3821), using a continuation after the trash resolves. The delete target is a single
//!   labeled pick over `opponent_digimon().min_level(threshold)` → `Op::Delete`.
//! - A level-LESS Digimon (Lv.-) has no level and so never satisfies "level ≥ N" (`min_level` on the
//!   board `Filter` matches only `def.level.is_some_and(|lv| lv >= f)`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_071::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_071::OPP_TRASH_PICK;

fn main_effect(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    fn delete_by_hand_count(ctx: &Ctx) -> RunResult {
        let opp = 1 - ctx.controller;
        let threshold = ctx.game.hand_len(opp).min(u8::MAX as usize) as u8;
        if let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(threshold),
            false,
            &DELETE_PICK,
        )? {
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        } else {
            Ok(Outcome::Nothing)
        }
    }

    if ctx.game.hand_len(opp) >= 5 {
        let opp_pick = ctx.pick_zone_cards_for_prompt(
            opp,
            opp,
            CardZone::Hand,
            CardFilter::any(),
            1,
            1,
            &OPP_TRASH_PICK,
        )?;
        if let picks @ [_, ..] = opp_pick.as_slice() {
            return Ok(Outcome::then_sequence(
                vec![Op::TrashFromHand {
                    player: opp,
                    indices: picks.to_vec(),
                }],
                |ctx, _applied| delete_by_hand_count(ctx),
            ));
        }
    }
    delete_by_hand_count(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-071",
    name: "パンデモニウムロスト",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(6),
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
                "[Main] If your opponent has 5 or more cards in their hand, they trash 1 card in their hand. Then, delete 1 of your opponent's Digimon with as high or higher a level as the number of cards in their hand.",
                "【メイン】相手の手札が5枚以上なら、相手は相手の手札を1枚破棄する。その後、相手の手札の枚数以上のLv.の相手のデジモン1体を消滅させる。",
                "【主要】若對方手牌在5張以上，對方廢除對方手牌1張。之後，消滅對方1隻Lv.在對方手牌張數以上的數碼寶貝。",
                "【主要】若对方持有5张或更多手牌，则对方丢弃其1张手牌。此后，消灭对方1只Lv.数值为对方手牌张数或更高的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx), // "[Security] Activate this card's [Main] effect."
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // An opponent Lv.6 Digimon (deletable when the threshold ≤ 6).
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // An opponent Lv.3 Digimon (only deletable when the threshold ≤ 3).
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A level-LESS opponent Digimon (never matches "level ≥ N").
    static OPP_LEVELLESS: CardDef = CardDef {
        number: "T-OL",
        name: "OppLessmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple field Digimon for the user — satisfies the §4-22 colour requirement to use the
    // purple Option (only player 1's Digimon are ever delete candidates, so it never interferes).
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security] (effect index 1): checked off an opponent's attack, the same [Main] body runs from
    // the DEFENDER's seat against the attacking player.
    #[test]
    fn security_trashes_then_deletes_by_hand_count() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP6, &OPP3]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-O6"])); // the Lv.6 attacker
        g.players[1].battle.push(inst(2, &["T-O3"])); // a Lv.3 — below the threshold
        g.players[1].hand = vec!["T-FILL".into(); 6]; // ≥5 → they trash 1, leaving 5
        g.players[0].security = vec!["EX6-071".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]), // the opponent's own hand card to trash
                Answer::Iids(vec![1]),    // the Lv.6 delete target
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 5, "the opponent trashed 1 card");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the Lv.6 (≥ the post-trash hand count) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the Lv.3 was never a candidate"
        );
    }

    // Opponent has ≥ 5 hand → they trash 1 (hand 6 → 5); the delete threshold is the POST-trash count
    // 5, so the Lv.6 (≥ 5) is deletable and the Lv.3 (< 5) is NOT offered.
    #[test]
    fn opp_ge5_trashes_then_deletes_by_post_trash_count() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP6, &OPP3, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-071".into()];
        g.players[0].battle.push(inst(1, &["T-MINE"])); // §4-22: a purple field card to use the Option
        g.players[1].hand = vec!["T-FILL".into(); 6]; // 6 ≥ 5 → trash 1 → 5
        g.players[1].battle.push(inst(10, &["T-O6"])); // Lv.6 ≥ 5 → deletable
        g.players[1].battle.push(inst(11, &["T-O3"])); // Lv.3 < 5 → excluded
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_delete_options = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // opp trashes
                DecisionKind::ChooseDigimon { options, .. } => {
                    saw_delete_options = true;
                    assert_eq!(e.game().players[1].hand.len(), 5, "trash resolved first");
                    assert_eq!(
                        e.game().players[1].trash.len(),
                        1,
                        "card reached trash first"
                    );
                    assert_eq!(
                        options,
                        vec![10],
                        "only the Lv.6 (≥ post-trash count 5) is deletable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_delete_options, "the delete pick was offered");
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 5, "opponent trashed 1 (6 → 5)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.3 survived"
        );
    }

    // Q3821: opponent has < 5 hand → NO trash, but the delete STILL runs; threshold = the (unchanged)
    // hand count. Hand 3 → the Lv.3 (≥ 3) is deletable, and no ChooseCards (trash) is offered.
    #[test]
    fn opp_lt5_no_trash_but_delete_still_runs() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP3, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-071".into()];
        g.players[0].battle.push(inst(1, &["T-MINE"])); // §4-22: a purple field card to use the Option
        g.players[1].hand = vec!["T-FILL".into(); 3]; // 3 < 5 → no trash; threshold 3
        g.players[1].battle.push(inst(11, &["T-O3"])); // Lv.3 ≥ 3 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_trash = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    saw_trash = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_trash,
            "opponent hand < 5 → no trash pick (Q3821: the delete still runs)"
        );
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 3, "opponent hand unchanged");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.3 was deleted at threshold 3"
        );
    }

    // A level-LESS opponent Digimon is never a delete candidate (level ≥ N is unsatisfiable). With
    // opp hand 0, threshold 0 — a leveled Digimon (Lv.3 ≥ 0) is deletable, the level-less is not.
    #[test]
    fn levelless_never_deletable() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP_LEVELLESS, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-071".into()];
        g.players[0].battle.push(inst(1, &["T-MINE"])); // §4-22: a purple field card to use the Option
        g.players[1].hand = vec![]; // 0 < 5 → no trash; threshold 0
        g.players[1].battle.push(inst(10, &["T-OL"])); // level-less → excluded
        g.players[1].battle.push(inst(11, &["T-O3"])); // Lv.3 ≥ 0 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![11], "only the leveled Digimon is a candidate");
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-less Digimon survived"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.3 was deleted"
        );
    }
}
