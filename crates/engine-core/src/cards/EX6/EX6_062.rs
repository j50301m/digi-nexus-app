//! EX6-062 UltimateChaosmon（アルティメットカオスモン） — Digimon / White / Lv.7 / DP 16000 / play cost 16 / Mega / Unknown /
//!   [Unique].
//! Digivolve: Yellow/Green/Black Lv.6: Cost 7 (§4-24 multi-colour OR → three single-colour lines).
//! Digivolve: [Special Digivolution Condition] [DNA Digivolution] Yellow/black Lv.6 + green/purple
//!   Lv.6: Cost 0 (digivolve unsuspended with the 2 specified Digimon stacked on top of each other).
//! [Effect]
//!   ＜Partition (yellow/black Lv.6 & green/purple Lv.6)＞ (When this Digimon with each of the specified
//!     digivolution cards would leave the battle area other than by your effects or a battle, you may
//!     play 1 each of the specified cards without paying the costs.)
//!   [When Digivolving] If DNA digivolving, you may place up to 2 level 6 cards from your trash as this
//!     Digimon's bottom digivolution cards. Then, for each of this Digimon's level 6 digivolution
//!     cards, return 1 of your opponent's Digimon to the bottom of the deck.
//!   [Your Turn] This Digimon with 4 or more level 6 digivolution cards gains ＜Security A. +3＞ and
//!     ＜Piercing＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A (Mar. 28, 2024 / Jun. 13, 2025):
//!   Q3806 — this DNA digivolve can ONLY be performed with 1 (yellow OR black) Lv.6 + 1 (green OR
//!     purple) Lv.6 — NOT two same-family Digimon (yellow+black or green+purple).
//!   Q3807 — the ＜Partition＞ play is likewise ONLY a (yellow/black) + (green/purple) pair, never a
//!     same-family pair.
//!   Q4736 — the "then" half of the [When Digivolving] runs EVEN IF the "if DNA digivolving" first half
//!     didn't apply: for each Lv.6 under-card, return 1 opponent Digimon to the deck bottom (a normal
//!     non-DNA digivolve into this card still returns per Lv.6 under-card).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_062::PLACE_PICK;
use crate::decision::prompt::catalog::ex6_062::RETURN_PICK;

fn level6_under_card_count(ctx: &Ctx, me: Iid) -> usize {
    let Some(inst) = ctx.game.instance(&me) else {
        return 0;
    };
    inst.under_cards(ctx.registry)
        .filter(|(_, d)| d.printed_level().equal_to(6))
        .count()
}

fn return_per_lv6_under_card(ctx: &Ctx, me: Iid) -> RunResult {
    let count = level6_under_card_count(ctx, me);
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if count == 0 || cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let max = count.min(cands.len()).min(usize::from(u8::MAX)) as u8;
    let picked = ctx.pick_from_iids_prompt(cands, max, max, &RETURN_PICK)?;
    Ok(ops_or_nothing(
        Simultaneous::ReturnToDeck {
            targets: picked,
            top: false,
        }
        .into_ops(),
    ))
}

/// `[When Digivolving]`: (a) if DNA, place ≤2 trash Lv.6 as bottom dv cards; (b) always, return 1
/// opponent Digimon to the deck bottom per Lv.6 under-card (Q4736).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // (a) "If DNA digivolving, you may place up to 2 level 6 cards from your trash …".
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        let trash_lv6: Vec<usize> = ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| d.printed_level().equal_to(6))
            })
            .map(|(i, _)| i)
            .collect();
        if !trash_lv6.is_empty() {
            let opts: Vec<CardId> = trash_lv6
                .iter()
                .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
                .collect();
            let chosen = ctx
                .for_ordered_placement(ctx.pick_from_cards_prompt(opts, 0, 2, &PLACE_PICK), &[])?;
            let indices: Vec<usize> = chosen
                .iter()
                .filter_map(|&pos| trash_lv6.get(pos).copied())
                .collect();
            if !indices.is_empty() {
                return Ok(Outcome::then_sequence(
                    vec![Op::PlaceTrashCardsUnder {
                        order: PlacementOrder::Selected,
                        player: ctx.controller,
                        host: me.clone(),
                        indices,
                        below_top: false,
                    }],
                    move |ctx, _| return_per_lv6_under_card(ctx, me),
                ));
            }
        }
    }
    return_per_lv6_under_card(ctx, me)
}

