//! BT18-023 Lanamon（ラーナモン） — Digimon / Blue / Lv.4 / DP 5000 / play cost 5 / Hybrid / Variable / [Fairy].
//! Digivolve: Blue Lv.3: Cost 2. (Also onto a [Calmaramon] Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Calmaramon]: Cost 0
//!         [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Among them, add to the
//!           hand or place as any of your blue Digimon's bottom digivolution card 1 Digimon card with
//!           [Aqua] or [Sea Animal] in any of its traits. Return the rest to the bottom of the deck.
//!         (Rule) Trait: Has [Aquatic] Type.
//! Inherited: [When Attacking] [Once Per Turn] You may return 1 level 3 Digimon to the hand.
//! Security: (none)
//! Q&A: Q2936-2939/Q6593-6595 — spirit-from-Tamer semantics; Q2939 — add/place as many as possible
//!   (here just the single [Aqua]/[Sea Animal] card, mandatory when one is revealed).

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_023::GROUP_AQUA_OR_SEA;

use crate::decision::prompt::catalog::bt18_023::ADD_PICK;
use crate::decision::prompt::catalog::bt18_023::DEST_MODE;
use crate::decision::prompt::catalog::bt18_023::HOST_PICK;
use crate::decision::prompt::catalog::bt18_023::MODE_ADD_TO_HAND;
use crate::decision::prompt::catalog::bt18_023::MODE_PLACE_UNDER;
use crate::decision::prompt::catalog::bt18_023::RETURN_PICK;

/// "a Digimon card with [Aqua] or [Sea Animal] in any of its traits" — §2-3-2-4 contains,
/// so [Aquatic] / [Aquabeast] / [Ancient Aquabeast] qualify too.
fn aqua_or_sea_animal(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && has_aqua_trait(d, &crate::card_query::catalog::bt18_023::TRAIT_CONTAINS_1)
}

fn reveal_add_or_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_revealed,
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    if reveal.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        }]));
    }
    let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, aqua_or_sea_animal);
    // No candidate → reveal and put all to the deck bottom.
    if eligible.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        }]));
    }
    // "add … or place as any of your blue Digimon's bottom digivolution card 1 [Aqua]/[Sea Animal]"
    // — mandatory pick (Q2939 add as many as possible = the single card).
    let chosen = ctx.pick_grouped_from_revealed_prompt(
        &reveal,
        vec![RevealGroup {
            label: GroupLabel::Text(GROUP_AQUA_OR_SEA.clone()),
            eligible,
            min: 1,
            max: 1,
        }],
        &ADD_PICK,
    )?;
    let Some(&offset) = chosen.first() else {
        // Declined / nothing — still resolve the reveal (rest to deck bottom).
        return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        }]));
    };
    let hosts: Vec<Iid> = ctx.all_digimons(Filter::your_digimon().color(Color::Blue));
    // Mode 0 = add to hand; Mode 1 = place under a blue Digimon (only when a blue Digimon exists).
    let mode = if hosts.is_empty() {
        0
    } else {
        ctx.with_revealed(
            &reveal,
            ctx.pick_mode_prompt(&[&MODE_ADD_TO_HAND, &MODE_PLACE_UNDER], &DEST_MODE),
        )?
    };
    let mut ops = Vec::new();
    if mode == 0 {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: vec![offset],
        });
    } else if let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: vec![offset],
            host,
            below_top: false,
        });
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: vec![],
    });
    Ok(Outcome::Sequence(ops))
}

