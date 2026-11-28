//! BT16-072 Arukenimon（アルケニモン） — Digimon / Purple / Lv.5 / DP 6000 / play 6 / digivolve Purple 3 from Lv.4 /
//!   Ultimate / Virus / [Dark Animal].
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] Reveal the top 5 cards of your deck. Trash 2 purple cards among them. Return the rest to
//!     the bottom of the deck.
//!   [On Deletion] From your trash and without paying the cost, you may play 1 Tamer card with
//!     [Myotismon] in its text and without the same name as any of your Tamers.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2659 — when 2 copies of this Digimon are deleted at the same time and BOTH [On Deletion]
//!   effects trigger, you CANNOT use the 2nd to play a Tamer with the same name as the one the 1st
//!   played (the constraint is re-read live, so the 1st-played Tamer is now "one of your Tamers").
//!
//! - effect[0] `[On Play]`: reveal top 5; trash UP TO 2 purple cards (mandatory for the purple cards
//!   present, §1-3-2 — at most 2); return the rest to the deck BOTTOM (the owned batch return).
//!
//! References: §16-3.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt16_072::GROUP_TRASH_PURPLE;

use crate::decision::prompt::catalog::bt16_072::PLAY_TAMER_PICK;
use crate::decision::prompt::catalog::bt16_072::REVEAL_TRASH_PICK;

/// "a Tamer card with [Myotismon] in its text" (owned here, reused by BT16-073). The card-type gate
/// is the CARD's requirement; the text question is [`crate::has_myotismon_in_text`], where the audit
/// can see its allowlist.
pub fn is_myotismon_text_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && crate::card_query::catalog::bt16_072::TEXT_MYOTISMON.matches(d)
}

/// THE shared `[On Deletion]` body for BT16-072 / BT16-073: from your trash, you may play 1
/// [Myotismon]-text Tamer WITHOUT the same name as any of your Tamers, for free. Re-reads the live
/// board so a same-name Tamer just played (Q2659/Q2660) is excluded.
pub fn myotismon_text_tamer_on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "without the same name as any of your Tamers" — the board's same-name question against
    // each field Tamer (§15-12-2 renames fold in; aliases count, §2-3-1; 完全同一名称 makes two
    // cards printing one collision name different names).
    let own_tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                is_myotismon_text_tamer(&d)
                    && !own_tamers
                        .iter()
                        .any(|t| ctx.game.shares_name_with_card(ctx.registry, t, d))
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .for_play(
            p,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_TAMER_PICK),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(index, _)) = cands.get(j) else {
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
}

/// A purple card (the [On Play] trash filter).
fn purple(d: &impl CardFacts) -> bool {
    d.printed_colors().contains(&Color::Purple)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        5,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let eligible = revealed_offsets_where(&reveal, purple);
            let want = eligible.len().min(2) as u8;
            let selected = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_TRASH_PURPLE.clone()),
                    eligible,
                    min: want,
                    max: want,
                }],
                &REVEAL_TRASH_PICK,
            )?;
            let mut ops = Vec::new();
            if !selected.is_empty() {
                ops.push(Op::TrashSelectedRevealed {
                    batch: batch.clone(),
                    offsets: selected,
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-072",
    name: "アルケニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 5 cards of your deck. Trash 2 purple cards among them. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から5枚オープンする。その中の紫のカード2枚を破棄する。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開5張卡片。廢除其中2張紫色卡片。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的5张卡牌。丢弃其中的2张紫色卡牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] From your trash and without paying the cost, you may play 1 Tamer card with [Myotismon] in its text and without the same name as any of your Tamers.",
                "【消滅時】自分のトラッシュから、同じ名称の自分のテイマーがいない、「ヴァンデモン」の記述があるテイマーカード1枚を、コストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張我方場上沒有相同名稱、有記載「吸血魔獸」的馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张名称与我方场上的驯兽师不同，且记述有“吸血魔兽”的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| myotismon_text_tamer_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_FILLER: CardDef = CardDef {
        number: "T-RF",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Myotismon]-text Tamer (by number — mirrors BT16-089 in the predicate).
    static MYO_TAMER: CardDef = CardDef {
        number: "BT16-089",
        name: "アルケニモン＆マミーモン",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER_MYO_TAMER: CardDef = CardDef {
        number: "BT8-093",
        name: "及川悠紀夫",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 5 (2 purple + 3 red) → trash the 2 purple, return the rest to deck bottom.
    #[test]
    fn on_play_trashes_two_purple_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &RED_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-072".into()];
        // deck top→down: P3, P3, RF, RF, RF (offsets 0..4).
        g.players[0].deck = vec![
            "T-RF".into(),
            "T-RF".into(),
            "T-RF".into(),
            "T-P3".into(),
            "T-P3".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { groups, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "public cards are owned before selection"
                    );
                    let pick: Vec<usize> = groups
                        .first()
                        .map(|g| g.eligible.clone())
                        .unwrap_or_default();
                    resume_with_reveal_order(&mut e, Answer::Indices(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!e.events().iter().any(|event| matches!(event,
            ClientEvent::Moved { to: Zone::Hand, cards, .. }
                if cards.iter().flatten().any(|card| card == PURPLE3.number))));
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-P3").count(),
            2,
            "2 purple trashed"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-RF"),
            "the red fillers returned to deck bottom"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-P3"),
            "no purple returned to deck"
        );
    }

    // [On Deletion]: play a [Myotismon]-text Tamer from trash for free; a Tamer whose name already
    // matches one of your field Tamers is excluded.
    #[test]
    fn on_deletion_plays_myotismon_tamer_distinct_name() {
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (deletion on their turn)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        // p0's Arukenimon on the field + a field Tamer named "Yukio Oikawa" (so the same-name trash
        // copy is excluded; only "Arukenimon & Mummymon" is playable).
        g.players[0].battle.push(inst(1, &["BT16-072"]));
        g.players[0].battle.push(inst(2, &["BT8-093"])); // field "Yukio Oikawa" Tamer
        g.players[0].trash = vec!["BT16-089".into(), "BT8-093".into()]; // BT8-093 excluded by name
        // A p1 [Main] killer deletes the Arukenimon (firing [On Deletion]).
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MYO_TAMER, &OTHER_MYO_TAMER, &KILLER]);
        g.players[1].battle.push(inst(10, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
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
            let d = e.decision().expect("d");
            let kind = d.kind.selection_kind().clone();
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
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the distinct-name Tamer (Arukenimon & Mummymon) is offered.
                    assert_eq!(
                        options.len(),
                        1,
                        "the same-name 'Yukio Oikawa' trash Tamer is excluded"
                    );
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-089")),
            "the [Myotismon]-text Tamer was played from trash"
        );
    }

    // predicate sanity: BT16-089 / BT8-093 / EX10-065 are [Myotismon]-text Tamers; a plain Tamer isn't.
    #[test]
    fn myotismon_text_predicate() {
        assert!(is_myotismon_text_tamer(&MYO_TAMER));
        assert!(is_myotismon_text_tamer(&OTHER_MYO_TAMER));
        static PLAIN_TAMER: CardDef = CardDef {
            number: "T-PT",
            name: "Plainamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        assert!(!is_myotismon_text_tamer(&PLAIN_TAMER));
        assert!(
            !is_myotismon_text_tamer(&HOST),
            "a Digimon is never a Tamer candidate"
        );
    }
}
