//! BT9-046 Kokuwamon (X Antibody)（コクワモンX抗体） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie,
//! [Machine]/[X Antibody], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Kokuwamon]
//!         [On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with
//!         [Insectoid] or [Machine] in its traits and 1 [X Antibody] among them to your hand. Place
//!         the rest at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1841, Q1842, Q1843.

use crate::card_query::catalog::bt9_046 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_046::GROUP_INSECTOID_OR_MACHINE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_046::GROUP_X_ANTIBODY;

use crate::decision::prompt::catalog::bt9_046::REVEAL_PROMPT;

/// "[Insectoid] or [Machine] in its traits" — the trait-string group (rule-trait aware, any type).
fn insectoid_or_machine(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt9_046::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt9_046::TRAIT_EXACT_2.matches(&d)
}

/// A card whose NAME is exactly [X Antibody] (alias-aware §2-3-1-1; Q1841 — NOT the trait).
fn is_x_antibody_name(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_X_ANTIBODY)
}

fn reveal_add(ctx: &Ctx) -> RunResult {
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
                    label: GroupLabel::Text(GROUP_INSECTOID_OR_MACHINE.clone()),
                    eligible: eligible_where(&insectoid_or_machine),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_X_ANTIBODY.clone()),
                    eligible: eligible_where(&is_x_antibody_name),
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

pub static CARD: CardDef = CardDef {
    number: "BT9-046",
    name: "コクワモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Kokuwamon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("コクワモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Insectoid] or [Machine] in its traits and 1 [X Antibody] among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「昆虫型」か「マシーン型」を持つカードと「X抗体」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中擁有「昆蟲型」或「機械型」特徵的卡片和「X抗體」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“昆虫型”或“机械型”特征的卡牌和1张“X抗体”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Machine]-trait Digimon for group A.
    static MACH: CardDef = CardDef {
        number: "T-MACH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (named exactly "X抗体").
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A filler with neither criterion.
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KOKU: CardDef = CardDef {
        number: "T-KOKU",
        name: "コクワモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolving onto a base Kokuwamon (the X-Antibody line) reveals the top 3
    // and adds 1 [Machine]-trait card AND 1 [X Antibody] (both present) to hand.
    #[test]
    fn reveal_adds_both_when_both_present() {
        let reg = Registry::new(vec![&CARD, &MACH, &XAB, &FILL, &KOKU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // Base Kokuwamon on field → the [Digivolve] 0 from [Kokuwamon] line.
        g.players[0].battle.push(inst(1, &["T-KOKU"]));
        g.players[0].hand = vec!["BT9-046".into()];
        // Deck top→bottom: [MACH(top), XAB, FILL] (offsets 0,1,2).
        g.players[0].deck = vec!["T-FILL".into(), "T-XAB".into(), "T-MACH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                // Two SEPARATE single-group picks (Insectoid/Machine, then name "X抗体"); answer
                // each with that group's own eligible offset (MACH=0 for group A, XAB=1 for group B).
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let pick: Vec<usize> = groups
                        .iter()
                        .filter_map(|g| g.eligible.first().copied())
                        .collect();
                    e.answer_choice(Answer::Indices(pick))
                }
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
                .any(|card| card.number() == &"T-MACH".to_string()),
            "Machine card added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XAB".to_string()),
            "X Antibody added"
        );
        assert!(
            c.players[0].deck.first().map(|card| card.as_str()) == Some("T-FILL"),
            "the rest went to the deck bottom"
        );
    }

    // effect[0] [On Play]: a direct hand play (not a digivolve) fires the same reveal-add body.
    #[test]
    fn on_play_direct_reveal_adds_both() {
        let reg = Registry::new(vec![&CARD, &MACH, &XAB, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT9-046".into()];
        // Deck top→bottom: [MACH(top), XAB, FILL] (offsets 0,1,2).
        g.players[0].deck = vec!["T-FILL".into(), "T-XAB".into(), "T-MACH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let pick: Vec<usize> = groups
                        .iter()
                        .filter_map(|g| g.eligible.first().copied())
                        .collect();
                    e.answer_choice(Answer::Indices(pick))
                }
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
                .any(|card| card.number() == &"T-MACH".to_string()),
            "Machine card added via [On Play]"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XAB".to_string()),
            "X Antibody added via [On Play]"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-046")),
            "Kokuwamon (X Antibody) is on the field"
        );
    }

    // Q1842: only one criterion present (just the X Antibody) → still add that one card.
    #[test]
    fn reveal_adds_only_present_criterion() {
        let reg = Registry::new(vec![&CARD, &XAB, &FILL, &KOKU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-KOKU"]));
        g.players[0].hand = vec!["BT9-046".into()];
        // No Machine/Insectoid card; one XAB at offset 0.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-XAB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|card| card.number() == &"T-XAB".to_string()),
            "the lone X Antibody is added"
        );
    }
}