/// inherited `[When Attacking][OPT]`: return 1 Lv.3 Digimon to the hand.
fn inherited_return_lv3(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::any_digimon().max_level(3).min_level(3),
        true,
        &RETURN_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-023",
    name: "ラーナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Calmaramon]: Cost 0 (Digimon name_exact).
        DigivolveReq {
            cost: 0,
            name_exact: Some("カルマーラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY],
    attribute: Attribute::Variable,
    rule_traits: &["水棲型"],
    // COLOUR spirit: onto a blue Tamer (treated as a Lv.3 blue Digimon) for the printed Lv.3 cost (2).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Blue),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may return 1 level 3 Digimon to the hand.",
                "【アタック時】[ターンに1回]Lv.3のデジモン1体を手札に戻せる。",
                "【攻擊時】［每回合1次］可將1隻Lv.3的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]可以将1只Lv.3的数码宝贝放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Among them, add to the hand or place as any of your blue Digimon's bottom digivolution card 1 Digimon card with [Aqua] or [Sea Animal] in any of its traits. Return the rest to the bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「水棲」を含むデジモンカード1枚を手札に加えるか、青の自分のデジモンの進化元の下に置く。残りはデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張含有「水棲」特徵的數碼寶貝卡加入手牌，或放置在我方藍色數碼寶貝的進化元下面。其餘卡片放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“水栖”的数码宝贝卡牌加入手牌，或置于我方蓝色数码宝贝的进化源最下方。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| reveal_add_or_place(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_or_place(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_return_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static AQUA: CardDef = CardDef {
        number: "T-AQ",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue Tamer for the colour spirit line.
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "織本泉",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: reveal an [Aqua] card → add to hand (mode 0). Rest to deck bottom.
    #[test]
    fn reveal_adds_aqua_to_hand() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &AQUA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT18-023".into()];
        // §8-1-3 draw consumes the top first; then reveal top 3 = FILL, AQUA, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-AQ".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![off]))
                }
                DecisionKind::ChooseMode { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Number(0))
                } // add to hand
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AQ"),
            "[Aqua] card added to hand"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_reveals_adds_aqua_to_hand() {
        let reg = Registry::new(vec![&CARD, &AQUA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-023".into()];
        // reveal top 3 = FILL, AQUA, FILL (offset 0 = top = last element).
        g.players[0].deck = vec!["T-FILL".into(), "T-AQ".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![off]))
                }
                DecisionKind::ChooseMode { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Number(0))
                } // add to hand
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AQ"),
            "[Aqua] card added to hand"
        );
    }

    // §2-3-2-4 「特徴に「水棲」を含む」 is a CONTAINS match: 水棲獣人型 carries 水棲 and is a legal
    // target of the same clause, as does this card's own rule trait 水棲型. A whole-trait comparison
    // offers neither, and the whole reveal goes to the deck bottom with nothing to choose.
    #[test]
    fn the_whole_aqua_family_is_eligible() {
        static AQUABEAST: CardDef = CardDef {
            number: "T-ABS",
            name: "Aquabeastmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::AQUABEAST],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AQUABEAST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-023".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-ABS".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    offered = groups.first().is_some_and(|gr| !gr.eligible.is_empty());
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![off]))
                }
                DecisionKind::ChooseMode { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Number(0))
                } // add to hand
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(offered, "the [Aquabeast] card was offered");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ABS"),
            "[Aquabeast] is 水棲 and was added to hand"
        );
    }

    // effect[2] inherited [When Attacking][OPT]: return 1 level 3 Digimon to the hand.
    #[test]
    fn inherited_returns_lv3_digimon_to_hand() {
        let reg = Registry::new(vec![&CARD, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // Lanamon buried under a top (ActiveAt::Inherited needs it NOT be its own top).
        g.players[0].battle.push(inst(1, &["BT18-023", "T-B3"]));
        g.players[0].battle.push(inst(2, &["T-B3"])); // a Lv.3 Digimon to return
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-B3"),
            "the Lv.3 Digimon returned to hand"
        );
    }

    // [When Digivolving]: place the [Aqua] card under a blue Digimon (mode 1).
    #[test]
    fn reveal_places_aqua_under_blue_digimon() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &AQUA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // source → becomes Lanamon, a blue Digimon host
        g.players[0].hand = vec!["BT18-023".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-AQ".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![off]))
                }
                DecisionKind::ChooseMode { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Number(1))
                } // place under
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    resume_with_reveal_order(&mut e, Answer::Iids(vec![1]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { to: Zone::Hand, cards, .. }
                    if cards.iter().flatten().any(|card| card == "T-AQ")
            )),
            "the chosen card never enters hand"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-AQ"),
            "[Aqua] placed as bottom dv-card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-AQ"),
            "the chosen card is under the host, not in hand"
        );
    }

    // COLOUR spirit: Lanamon onto a blue Tamer (printed Lv.3 cost 2).
    #[test]
    fn spirit_evolves_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BT"]));
        g.players[0].hand = vec!["BT18-023".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![off]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-023"),
            "Lanamon spirit-evolved onto the blue Tamer"
        );
        assert_eq!(c.memory, 3, "printed Lv.3 spirit cost 2 paid (5 → 3)");
    }
}
