//! BT21-058 Snatchmon（スナッチモン） — Digimon / Black / Lv.4 / DP 6000 / play 6 / Champion / Unknown / [Unknown]·
//!   [LIBERATOR].
//! Digivolve: Black Lv.3: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Vemmon] in its
//!     text among them to the hand. Trash the rest. Then, you may place up to 2 [Vemmon] from your trash
//!     as 1 of your Digimon's bottom digivolution cards.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any [Vemmon] are returned to the bottom of the deck from this
//!     Digimon's digivolution cards, delete 1 of your opponent's Digimon with a play cost of 4 or less.
//! [Security] (none)
//!
//! References: Q4562.

use crate::card_query::catalog::bt21_058 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt21_058::GROUP_VEMMON_TEXT;

use crate::decision::prompt::catalog::bt21_058::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_058::HOST_PICK;
use crate::decision::prompt::catalog::bt21_058::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_058::REVEAL_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let eligible = revealed_offsets_where(&reveal, |candidate| {
                crate::card_query::catalog::bt21_058::TEXT_VEMMON.matches(candidate)
            });
            let offsets = if eligible.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_VEMMON_TEXT.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                    &REVEAL_PICK,
                )?
            };
            Ok(Outcome::then_sequence(
                vec![
                    Op::AddRevealedToHand {
                        batch: batch.clone(),
                        offsets,
                    },
                    Op::TrashRevealed { batch },
                ],
                |ctx, _| place_vemmon(ctx),
            ))
        },
    ))
}

