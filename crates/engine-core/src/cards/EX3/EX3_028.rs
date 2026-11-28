//! EX3-028 Patamon（パタモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 yellow card with [Angel], [Cherub],
//!         [Throne], [Authority], [Seraph], or [Virtue] in one of its traits and 1 card with
//!         [Four Great Dragons] in its traits among them to your hand. Place the rest at the bottom
//!         of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q3403, Q3404.

use crate::card_query::catalog::ex3_028 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_028::GROUP_YELLOW_ANGEL;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_028::GROUP_FOUR_GREAT_DRAGONS;

use crate::decision::prompt::catalog::ex3_028::REVEAL_PROMPT;

/// Group A: 「特徴に「天使型」を含む黄のカード」 — a yellow card (printed colour, read off-deck)
/// whose traits contain the 天使型 fragment (大天使型, 智天使型 … all count).
fn yellow_angel_family(d: &impl CardTraits) -> bool {
    d.printed_colors().contains(&Color::Yellow) && d.matches_trait(&query::TRAIT_CONTAINS_ANGEL)
}

/// Group B: "1 card with [Four Great Dragons] in its traits".
fn four_great_dragons(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_028::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top (deck `Vec` tail).
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group_a: Vec<DeckOffset> = revealed_offsets_where(&reveal, yellow_angel_family);
            let group_b: Vec<DeckOffset> = revealed_offsets_where(&reveal, four_great_dragons);
            // "Add as many as possible" (Q3404) → each present group is FORCED to 1 (min == max).
            let mut groups: Vec<RevealGroup> = Vec::new();
            if !group_a.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_YELLOW_ANGEL.clone()),
                    eligible: group_a,
                    min: 1,
                    max: 1,
                });
            }
            if !group_b.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_FOUR_GREAT_DRAGONS.clone()),
                    eligible: group_b,
                    min: 1,
                    max: 1,
                });
            }
            let to_hand_offsets = if groups.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-028",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 yellow card with [Angel], [Cherub], [Throne], [Authority], [Seraph], or [Virtue] in one of its traits and 1 card with [Four Great Dragons] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「天使型」を含む黄のカードと特徴に「四大竜」を持つカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中含有「天使型」特徵黃色的卡片和擁有「四大龍」特徵的卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张特征中包含“天使型”的黄色卡牌和1张拥有“四大龙”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL: CardDef = CardDef {
        number: "T-ANGEL",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FGD: CardDef = CardDef {
        number: "T-FGD",
        name: "ゴッドドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: top 4 = [Angel(top), FGD, fill, fill] → add BOTH the yellow Angel and the FGD card
    // (Q3404 — must add as many as possible), the two fillers to the deck bottom.
    #[test]
    fn on_play_adds_both_groups() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &FGD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"]));
        g.players[0].hand = vec!["EX3-028".into()];
        // Deck tail = top: offset0 = T-ANGEL, offset1 = T-FGD, offset2/3 = fillers.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FGD".into(),
            "T-ANGEL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANGEL".to_string()),
            "yellow Angel added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string()),
            "[Four Great Dragons] added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the two non-matching fillers went to the deck bottom"
        );
    }

    // [On Play]: only a FGD card among the top 4 (no yellow Angel) → still add that 1 card (Q3403).
    #[test]
    fn on_play_adds_only_present_group() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &FGD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"]));
        g.players[0].hand = vec!["EX3-028".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FGD".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string()),
            "the sole FGD match added"
        );
    }
}
