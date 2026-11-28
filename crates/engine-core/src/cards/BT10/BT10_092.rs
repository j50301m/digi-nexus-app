//! BT10-092 Nene Amano（天野ネネ） — Black Tamer, play cost 3, [General]/[Twilight].
//! Effect:
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Knightmon] or [DeadlyAxemon] in
//!     its name or [Twilight] in its traits among them to your hand. Place the rest at the bottom of
//!     your deck in any order.
//!   [Opponent's Turn] All of your Digimon with [DarkKnightmon] in their names or [Twilight] in their
//!     traits gain ＜Blocker＞.
//!   [On Deletion] Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Q&A references: Q2023.

use crate::card_query::catalog::bt10_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_092::ADD_PROMPT;

/// "[Knightmon] or [DeadlyAxemon] in its name OR [Twilight] in its traits" (any card type).
fn add_predicate(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_CONTAINS_KNIGHTMON)
        || r.matches_name(&query::NAME_CONTAINS_DEADLYAXEMON)
        || r.matches_trait(&query::TRAIT_EXACT_TWILIGHT)
}

/// `[Opponent's Turn]` grant recipient: [DarkKnightmon] in name OR [Twilight] in traits.
fn blocker_recipient(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
        || crate::card_query::catalog::bt10_092::TRAIT_EXACT_TWILIGHT.matches(&d)
}
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, add_predicate, &ADD_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-092",
    name: "天野ネネ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::GENERAL, crate::TypeTrait::TWILIGHT],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(blocker_recipient),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 2 memory.",
                "【消滅時】メモリー+2。",
                "【消滅時】記憶體+2。",
                "【消灭时】内存值+2。",
            ),
        },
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Knightmon] or [DeadlyAxemon] in its name or [Twilight] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「ナイトモン」か「デッドリーアックスモン」を含むか特徴に「トワイライト」を持つカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張名稱包含「騎士獸」或「致命巨斧獸」或擁有「Twilight」特徵的卡片加入手牌。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“骑士兽”或“致命巨斧兽”，或拥有“黑军”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回卡组最下方。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    }]))
                },
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TWILIGHT_DIGI: CardDef = CardDef {
        number: "T-TWI",
        name: "Twimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static KNIGHT: CardDef = CardDef {
        number: "T-KN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] deleter that deletes a chosen battle card (Digimon OR Tamer — Either side).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // delete the Tamer at iid 2 directly (the test pre-places it).
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn on_play_reveals_and_adds_matching() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-092".into()];
        // tail = top: revealed 4 = KNIGHT(o0), FILL, FILL, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-KN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-KN".to_string()),
            "Knightmon added to hand"
        );
    }

    #[test]
    fn opponent_turn_grants_blocker_to_matching() {
        let reg = Registry::new(vec![&CARD, &TWILIGHT_DIGI, &PLAIN]);
        let mut g = game();
        g.turn = 1; // opponent's turn → Nene's [Opponent's Turn] is live
        g.players[0].battle.push(on_field(1, "BT10-092")); // Nene (p0)
        g.players[0].battle.push(on_field(2, "T-TWI")); // Twilight → gets ＜Blocker＞
        g.players[0].battle.push(on_field(3, "T-PLAIN")); // no match → no ＜Blocker＞
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "Twilight Digimon has ＜Blocker＞ on the opponent's turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "non-matching Digimon has no ＜Blocker＞"
        );
    }

    #[test]
    fn on_deletion_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &DEL]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-DEL")); // deleter
        g.players[0].battle.push(on_field(2, "BT10-092")); // Nene (deleted by the [Main])
        let before = crate::memory_from(&g, 0);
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
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "Nene was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            2,
            "On Deletion gained 2 memory"
        );
    }

    // [Security]: play this Tamer without paying its memory cost.
    #[test]
    fn security_plays_this_card_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK92",
            name: "Atkmon92",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-ATK92"));
        g.players[1].security = vec!["BT10-092".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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

            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-092")),
            "Nene Amano was played from security"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem,
            "played without paying its memory cost"
        );
    }
}
