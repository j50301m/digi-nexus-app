//! BT13-074 PrinceMamemon（プリンスマメモン） — Digimon / Black / Lv.6 / DP 11000 / play 11 / digivolve Black 3 from Lv.5
//! Traits: Mutant · Form Mega · Attribute Data
//! [Effect] [On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Digimon
//!   card that has [Mamemon] in its name and a play cost of 10 or less among them without paying the
//!   cost. Trash the rest.
//!   [All Turns] All of your Digimon with [Mamemon] in their names or the [Royal Knight] trait gain
//!   ＜Jamming＞ and ＜Reboot＞.
//! [Inherited] (none)
//! [Security] (none)

use crate::card_query::catalog::bt13_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_074::PLAY_GATE;

/// A [Mamemon]-name Digimon with a play cost of 10 or less (the reveal-play target).
fn mamemon_le10(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && d.matches_name(&query::NAME_CONTAINS_MAMEMON)
        && d.is_play_cost_at_most(10)
}

/// A field Digimon with [Mamemon] in its name OR the [Royal Knight] trait (the persistent grant scope).
fn mamemon_or_royal_knight(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_name(&query::NAME_CONTAINS_MAMEMON)
            || crate::card_query::catalog::bt13_074::TRAIT_EXACT_1.matches(&d))
}

fn reveal_play_mamemon(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let picked = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(ctx, &reveal, mamemon_le10, 0, 1, &PLAY_GATE),
            )?;
            let mut ops: Vec<Op> = picked
                .into_iter()
                .map(|offset| Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                })
                .collect();
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-074",
    name: "プリンスマメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Digimon card that has [Mamemon] in its name and a play cost of 10 or less among them without paying the cost. Trash the rest.",
            "【登場時】【進化時】自分のデッキを上から3枚オープンする。その中の名称に「マメモン」を含む登場コスト10以下のデジモンカード1枚をコストを支払わずに登場できる。残りは破棄する。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。其中1張名稱包含「豆豆獸」登場消耗值10以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张名称中包含“豆豆兽”且登场费用不高于10的数码宝贝卡牌。剩余的卡牌丢弃。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_mamemon(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_mamemon(ctx),
            },
        ),
    ],
    // [All Turns] all your [Mamemon]-name / [Royal Knight] Digimon (incl. self) gain ＜Jamming＞ + ＜Reboot＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(mamemon_or_royal_knight),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Jamming),
                Modifier::Keyword(Property::Reboot),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MAMEMON: CardDef = CardDef {
        number: "T-MAME",
        name: "マメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static BIG_MAME: CardDef = CardDef {
        number: "T-BMAME",
        name: "ビッグマメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13), // play cost > 10 → never playable by the reveal
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal a Mamemon (cost ≤10) + fillers → play it free, trash the rest.
    #[test]
    fn on_play_plays_mamemon_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &MAMEMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-074".into()];
        // tail = top: reveal MAMEMON(o0), FILL(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-MAME".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "reveal precedes the play question"
                    );
                    assert!(e.events().iter().any(|event| matches!(event,
                        ClientEvent::Revealed { cards, .. } if cards.len() == 3)));
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let events = e.events();
        let played = events
            .iter()
            .position(|event| {
                matches!(event,
            ClientEvent::Played { card, .. } if card.card.as_deref() == Some("T-MAME"))
            })
            .unwrap();
        let rest = events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::DeckTop,
                        to: Zone::Trash,
                        ..
                    }
                )
            })
            .unwrap();
        assert!(
            played < rest,
            "finish the public-slot play before trashing the rest"
        );
        assert!(!events.iter().any(|event| matches!(event,
            ClientEvent::Moved { to: Zone::Hand, cards, .. }
                if cards.iter().flatten().any(|card| card == "T-MAME"))));
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MAME")),
            "a [Mamemon] was played free from the revealed cards"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest was trashed"
        );
    }

    // A revealed [Mamemon] with play cost > 10 is NOT playable (offer no play; trash all).
    #[test]
    fn high_cost_mamemon_not_playable() {
        let reg = Registry::new(vec![&CARD, &BIG_MAME, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-074".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-BMAME".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BMAME")),
            "the cost-13 [Mamemon] was not playable"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BMAME"),
            "it was trashed with the rest"
        );
    }

    // [All Turns]: grant ＜Jamming＞ + ＜Reboot＞ to a [Mamemon] and a [Royal Knight], not to others.
    #[test]
    fn grants_jamming_reboot_to_mamemon_and_royal_knight() {
        let reg = Registry::new(vec![&CARD, &MAMEMON, &RK, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-074"])); // PrinceMamemon (self matches [Mamemon])
        g.players[0].battle.push(inst(2, &["T-MAME"])); // [Mamemon] name
        g.players[0].battle.push(inst(3, &["T-RK"])); // [Royal Knight] trait
        g.players[0].battle.push(inst(4, &["T-OTH"])); // neither
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "self ＜Jamming＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "self ＜Reboot＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "[Mamemon] ＜Jamming＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 3, Property::Reboot),
            "[Royal Knight] ＜Reboot＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Jamming),
            "non-matching gets nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Reboot),
            "non-matching gets nothing"
        );
    }

    // box1 [When Digivolving]: digivolving into BT13-074 also fires the shared reveal/play handler.
    #[test]
    fn when_digivolving_plays_mamemon_and_trashes_rest() {
        static HOST5: CardDef = CardDef {
            number: "T-HOST5",
            name: "T-HOST5",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MAMEMON, &FILL, &HOST5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-074".into()];
        g.players[0].battle.push(inst(1, &["T-HOST5"]));
        // Normal digivolve draws 1 first (§8-1-3), consuming the deck's own top (a filler); the
        // reveal-3 that follows then sees MAMEMON(o0), FILL(o1), FILL(o2).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MAME".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MAME")),
            "a [Mamemon] was played free from the revealed cards"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest was trashed"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT13-074"));
    }
}
