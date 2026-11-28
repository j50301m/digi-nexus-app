//! BT20-063 Ghostmon（ゴースモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 /
//!   digivolve Purple 0 from Lv.2 / Rookie / Data / [Ghost]/[LIBERATOR].
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Ghost] trait and 1 card with
//!     the [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [On Deletion] Gain 1 memory.
//! [Security] (none)
//! Q&A: (none) — the per-group add follows the reveal-add-two convention (BT15-055): a card matching
//!   BOTH traits could satisfy either group but is added at most once; groups are independent.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_063::GROUP_GHOST;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_063::GROUP_LIBERATOR;

use crate::decision::prompt::catalog::bt20_063::ADD_PICK;

/// "a card with the [Ghost] trait" (any card type; base_traits folds rule traits, §A7).
fn ghost(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt20_063::TRAIT_EXACT_1.matches(&d)
}
/// "a card with the [LIBERATOR] trait".
fn liberator(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt20_063::TRAIT_EXACT_2.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let ghost_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, ghost);
            let lib_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, liberator);
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_GHOST.clone()),
                    eligible: ghost_offsets,
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_LIBERATOR.clone()),
                    eligible: lib_offsets,
                    min: 1,
                    max: 1,
                },
            ];
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?;
            Ok(Outcome::Sequence(vec![
                Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: to_hand_offsets,
                },
                Op::ReturnRevealed {
                    batch,
                    to_top_offsets: Vec::new(),
                },
            ]))
        },
    ))
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-063",
    name: "ゴースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Ghost] trait and 1 card with the [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ゴースト型」を持つカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「幽靈型」特徵的卡片和1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“幽灵型”特征的卡牌和1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GHOST: CardDef = CardDef {
        number: "T-GHOST",
        name: "バケモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static LIB: CardDef = CardDef {
        number: "T-LIB",
        name: "Libmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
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
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: reveal 3 (Ghost + LIBERATOR + filler) → add both, filler to the deck bottom.
    #[test]
    fn on_play_adds_ghost_and_liberator() {
        let reg = Registry::new(vec![&CARD, &GHOST, &LIB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-063".into()];
        // top 3 (offset 0..2): GHOST, LIB, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-LIB".into(), "T-GHOST".into()];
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
                DecisionKind::ChooseGrouped { .. } => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert!(e.game().players[0].hand.is_empty());
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GHOST".to_string()),
            "added the Ghost card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LIB".to_string()),
            "added the LIBERATOR card"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the filler returned to the deck"
        );
    }

    // Only a [Ghost] is revealed → add it; the LIBERATOR group is empty (auto 0).
    #[test]
    fn on_play_adds_only_available_kind() {
        let reg = Registry::new(vec![&CARD, &GHOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-063".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-GHOST".into()];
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GHOST".to_string()),
            "added the only available Ghost card"
        );
    }

    // inherited [On Deletion]: buried Ghostmon's host is deleted → gain 1 memory.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-063", "T-HOST"], true)); // 5000 host, Ghostmon under
        g.players[1].battle.push(inst(2, &["T-ATK"], false)); // 8000 attacker
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted by the 8000 attacker"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            1,
            "[On Deletion] gained 1 memory"
        );
    }
    // "Add 1 [Ghost] and 1 [LIBERATOR]" over one reveal where a card eligible for BOTH slots sits on
    // TOP of the deck — the position a greedy pick grabs first. With a [Ghost]-only card right
    // behind it the reveal supports a max matching of 2 ("add as many as possible", the
    // Q1798-family read), so the one-card answer is an under-add the engine must re-ask,
    // and the two-card answer must land both cards in hand.
    #[test]
    fn overlap_reveal_forces_max_matching_adds() {
        static OV_DUAL: CardDef = CardDef {
            number: "T-OVDUAL",
            name: "Dualmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
            ..CardDef::EMPTY
        };
        static OV_SAFE: CardDef = CardDef {
            number: "T-OVSAFE",
            name: "Safemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            traits: &[crate::TypeTrait::GHOST],
            ..CardDef::EMPTY
        };
        static OV_FILL: CardDef = CardDef {
            number: "T-OVFILL",
            name: "Fillermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OV_DUAL, &OV_SAFE, &OV_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-063".into()];
        // offset 0 = deck top = the LAST element: the dual first, the safe card second.
        g.players[0].deck = vec!["T-OVFILL".into(), "T-OVSAFE".into(), "T-OVDUAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // The dual alone: both groups "look" satisfied, but the reveal
                        // supports two adds — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-card under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVDUAL".to_string()),
            "the dual-eligible card was added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVSAFE".to_string()),
            "the second slot's card was added too"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVFILL".to_string()),
            "the filler went back to the deck"
        );
    }
}