/// `[Your Turn]` `Scope::This`: while ≥4 Lv.6 digivolution cards, gain ＜Security A. +3＞ + ＜Piercing＞.
fn security_and_piercing_while_four_lv6_condition(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    let lv6 = inst
        .under_cards(pctx.registry)
        .filter(|(_, d)| d.printed_level().equal_to(6))
        .count();
    lv6 >= 4
}

pub static CARD: CardDef = CardDef {
    number: "EX6-062",
    name: "アルティメットカオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    // Standard "Yellow/Green/Black Lv.6: Cost 7" = §4-24 multi-colour OR → three single-colour lines
    // (the non-DNA path that makes Q4736's "even a non-DNA digivolve returns per Lv.6" reachable).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
    ],
    // DNA "Yellow/black Lv.6 + green/purple Lv.6: Cost 0" — each side a colour-OR → the 2×2 = FOUR
    // DnaReq entries (BT20-060 idiom; every entry pairs {Y|Bk} with {G|P}, so Q3806 never same-family).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    traits: &[crate::TypeTrait::UNIQUE],
    properties: &[
        // ＜Partition (yellow/black Lv.6 & green/purple Lv.6)＞ — two colour-OR-set + level slots.
        Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[Color::Yellow, Color::Black],
                    level: Some(6),
                    name: None,
                },
                PartitionSpec {
                    colors: &[Color::Green, Color::Purple],
                    level: Some(6),
                    name: None,
                },
            ],
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If DNA digivolving, you may place up to 2 level 6 cards from your trash as this Digimon's bottom digivolution cards. Then, for each of this Digimon's level 6 digivolution cards, return 1 of your opponent's Digimon to the bottom of the deck.",
            "【進化時】ジョグレス進化していたなら、自分のトラッシュから、Lv.6のカード2枚までをこのデジモンの進化元の下に置ける。その後、このデジモンの進化元のLv.6のカード1枚ごとに、相手のデジモン1体をデッキの下に戻す。",
            "【進化時】若進行合體進化，從我方廢卡區中，可將至多2張Lv.6的卡片放置在此數碼寶貝的進化元下面。之後，此數碼寶貝的進化元中每有1張Lv.6的卡片，將對方1隻數碼寶貝放回卡組下面。",
            "【进化时】若进行了合步进化，则可以从我方的废弃区中，将最多2张Lv.6的卡牌置于此数码宝贝的进化源最下方。此后，此数码宝贝进化源中每有1张Lv.6的卡牌，将对方的1只数码宝贝放回到其卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: security_and_piercing_while_four_lv6_condition,
            grants: &[
                Modifier::Keyword(Property::SecurityAttack(3)),
                Modifier::Keyword(Property::Piercing),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yellow6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PURPLE6: CardDef = CardDef {
        number: "T-P6",
        name: "Purple6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLACK6: CardDef = CardDef {
        number: "T-B6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // DNA digivolve (Yellow Lv.6 + Green Lv.6): [When Digivolving] with DNA — place up to 2 trash Lv.6
    // (raising the under-count), then return 1 opp per Lv.6 under-card.
    #[test]
    fn dna_places_two_trash_lv6_then_returns_per_lv6() {
        let reg = Registry::new(vec![
            &CARD, &YELLOW6, &GREEN6, &PURPLE6, &BLACK6, &OPP, &FILL,
        ]);
        let mut g = base();
        // Two DNA sources on the field (Yellow Lv.6 + Green Lv.6).
        g.players[0].battle.push(inst(1, &["T-Y6"]));
        g.players[0].battle.push(inst(2, &["T-G6"]));
        g.players[0].hand = vec!["EX6-062".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-2-3 draw
        // Two Lv.6 cards in trash to place under (raising the Lv.6-under count from 2 → 4).
        g.players[0].trash = vec!["T-P6".into(), "T-B6".into()];
        // Four opponent Digimon to return (one per Lv.6 under-card).
        for iid in [10u32, 11, 12, 13] {
            g.players[1].battle.push(inst(iid, &["T-OPP"]));
        }
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
        );
        let mut guard = 0;
        let mut returned: Vec<crate::Iid> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                } // place both trash Lv.6
                DecisionKind::ChooseDigimon { options, .. } => {
                    let ucm = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.stack_top().map(String::as_str) == Some("EX6-062"))
                        .expect("placed cards already under UltimateChaosmon");
                    assert_eq!(ucm.stack().len(), 5);
                    assert!(crate::has_keyword(
                        e.game(),
                        &reg,
                        ucm.iid,
                        Property::Piercing
                    ));
                    returned.extend(options.iter().copied());
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(options))
                }
                // Resolve in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        let ucm = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX6-062"))
            .expect("UltimateChaosmon on the field");
        // The merged stack: 2 DNA sources + 2 placed trash Lv.6 = 4 Lv.6 under-cards under the top.
        assert!(
            ucm.stack().len() >= 5,
            "2 DNA sources + 2 placed = ≥4 under-cards"
        );
        // Four opponent Digimon returned to the deck bottom (one per Lv.6 under-card, Q4736 + the DNA
        // place raised the count to 4).
        assert_eq!(
            returned.len(),
            4,
            "returned 1 opponent per Lv.6 under-card (4 total)"
        );
        assert_eq!(
            c.players[1].battle.len(),
            0,
            "all four opponents left the field"
        );
    }

    // Non-DNA digivolve (the standard Yellow Lv.6 line): NO trash-place (the DNA gate is closed, so no
    // trash pick even with trash Lv.6 present), but the "then" return STILL runs — one per Lv.6
    // under-card (Q4736). A Yellow Lv.6 source digivolves into UCM (1 Lv.6 under-card) → 1 return.
    #[test]
    fn non_dna_digivolve_returns_per_lv6_no_trash_place() {
        let reg = Registry::new(vec![&CARD, &YELLOW6, &OPP, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-Y6"])); // the Yellow Lv.6 digivolve source
        g.players[0].hand = vec!["EX6-062".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-Y6".into()]; // a trash Lv.6 that must NOT be offered (non-DNA)
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Standard digivolve of the Yellow Lv.6 (iid 1) into UCM (the Yellow line, cost 7).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_place_pick = false;
        let mut returned = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&PLACE_PICK) {
                saw_place_pick = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    assert_eq!((min, max), (1, 1));
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![])),
                        StepResult::AwaitDecision
                    );
                    assert!(matches!(
                        e.decision().expect("mandatory return").kind,
                        DecisionKind::ChooseDigimon { min: 1, max: 1, .. }
                    ));
                    returned += 1;
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                // Resolve in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !saw_place_pick,
            "no trash-place pick on a non-DNA digivolve (DNA gate closed)"
        );
        assert_eq!(
            returned, 1,
            "1 return (one per Lv.6 under-card: the single Yellow Lv.6 source, Q4736)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].battle.len(),
            1,
            "one opponent Digimon returned to the deck bottom"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-Y6"),
            "the trash Lv.6 stayed (never offered)"
        );
    }

    // [Your Turn] persistent: with 4 Lv.6 under-cards, UCM gains ＜Security A. +3＞ + ＜Piercing＞; with
    // 3, it does not. Dormant on the opponent's turn.
    #[test]
    fn security_and_piercing_only_with_four_lv6_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &YELLOW6, &GREEN6, &PURPLE6, &BLACK6]);
        let mut g = base();
        // UCM over FOUR Lv.6 under-cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-Y6", "T-G6", "T-P6", "T-B6", "EX6-062"]));
        // UCM over THREE Lv.6 under-cards.
        g.players[0]
            .battle
            .push(inst(2, &["T-Y6", "T-G6", "T-P6", "EX6-062"]));
        // Your turn: iid 1 (4 Lv.6) gains both; iid 2 (3 Lv.6) gains neither.
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(3)),
            "4 Lv.6 → ＜Security A. +3＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "4 Lv.6 → ＜Piercing＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(3)),
            "3 Lv.6 → no ＜Security A. +3＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "3 Lv.6 → no ＜Piercing＞"
        );
        // Opponent's turn: [Your Turn] dormant.
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(3)),
            "dormant on the opponent's turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "dormant on the opponent's turn"
        );
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PEX6062A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PEX6062A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PEX6062B",
            name: "Partmon2B",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PEX6062F",
            name: "Partmon2F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PEX6062BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &["PEX6062F", "PEX6062A1", "PEX6062A2", "PEX6062B", "EX6-062"],
        ));
        g.players[1].battle.push(mk(20, &["PEX6062BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PEX6062A1".to_string())
                    && options.contains(&"PEX6062A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| card.as_str() == "PEX6062A1" || card.as_str() == "PEX6062A2")
                        .cloned()
                        .collect();
                    let chosen = options.iter().position(|card| card == "PEX6062A2").unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PEX6062A1".to_string(), "PEX6062A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PEX6062A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PEX6062A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PEX6062B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
