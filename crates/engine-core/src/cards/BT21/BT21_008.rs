//! BT21-008 Elizamon（エリザモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Reptile]/[LIBERATOR].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Reptile] or [Dragonkin]
//!         trait and 1 card with the [LIBERATOR] trait among them to the hand. Return the rest to the
//!         bottom of the deck.
//! Inherited: [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1
//!            memory.
//! Security: (none)
//! Q&A: Q4520 — on a security check, a [Security] effect resolves first; for other simultaneous
//!      triggers, the turn player's resolve first (informative — no special wiring here).
//!
//! - effect `[On Play]`: reveal the top 3, a single `ChooseGrouped` with TWO disjoint groups (group A =
//!   a [Reptile]/[Dragonkin] card, group B = a [LIBERATOR] card; each min 1 / max 1, forced when one
//!   matches, an absent group adds nothing). Chosen offsets → hand, the rest → deck BOTTOM (one
//!   the owned reveal batch) — the BT21-047 idiom.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt21_008::GROUP_REPTILE_DRAGONKIN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt21_008::GROUP_LIBERATOR;

use crate::decision::prompt::catalog::bt21_008::REVEAL_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_REPTILE_DRAGONKIN.clone()),
                    eligible: eligible_where(&|d| {
                        crate::card_query::catalog::bt21_008::TRAIT_EXACT_1.matches(&d)
                            || crate::card_query::catalog::bt21_008::TRAIT_EXACT_2.matches(&d)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_LIBERATOR.clone()),
                    eligible: eligible_where(&|d| {
                        crate::card_query::catalog::bt21_008::TRAIT_EXACT_3.matches(&d)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_on_opp_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-008",
    name: "エリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Reptile] or [Dragonkin] trait and 1 card with the [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「爬虫類型」/「竜人型」を持つカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「爬蟲類型」/「龍人型」特徵的卡片和1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“爬虫类型”/“龙人型”特征的卡牌和1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REPTILE: CardDef = CardDef {
        number: "T-REP",
        name: "Reptilemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static LIB: CardDef = CardDef {
        number: "T-LIB",
        name: "Libmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: 1 - c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_adds_reptile_and_liberator() {
        let reg = Registry::new(vec![&CARD, &REPTILE, &LIB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-008".into()];
        // top 3 (tail = top): REPTILE(o0), LIB(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-LIB".into(), "T-REP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-REP"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-LIB"));
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string()),
            "rest → deck bottom"
        );
    }

    #[test]
    fn inherited_gains_memory_on_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-008", "T-CAR"])); // carrier with Elizamon buried
        g.players[0].battle.push(inst(2, &["T-TRSH"]));
        g.players[1].security = vec!["T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        assert_eq!(
            e.committed().memory,
            4,
            "gained 1 memory on opponent's security removal"
        );
    }
    // "Add 1 [Reptile]/[Dragonkin] and 1 [LIBERATOR]" over one reveal where a card eligible for BOTH slots sits on
    // TOP of the deck — the position a greedy pick grabs first. With a [Reptile]/[Dragonkin]-only card right
    // behind it the reveal supports a max matching of 2 ("add as many as possible", the
    // Q1798-family read), so the one-card answer is an under-add the engine must re-ask,
    // and the two-card answer must land both cards in hand.
    #[test]
    fn overlap_reveal_forces_max_matching_adds() {
        static OV_DUAL: CardDef = CardDef {
            number: "T-OVDUAL",
            name: "Dualmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
            ..CardDef::EMPTY
        };
        static OV_SAFE: CardDef = CardDef {
            number: "T-OVSAFE",
            name: "Safemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            traits: &[crate::TypeTrait::REPTILE],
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
        g.players[0].hand = vec!["BT21-008".into()];
        // offset 0 = deck top = the LAST element: the dual first, the safe card second.
        g.players[0].deck = vec!["T-OVFILL".into(), "T-OVSAFE".into(), "T-OVDUAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