fn place_vemmon(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let candidates: Vec<_> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, card)| {
            ctx.registry
                .get(card)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        })
        .map(|(index, card)| (index, card.clone()))
        .collect();
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if !candidates.is_empty()
        && !hosts.is_empty()
        && let Some((picks, host)) = ctx.for_ordered_placement(
            ctx.choose_cards_and_host(
                candidates.iter().map(|(_, card)| card.clone()).collect(),
                vec![CardZone::Trash; candidates.len()],
                (1, 2),
                &hosts,
                true,
                &PLACE_GATE,
                &HOST_PICK,
            ),
            &[CardZone::Battle],
        )?
    {
        ops.push(Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Selected,
            player: p,
            host,
            indices: picks
                .into_iter()
                .filter_map(|pick| candidates.get(pick).map(|(index, _)| *index))
                .collect(),
            below_top: false,
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// inherited reactor: when a [Vemmon] under-card of THIS Digimon returns to the deck bottom, delete 1
/// opponent Digimon with play cost ≤ 4.
fn on_vemmon_returned_delete(ctx: &Ctx) -> RunResult {
    let Event::DigivolutionCardReturnedToDeckBottom {
        host,
        card: Some(card),
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if *host != me {
        return Ok(Outcome::Nothing); // host-keyed: the returned card came from THIS Digimon's dv
    }
    if !ctx
        .registry
        .get(card.as_str())
        .is_some_and(|d| query::PRINTED_1.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(4));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT21-058",
    name: "スナッチモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNKNOWN, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Vemmon] in its text among them to the hand. Trash the rest. Then, you may place up to 2 [Vemmon] from your trash as 1 of your Digimon's bottom digivolution cards.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の「ベムモン」の記述があるカード1枚を手札に加える。残りは破棄する。その後、自分のトラッシュから、「ベムモン」2枚までを自分のデジモン1体の進化元の下に置ける。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。 將其中1張有記載「異眼獸」的卡片加入手牌。廢除其餘卡片。之後，從我方廢卡區中，可將至多2張「異眼獸」放置在我方1隻數碼寶貝的進化元下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“贝姆兽”的卡牌加入手牌。剩余的卡牌丢弃。此后，可以从我方的废弃区中，将最多2张“贝姆兽”置于我方1只数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any [Vemmon] are returned to the bottom of the deck from this Digimon's digivolution cards, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【お互いのターン】[ターンに1回]このデジモンの進化元から、「ベムモン」がデッキの下に戻ったとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］從此數碼寶貝的進化元中，將「異眼獸」放回卡組下面時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【双方的回合】[每回合1次]当从此数码宝贝的进化源中，将“贝姆兽”放回到卡组最下方时，消灭对方1只登场费用不高于4的数码宝贝。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::DigivolutionCardReturnedToDeckBottom,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_vemmon_returned_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEM: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: reveal 3 (a Vemmon among them → added), then place 2 [Vemmon] from trash
    // under a Digimon (separate effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_reveal_add_then_place_vemmon() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "S3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEM, &FILL, &SRC, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"])); // Lv.3 black digivolve source
        g.players[0].battle.push(inst(2, &["T-SRC"])); // a host Digimon for the "place" step
        g.players[0].hand = vec!["BT21-058".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-VEM".into(),
            "T-S3".into(),
        ]; // Draw T-S3, then reveal Vemmon and two fillers.
        g.players[0].trash = vec!["T-VEM".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } if !e.decision().unwrap().prompt.selection_order.is_empty() => {
                    let mut indices = groups[0].eligible.clone();
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 2))
                        .unwrap_or_else(|| *groups[1].eligible.last().unwrap());
                    indices.push(host);
                    e.answer_choice(Answer::Indices(indices))
                }
                DecisionKind::ChooseGrouped { .. } => {
                    assert_eq!(e.game().players[0].hand, vec!["T-S3".to_string()]);
                    assert!(e.game().players[0].deck.is_empty());
                    e = Engine::restore(e.snapshot(), &reg);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                } // place both
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEM"),
            "[Vemmon]-text revealed card added on digivolve"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            host.stack().iter().filter(|x| *x == "T-VEM").count(),
            2,
            "2 [Vemmon] placed under the host"
        );
    }

    // inherited [All Turns][OPT] `When::DigivolutionCardReturnedToDeckBottom`: a [Vemmon] under-card
    // of THIS Digimon returns to the deck bottom → delete 1 opponent Digimon with play cost ≤4.
    #[test]
    fn inherited_vemmon_returned_deletes_le_cost4() {
        static RETURNER: CardDef = CardDef {
            number: "T-RET",
            name: "Returnmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                                order: PlacementOrder::Choose,
                                host: ctx.game.test_reference(2),
                                cards: crate::UnderCardSetData::Chosen(
                                    vec![0]
                                        .into_iter()
                                        .map(|position| {
                                            crate::SelectedUnderCardData::test_selected(
                                                ctx.game.test_reference(2),
                                                position,
                                            )
                                        })
                                        .collect(),
                                ),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static OPP_C4: CardDef = CardDef {
            number: "T-OC4",
            name: "OppCost4",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static OPP_C6: CardDef = CardDef {
            number: "T-OC6",
            name: "OppCost6",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEM, &SRC, &RETURNER, &OPP_C4, &OPP_C6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // Stack: [Vemmon (idx 0, under-card), Snatchmon (buried), Src (top)] — Snatchmon's inherited
        // box is live from the buried position.
        g.players[0]
            .battle
            .push(inst(2, &["T-VEM", "BT21-058", "T-SRC"]));
        g.players[0].battle.push(inst(3, &["T-RET"]));
        g.players[1].battle.push(inst(10, &["T-OC4"])); // cost-4 — deletable
        g.players[1].battle.push(inst(11, &["T-OC6"])); // cost-6 — NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the cost-4 opponent is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-6 opponent survives"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-VEM"),
            "the [Vemmon] under-card returned to the deck bottom"
        );
    }

    // [On Play]: reveal 3 (a Vemmon among them → added), then place 2 [Vemmon] from trash under a Digimon.
    #[test]
    fn on_play_reveal_add_then_place_vemmon() {
        let reg = Registry::new(vec![&CARD, &VEM, &FILL, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // a host Digimon
        g.players[0].hand = vec!["BT21-058".into()];
        // top 3 (tail = top): VEM(o0), FILL, FILL. + draw fodder.
        g.players[0].deck = vec![
            "T-SRC".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-VEM".into(),
        ];
        g.players[0].trash = vec!["T-VEM".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } if !e.decision().unwrap().prompt.selection_order.is_empty() => {
                    let mut indices = groups[0].eligible.clone();
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 1))
                        .unwrap_or_else(|| *groups[1].eligible.last().unwrap());
                    indices.push(host);
                    e.answer_choice(Answer::Indices(indices))
                }
                DecisionKind::ChooseGrouped { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                } // add Vemmon
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                } // place both
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEM"),
            "[Vemmon]-text revealed card added"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack().iter().filter(|x| *x == "T-VEM").count(),
            2,
            "2 [Vemmon] placed under the host"
        );
    }
    #[test]
    fn newly_trashed_vemmon_is_available_and_placement_can_be_declined() {
        let reg = Registry::new(vec![&CARD, &VEM, &FILL]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.turn_count = 5;
            g.next_iid = 30;
            g.players[0].hand = vec!["BT21-058".into()];
            g.players[0].deck = vec!["T-FILL".into(), "T-VEM".into(), "T-VEM".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.game().players[0].hand, vec!["T-VEM".to_string()]);
            assert_eq!(e.game().players[0].trash.len(), 2);
            assert!(matches!(&e.decision().unwrap().kind,
                DecisionKind::ChooseGrouped { options, allow_none: true, .. }
                if options == &vec!["T-VEM".to_string(), "BT21-058".to_string()]));
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                e.answer_choice(Answer::Indices(if accept { vec![0, 1] } else { vec![] })),
                StepResult::Idle
            );
            let c = e.committed();
            assert_eq!(c.memory, 4);
            assert_eq!(c.players[0].hand, vec!["T-VEM".to_string()]);
            assert_eq!(
                c.players[0].battle[0].stack(),
                if accept {
                    vec!["T-VEM".to_string(), "BT21-058".to_string()]
                } else {
                    vec!["BT21-058".to_string()]
                }
            );
            assert_eq!(c.players[0].trash.len(), if accept { 1 } else { 2 });
        }
    }
}
