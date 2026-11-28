//! BT7-107 Calling From the Darkness（ヤミからの呼び声） — Purple Option, play cost 1.
//! Effect: [Main] Delete 1 of your Digimon. Then, return up to 2 purple Digimon cards from your trash
//!         to your hand.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - `[Main]` (`ActiveAt::Hand`): two sequential clauses.
//!   1. "Delete 1 of your Digimon" — a mandatory labeled pick (no candidate ⇒ the whole effect is a
//!      no-op: nothing to delete, and the "Then" return reads the SAME trash either way).
//!   2. "Then, return up to 2 purple Digimon cards from your trash to your hand" — a labeled "up to N"
//!      MASS pick (label only, no yes/no gate) over the LIVE trash, run as the continuation of the
//!      delete. Q1673: the just-deleted Digimon (now really in the trash) is a valid
//!      return target. The old run rebuilt that trash by hand — the deleted instance's stack
//!      (bottom→top) then its links, minus §4-21 tokens — and indexed into the reconstruction; a
//!      deletion stopped by immunity or a would-be-deleted prevention left the real trash shorter,
//!      and every index then named a different card (or none). Q1674:
//!      a returned Digimon's [On Deletion] triggers but can't activate (the card left the trash first)
//!      — handled naturally by the engine: [On Deletion] is enqueued by the delete and resolves after
//!      `MoveToHand` has already pulled the card out.
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_107::DELETE_PICK;
use crate::decision::prompt::catalog::bt7_107::RETURN_PICK;

fn is_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Purple)
}

fn calling_from_the_darkness(ctx: &Ctx) -> RunResult {
    // (1) Delete 1 of your Digimon (mandatory).
    let Some(del) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DELETE_PICK)? else {
        // No Digimon to delete — the "Then" still reads the same trash it would have.
        return return_up_to_two_purple(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: del }],
        |ctx, _applied| return_up_to_two_purple(ctx),
    ))
}

/// "Then, return up to 2 purple Digimon cards from your trash to your hand" — a labeled "up to 2"
/// mass pick (no yes/no gate) over the trash the delete REALLY left, so both the
/// candidate list and the indices `Op::MoveToHand` uses are the ones the player saw.
fn return_up_to_two_purple(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_purple_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let picks = ctx.pick_from_cards_prompt(opts, 0, 2, &RETURN_PICK)?;
    let indices: Vec<usize> = picks
        .iter()
        .filter_map(|&j| cands.get(j).map(|(idx, _)| *idx))
        .collect();
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-107",
    name: "ヤミからの呼び声",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] Delete 1 of your Digimon. Then, return up to 2 purple Digimon cards from your trash to your hand.",
                "【メイン】自分のデジモン1体を消滅させる。その後、自分のトラッシュから、紫のデジモンカード2枚までを手札に戻す。",
                "【主要】消滅我方1隻數碼寶貝。之後，從我方廢卡區中，將至多2張紫色的數碼寶貝卡放回手牌。",
                "【主要】消灭我方场上的1只数码宝贝。此后，从我方的废弃区中，将最多2张紫色数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| calling_from_the_darkness(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Digimon — the §4-22 source AND a deletable/returnable Digimon.
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A red Digimon in the trash — NOT a purple-Digimon return candidate.
    // A purple Digimon that can't be deleted by effects (§15-1-3) — the delete is a no-op, so its
    // cards never reach the trash.
    static PURPLE_UNDELETABLE: CardDef = CardDef {
        number: "T-PURI",
        name: "Ironpurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_pctx| {
                vec![Modifier::Immune(Immunity::DeletionByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple Option in the trash — NOT a Digimon, so not a candidate.
    static P_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Purpleopt",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Blocked step 1: the chosen Digimon can't be deleted by effects, so nothing joins the
    // trash and the return offers only what is really in it. Answering the LAST option — the player
    // reaching for the card the delete was supposed to put there — returns the real trash card. The
    // old run offered a reconstructed trash whose extra entry indexed past the end of the real one,
    // so that pick moved nothing at all.
    #[test]
    fn a_blocked_delete_leaves_the_trash_indices_alone() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &PURPLE_UNDELETABLE, &RED, &P_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-107".into()];
        g.players[0].battle.push(inst(1, &["T-PURI"])); // immune to effect deletion
        g.players[0].trash = vec!["T-PUR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { options, .. } => e.answer_choice(Answer::Indices(
                    options.len().checked_sub(1).into_iter().collect(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the deletion immunity held — the Digimon is still on the board"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUR"),
            "the return moved the card the player actually saw, got hand {:?} trash {:?}",
            c.players[0].hand,
            c.players[0].trash
        );
    }

    // [Main]: delete a purple Digimon, then return 2 purple Digimon from the (post-delete) trash —
    // one already in the trash + the just-deleted one (Q1673). The purple Option / red Digimon are
    // not candidates.
    #[test]
    fn main_deletes_then_returns_including_just_deleted() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &RED, &P_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-107".into()];
        g.players[0].battle.push(inst(1, &["T-PUR"])); // the Digimon to delete (→ trash, returnable)
        // Pre-existing trash: a purple Digimon (returnable), a red Digimon + purple Option (not).
        g.players[0].trash = vec!["T-PUR".into(), "T-RED".into(), "T-POPT".into()];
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
                // delete pick (sole own Digimon, iid 1).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                // return pick: exactly the two purple Digimon (the pre-existing one + the deleted one).
                DecisionKind::ChooseCards { options, max, .. } => {
                    assert_eq!(max, 2);
                    assert_eq!(
                        options.iter().filter(|c| *c == "T-PUR").count(),
                        2,
                        "two purple Digimon"
                    );
                    assert!(
                        !options.iter().any(|c| c == "T-RED" || c == "T-POPT"),
                        "non-purple-Digimon excluded"
                    );
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "own purple Digimon deleted"
        );
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-PUR").count(),
            2,
            "both purple Digimon returned"
        );
        // The red Digimon + purple Option remain in the trash.
        assert!(c.players[0].trash.iter().any(|x| x == "T-RED"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-POPT"));
    }

    // [Main]: declining the "up to 2" return (pick nothing) still deletes the Digimon.
    #[test]
    fn main_deletes_and_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-107".into()];
        g.players[0].battle.push(inst(1, &["T-PUR"]));
        g.players[0].trash = vec!["T-RED".into()]; // no pre-existing purple Digimon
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])), // return nothing
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "deleted");
        // The just-deleted purple Digimon is now in the trash (not returned).
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PUR"),
            "deleted card sits in trash"
        );
    }

    // [Security]: the revealed card returns to its owner's hand.
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-RED"]));
        g.players[0].security = vec!["BT7-107".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(e.committed().players[0].hand.iter().any(|x| x == "BT7-107"));
    }
}
