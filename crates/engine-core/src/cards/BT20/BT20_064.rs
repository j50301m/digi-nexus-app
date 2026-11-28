//! BT20-064 Loogamon（ルガモン） — Digimon / Purple·Red / Lv.3 / DP 1000 / play 3 /
//!   digivolve Red,Yellow 1 from Lv.2 / Rookie / Virus / [Dark Animal]/[X Antibody]/[SoC]/[SEEKERS].
//! [Special Digivolution Condition]
//!   [Digivolve] [Bowmon] or Lv.2 w/[SEEKERS] trait: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [SoC] or [SEEKERS] trait and
//!     1 [Eiji Nagasumi] among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: (none) — per-group add follows the reveal-add-two convention (BT15-055).

use crate::card_query::catalog::bt20_064 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_064::GROUP_SOC_SEEKERS;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_064::GROUP_EIJI_NAGASUMI;

use crate::decision::prompt::catalog::bt20_064::ADD_PICK;

/// "a card with the [SoC] or [SEEKERS] trait" (any card type).
fn soc_or_seekers(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt20_064::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt20_064::TRAIT_EXACT_2.matches(&d)
}

/// "1 [Eiji Nagasumi]" — a card named Eiji Nagasumi (the [Eiji Nagasumi] Tamer; name-contains §A7).
fn is_eiji(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let trait_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, soc_or_seekers);
            let eiji_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, is_eiji);
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_SOC_SEEKERS.clone()),
                    eligible: trait_offsets,
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_EIJI_NAGASUMI.clone()),
                    eligible: eiji_offsets,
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

pub static CARD: CardDef = CardDef {
    number: "BT20-064",
    name: "ルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL cross-colour req: two single-colour OR-lines (red Lv.2 OR yellow Lv.2), cost 1.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Bowmon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("バウモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[SEEKERS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
        crate::TypeTrait::SEEKERS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [SoC] or [SEEKERS] trait and 1 [Eiji Nagasumi] among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「SoC」/「シーカーズ」を持つカード1枚と「永住瑛士」1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「SoC」/「追尋者」特徵的卡片和1張「永住瑛士」加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“SoC”/“SEEKERS”特征的卡牌和1张“永住瑛士”加入手牌。剩余的卡牌放回到卡组最下方。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOC: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static EIJI: CardDef = CardDef {
        number: "T-EIJI",
        name: "永住瑛士",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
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
    static BOWMON: CardDef = CardDef {
        number: "T-BOW",
        name: "バウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 (SoC + Eiji + filler) → add the SoC card and the Eiji, filler to bottom.
    #[test]
    fn on_play_adds_soc_and_eiji() {
        let reg = Registry::new(vec![&CARD, &SOC, &EIJI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-064".into()];
        // top 3 (offset 0..2): SOC, EIJI, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-EIJI".into(), "T-SOC".into()];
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
                .any(|card| card.number() == &"T-SOC".to_string()),
            "added the SoC card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-EIJI".to_string()),
            "added the Eiji Nagasumi Tamer"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the filler returned to the deck"
        );
    }

    // Only the SoC is revealed → add it; the Eiji group is empty (auto 0).
    #[test]
    fn on_play_adds_only_available_kind() {
        let reg = Registry::new(vec![&CARD, &SOC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-064".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-SOC".into()];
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
                .any(|card| card.number() == &"T-SOC".to_string()),
            "added the only available SoC card"
        );
    }

    #[test]
    fn special_lines_and_xantibody_trait() {
        let _reg = Registry::new(vec![&CARD, &BOWMON]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("バウモン") && d.cost == 0),
            "the [Bowmon] special line is cost 0"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.level == Some(2) && d.traits == ["シーカーズ"] && d.cost == 0),
            "the Lv.2 w/[SEEKERS] special line is cost 0"
        );
        // §4-24 — the printed cross-colour line is two single-colour OR-lines (red Lv.2 + yellow Lv.2),
        // not a single both-colour requirement.
        assert!(
            CARD.digivolve.iter().all(|d| d.colors.len() <= 1),
            "no `&[Red, Yellow]` AND line — dual req is two single-colour OR-lines"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody trait uses the hyphen canonical form"
        );
    }

    // inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_grants_2000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-064", "T-CAR"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 2000,
            "+2000 on your turn"
        );
    }
    // "Add 1 [SoC]/[SEEKERS] and 1 [Eiji Nagasumi]-name" over one reveal where a card eligible for BOTH slots sits on
    // TOP of the deck — the position a greedy pick grabs first. With a [SoC]/[SEEKERS]-only card right
    // behind it the reveal supports a max matching of 2 ("add as many as possible", the
    // Q1798-family read), so the one-card answer is an under-add the engine must re-ask,
    // and the two-card answer must land both cards in hand.
    #[test]
    fn overlap_reveal_forces_max_matching_adds() {
        static OV_DUAL: CardDef = CardDef {
            number: "T-OVDUAL",
            name: "永住瑛士",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            traits: &[crate::TypeTrait::SOC],
            ..CardDef::EMPTY
        };
        static OV_SAFE: CardDef = CardDef {
            number: "T-OVSAFE",
            name: "Safemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            traits: &[crate::TypeTrait::SOC],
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
        g.players[0].hand = vec!["BT20-064".into()];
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

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
