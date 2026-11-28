//! BT16-073 Mummymon（マミーモン） — Digimon / Purple / Lv.5 / DP 6000 / play 6 / digivolve Purple 3 from Lv.4 /
//!   Ultimate / Virus / [Undead].
//! [Effect]
//!   ＜Retaliation＞
//!   [On Play] ＜Draw 2＞ and trash 2 cards in your hand.
//!   [On Deletion] From your trash and without paying the cost, you may play 1 Tamer card with
//!     [Myotismon] in its text and without the same name as any of your Tamers.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2660 — same as BT16-072's Q2659: when 2 copies are deleted at once and both [On Deletion]
//!   trigger, the 2nd can't play a Tamer with the same name as the one the 1st played (the
//!   distinct-name constraint is re-read live).
//!
//! - ＜Retaliation＞ = printed `Property::Retaliation` (§16-21).
//! - effect[0] `[On Play]`: ＜Draw 2＞ then trash 2 cards in your hand (forced; §1-3-2 when the hand
//!   has fewer than 2 after drawing).
//! - effect[1] `[On Deletion]`: the SHARED [`card_bt16_072::myotismon_text_tamer_on_deletion`] body
//!   (Q2659/Q2660 distinct-name handled there by re-reading the live board).

use crate::cards::card_bt16_072::myotismon_text_tamer_on_deletion;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_073::TRASH_TWO_PICK;

fn on_play_draw_trash(ctx: &Ctx) -> RunResult {
    // ＜Draw 2＞ is step 1; the trash picks from the hand it produced.
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            if hand.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // "trash 2" — forced when fewer than 2 (auto-resolves), else the player picks exactly 2.
            let picks = ctx.pick_from_cards_prompt(hand, 2, 2, &TRASH_TWO_PICK)?;
            if picks.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: picks,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-073",
    name: "マミーモン",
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
    traits: &[crate::TypeTrait::UNDEAD],
    properties: &[Property::Retaliation],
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
                "[On Play] ＜Draw 2＞ and trash 2 cards in your hand.",
                "【登場時】≪2ドロー≫し、自分の手札を2枚破棄する。",
                "【登場時】《2抽》，並廢除我方手牌2張。",
                "【登场时】《抽2张卡》，并丢弃我方的2张手牌。",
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
                run: |ctx| on_play_draw_trash(ctx),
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

    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MYO_TAMER: CardDef = CardDef {
        number: "BT16-089",
        name: "アルケニモン＆マミーモン",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: ＜Draw 2＞ then trash 2 cards in your hand (net hand unchanged here).
    #[test]
    fn on_play_draws_two_then_trashes_two() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-073".into()];
        g.players[0].deck = vec![
            "T-FIL".into(),
            "T-FIL".into(),
            "T-FIL".into(),
            "T-FIL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Started with 1 (Mummymon, -1 played) + drew 2 = 2, then trashed 2 = 0 in hand.
        assert_eq!(c.players[0].hand.len(), 0, "drew 2 then trashed 2");
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FIL").count(),
            2,
            "2 trashed from hand"
        );
    }

    // [On Deletion]: the shared box plays a [Myotismon]-text Tamer from trash for free.
    #[test]
    fn on_deletion_plays_myotismon_tamer() {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-073"]));
        g.players[0].trash = vec!["BT16-089".into()];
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
        let reg = Registry::new(vec![&CARD, &MYO_TAMER, &KILLER]);
        g.players[1].battle.push(inst(10, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-089")),
            "the [Myotismon]-text Tamer was played from trash"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): "＜Draw 2＞ and trash 2" may not offer a card that is still in the
    // deck — neither player, the deck's owner included, may look there. The draw is step 1; with an
    // empty hand step 2 finds nothing to trash even though the deck is full.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FIL".into(), "T-FIL".into()];
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT16-073".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_draw_trash(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }
}
