//! BT7-081 Bokomon（ボコモン） — White Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mutant], Vaccine.
//! Digivolve: (none)
//! Effect: [On Play] Reveal the top 5 cards of your deck. Add 1 card with [Hybrid] or [Ten Warriors]
//!         in its traits and 1 Tamer card among them to your hand. Place the remaining cards at the
//!         bottom of your deck in any order.
//!         [Your Turn][Once Per Turn] When one of your Tamers digivolves, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1645, §15-15-3.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_081::GROUP_HYBRID_OR_TEN_WARRIORS;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_081::GROUP_TAMER;

use crate::decision::prompt::catalog::bt7_081::REVEAL_PROMPT;

/// "a card with [Hybrid] or [Ten Warriors] in its traits" (both are trait strings).
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt7_081::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt7_081::TRAIT_EXACT_2.matches(&d)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // Group A: a [Hybrid]/[Ten Warriors]-trait card; Group B: a Tamer card. Disjoint in practice
            // (a trait card is a Digimon, a Tamer is a Tamer), so a single combined grouped pick.
            let trait_offsets = offsets_where(&hybrid_or_ten_warriors);
            let tamer_offsets = offsets_where(&|d| d.card_type() == CardType::Tamer);
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_HYBRID_OR_TEN_WARRIORS.clone()),
                    eligible: trait_offsets,
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_TAMER.clone()),
                    eligible: tamer_offsets,
                    min: 1,
                    max: 1,
                },
            ];
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn on_you_digivolve(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Digivolved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-081",
    name: "ボコモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Tamers digivolves, gain 2 memory.",
                "【自分のターン】［ターンに1回］自分のテイマーが進化したとき、メモリーを+2する。",
                "【我方回合】［每回合1次］我方的馴獸師進化時，記憶體+2。",
                "【我方的回合】[每回合1次]当我方的驯兽师进化时，内存值+2。",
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
                "[On Play] Reveal the top 5 cards of your deck. Add 1 card with [Hybrid] or [Ten Warriors] in its traits and 1 Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から5枚オープンする。その中の特徴に「ハイブリッド体」か「十闘士」を持つカードとテイマーカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開5張卡片。將其中擁有「混合體」或「十鬥士」特徵的卡片和馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的5张卡牌。将其中1张驯兽师卡牌和1张拥有“混合体”或“十斗士”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
            When::WhenYourTamerDigivolves,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_you_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYB: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static TMR: CardDef = CardDef {
        number: "T-TMR",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A spirit-Digimon (Hybrid form, purple Tamer line) to digivolve onto a Tamer.
    static SPIRIT: CardDef = CardDef {
        number: "T-SPRT",
        name: "Spiritmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 3,
            },
            color: Some(Color::Purple),

            cost: SpiritCost::PrintedLine,
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // [On Play]: reveal 5 → add 1 [Hybrid]-trait card AND 1 Tamer; the rest go to the deck bottom.
    #[test]
    fn on_play_adds_trait_card_and_tamer() {
        let reg = Registry::new(vec![&CARD, &HYB, &TMR, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT7-081".into()];
        // Deck top→down: HYB, TMR, FILLER, FILLER, FILLER (offsets 0..4).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TMR".into(),
            "T-HYB".into(),
        ];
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
                    // Pick the trait card (offset 0) and the Tamer (offset 1).
                    let trait_off = *groups[0].eligible.first().expect("a trait candidate");
                    let tamer_off = *groups[1].eligible.first().expect("a tamer candidate");
                    e.answer_choice(Answer::Indices(vec![trait_off, tamer_off]))
                }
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-HYB".to_string()),
            "added the [Hybrid] card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TMR".to_string()),
            "added the Tamer"
        );
        // The other 3 went to the deck bottom (not the hand).
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-FILL").count(),
            0,
            "fillers not added to hand"
        );
    }

    // Q1645: only a Tamer revealed (no [Hybrid]/[Ten Warriors] card) → still add the Tamer.
    #[test]
    fn on_play_adds_only_the_tamer_when_no_trait_card() {
        let reg = Registry::new(vec![&CARD, &TMR, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT7-081".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TMR".into(),
        ];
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
                    assert!(groups[0].eligible.is_empty(), "no trait candidate");
                    let tamer_off = *groups[1].eligible.first().expect("a tamer candidate");
                    e.answer_choice(Answer::Indices(vec![tamer_off]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TMR".to_string()),
            "added the Tamer alone"
        );
    }

    // [Your Turn][Once Per Turn]: a spirit digivolves onto a Tamer → +2 memory.
    #[test]
    fn gains_memory_when_tamer_digivolves() {
        let reg = Registry::new(vec![&CARD, &TMR, &SPIRIT]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-081"])); // the listener
        g.players[0].battle.push(on_field(2, &["T-TMR"])); // a purple Tamer to spirit-evolve
        g.players[0].hand = vec!["T-SPRT".into()]; // the spirit Digimon
        g.players[0].deck = vec!["T-FILL2".into()]; // §8-1-3 draw (unregistered id is fine to draw)
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // memory: start − 2 (spirit printed cost) + 2 (Bokomon) = start.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before,
            "spent 2 on the spirit cost, gained 2 from Bokomon"
        );
    }

    // [Your Turn] boundary: a NON-Tamer digivolve (Digimon onto Digimon) does NOT gain memory.
    #[test]
    fn no_memory_for_non_tamer_digivolve() {
        // SPIRIT digivolving onto a plain Lv.3 Digimon (not a Tamer) → no Bokomon memory.
        static P3: CardDef = CardDef {
            number: "T-P3",
            name: "Purplethreemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SPIRIT, &P3]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-081"]));
        g.players[0].battle.push(on_field(2, &["T-P3"])); // a plain Lv.3 Digimon source
        g.players[0].hand = vec!["T-SPRT".into()];
        g.players[0].deck = vec!["T-P3".into()]; // §8-1-3 draw
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // memory: start − 2 (digivolve cost), NO +2 (source wasn't a Tamer).
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            mem_before - 2,
            "non-Tamer digivolve → no Bokomon memory"
        );
    }
}
