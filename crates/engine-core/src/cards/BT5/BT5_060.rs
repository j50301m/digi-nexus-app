//! BT5-060 Monitamon（モニタモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [CRT], Data.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Look at the top card of your deck.
//!         [On Deletion] Reveal 3 cards from the top of your deck. You may play 1 [Monitamon]
//!         among them without paying its memory cost. Place the remaining cards at the bottom of
//!         your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[On Play]` privately inspects the top card in place and waits for acknowledgement.
//!   Q1337: no public reveal, zone movement, or change to its face-down state.
//! - `[On Deletion]` (M-D): reveal 3, optionally play 1 [Monitamon] among them for free (fires its
//!   [On Play]), the rest to the deck bottom — `common::reveal_then_play_one(ctx, 3, false,
//!   is_monitamon)` (`rest_to_hand: false` = deck bottom; the helper's optional "you may play" is
//!   labeled).

use crate::card_query::catalog::bt5_060 as query;
use crate::cards::prelude::*;

fn is_monitamon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_MONITAMON)
}

// [On Play] Look at the top card of your deck (Q1337: it stays on top).
fn on_play_look(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::InspectOwnTop {
        zone: CardZone::Deck,
        prompt: crate::decision::prompt::catalog::bt5_060::INSPECT_TOP.clone(),
    }]))
}

// [On Deletion] Reveal 3, may play 1 [Monitamon] for free, rest to deck bottom.
fn on_deletion_reveal_play(ctx: &Ctx) -> RunResult {
    reveal_then_play_one(ctx, 3, RevealRest::DeckBottom, false, is_monitamon, |_| {
        Ok(Outcome::Sequence(Vec::new()))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-060",
    name: "モニタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CRT],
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
                "[On Play] Look at the top card of your deck.",
                "【登場時】自分のデッキの1番上のカードを確認する。",
                "【登場時】確認我方卡組最上面的卡片。",
                "【登场时】确认我方卡组最上方的1张卡牌。",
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
                "[On Deletion] Reveal 3 cards from the top of your deck. You may play 1 [Monitamon] among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
                "【消滅時】自分のデッキの上から3枚オープンする。その中の「モニタモン」1枚をコストを支払わずに登場できる。残ったカードは好きな順番でデッキの下に戻す。",
                "【消滅時】從我方卡組最上面翻開3張卡片。其中1張「顯示器獸」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
                "【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中的1张“显示屏兽”。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| on_play_look(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_reveal_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] look: the top card stays on top (no reorder, no hand add) — Q1337.
    #[test]
    fn on_play_look_leaves_deck_unchanged() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT5-060".into()];
        // top = tail.
        g.players[0].deck = vec!["T-F".into(), "BT5-060".into(), "T-F".into()];
        g.ensure_card_ids();
        let deck_before = g.players[0].deck.clone();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let inspection = e.decision().unwrap().prompt.inspection.as_ref().unwrap();
        assert_eq!(inspection.zone, CardZone::Deck);
        assert_eq!(inspection.cards.len(), 1);
        assert_eq!(inspection.cards[0].card, "T-F");
        assert!(!inspection.cards[0].unavailable);
        assert!(inspection.cards[0].option_index.is_none());
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(
                event,
                ClientEvent::Revealed { .. }
                    | ClientEvent::SecurityChecked { .. }
                    | ClientEvent::Moved {
                        from: Zone::DeckTop,
                        ..
                    }
            )),
            "a private look is not a public reveal or a move"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck, deck_before,
            "deck order unchanged (looked-at card stays on top)"
        );
        assert!(c.players[0].hand.is_empty(), "nothing added to hand");
    }

    // [On Deletion] reveal-3 play Monitamon: a deleted Monitamon reveals 3, plays a revealed
    // Monitamon for free, rest to deck bottom.
    #[test]
    fn on_deletion_plays_a_revealed_monitamon() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's Monitamon in battle
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT5-060"], true)); // suspended ⇒ attackable
        // p0's deck top 3 (tail-first): Monitamon(o0), F(o1), F(o2).
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "BT5-060".into()];
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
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
                // reveal_then_play_one's optional "you may play" pick: choose the Monitamon (idx 0).
                DecisionKind::ChooseCards { max: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // the original Monitamon was deleted
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT5-060")),
            "a revealed Monitamon was played for free"
        );
    }
}
