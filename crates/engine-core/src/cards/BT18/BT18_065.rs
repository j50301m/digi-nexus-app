//! BT18-065 Snatchmon（スナッチモン） — Digimon / Black / Lv.4 / DP 6000 / play cost 6 / Champion / Unknown /
//!   [Unknown]·[LIBERATOR].
//! Digivolve: Black Lv.3: Cost 3.
//! [Effect] While you have no Digimon other than [Vemmon], cards in your trash can also be placed for
//!     this card's DigiXros.
//!   [When Digivolving] You may place up to 2 [Vemmon] from your trash as this Digimon's bottom
//!     digivolution cards.
//!   [End of Your Turn] If this Digimon has 4 or more digivolution cards, it may digivolve into a
//!     Digimon card with [Vemmon] in its text in the hand.
//! [Special Play Condition] DigiXros -1: 4 [Vemmon]
//! [Inherited] [All Turns] [Once Per Turn] When any [Vemmon] return to the bottom of the deck from this
//!   Digimon's digivolution cards, this Digimon unsuspends and gains ＜Blocker＞ until the end of your
//!   opponent's turn.
//! [Security] (none)
//! Q&A: Q6014 — a "while you have no XX Digimon" condition is also met when you have NO Digimon at all.

use crate::card_query::catalog::bt18_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_065::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt18_065::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt18_065::PLACE_VEMMON;

/// `[When Digivolving]`: place up to 2 [Vemmon] from the trash as the bottom digivolution cards.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // The trash [Vemmon] (name-exact) candidate indices.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "up to 2" — a labeled 0..2 mass pick (no yes/no gate).
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let picked =
        ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 0, 2, &PLACE_VEMMON), &[])?;
    if picked.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let indices: Vec<usize> = picked
        .iter()
        .filter_map(|&j| cands.get(j).map(|(i, _)| *i))
        .collect();
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Selected,
        player: p,
        host: me,
        indices,
        below_top: false, // §4-4-2 BOTTOM digivolution cards
    }]))
}

/// `[End of Your Turn]`: if this Digimon has ≥4 digivolution cards, it may digivolve INTO a [Vemmon]-
/// text Digimon in the hand (a normal §8-1 digivolve, reqs enforced).
fn end_of_your_turn(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has 4 or more digivolution cards" — under-cards = stack.len() - 1.
    let Some(self_inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let under = self_inst.digivolution_len();
    if under < 4 {
        return Ok(Outcome::Nothing);
    }
    // Qualification and payment use the same normal Hand preparation.
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 0 },
        |card| crate::card_query::catalog::bt18_065::TEXT_VEMMON.matches(&card),
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 0 },
            requirements: crate::effect_evolution::catalog::bt18_065::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[All Turns][OPT]` (`When::DigivolutionCardReturnedToDeckBottom`): when ANY [Vemmon]
/// returns to the deck bottom FROM THIS carrier's digivolution cards, the carrier unsuspends and gains
/// ＜Blocker＞ until the end of the opponent's turn.
fn inherited_vemmon_returned(ctx: &Ctx) -> RunResult {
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
        return Ok(Outcome::Nothing); // FROM THIS carrier's digivolution cards
    }
    if !ctx
        .registry
        .get(card)
        .is_some_and(|d| query::PRINTED_1.matches(&d))
    {
        return Ok(Outcome::Nothing); // "any [Vemmon]"
    }
    Ok(Outcome::Sequence(vec![
        Op::Unsuspend { iid: me.clone() },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

fn trash_materials_allowed(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).all(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_none_or(|d| !d.is_digimon() || d.matches_name(&query::PRINTED_1))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT18-065",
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
    xros_trash_condition: Some(trash_materials_allowed),
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["ベムモン"]),
            max: 4,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may place up to 2 [Vemmon] from your trash as this Digimon's bottom digivolution cards.",
                "【進化時】自分のトラッシュから、「ベムモン」2枚までをこのデジモンの進化元の下に置ける。",
                "【進化時】從我方廢卡區中，可將至多2張「異眼獸」放置在此數碼寶貝的進化元下面。",
                "【进化时】可以从我方的废弃区中，将最多2张“贝姆兽”置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If this Digimon has 4 or more digivolution cards, it may digivolve into a Digimon card with [Vemmon] in its text in the hand.",
                "【自分のターン終了時】このデジモンの進化元が4枚以上なら、このデジモンを手札の「ベムモン」の記述があるデジモンカードに進化できる。",
                "【我方回合結束時】若此數碼寶貝的進化元卡有4張以上，此數碼寶貝可以進化成手牌中有記載「異眼獸」的數碼寶貝卡。",
                "【我方的回合结束时】若此数码宝贝持有4张或更多进化源，则可以将此数码宝贝进化成手牌中记述有“贝姆兽”的数码宝贝卡牌。",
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
                "[All Turns] [Once Per Turn] When any [Vemmon] return to the bottom of the deck from this Digimon's digivolution cards, this Digimon unsuspends and gains ＜Blocker＞ until the end of your opponent's turn.",
                "【お互いのターン】[ターンに1回]このデジモンの進化元から、「ベムモン」がデッキの下に戻ったとき、このデジモンをアクティブにし、相手のターン終了まで、このデジモンは≪ブロッカー≫を得る。",
                "【雙方回合】［每回合1次］從此數碼寶貝的進化元中，將「異眼獸」放回卡組下面時，將此數碼寶貝置為活動狀態、在對方回合結束前，此數碼寶貝獲得《格擋》。",
                "【双方的回合】[每回合1次]当从此数码宝贝的进化源中，将“贝姆兽”放回到卡组最下方时，将此数码宝贝转换为活跃状态，且直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
        Effect::new(
            When::DigivolutionCardReturnedToDeckBottom,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_vemmon_returned(ctx),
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
    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Vemmon]-text Lv.5 Digimon hand target whose black Lv.4 line accepts Snatchmon (cost 3).
    static DESTRO: CardDef = CardDef {
        number: "BT18-092",
        name: "デストロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: place up to 2 [Vemmon] from trash as the bottom dv-cards.
    #[test]
    fn when_digivolving_places_two_vemmon_from_trash() {
        let reg = Registry::new(vec![&CARD, &VEM, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Black3mon (Lv.3) on field; Snatchmon in hand digivolving onto it via the black Lv.3 line.
        g.players[0].battle.push(inst(1, &["T-B3"], false));
        g.players[0].hand = vec!["BT18-065".into()];
        g.players[0].trash = vec!["T-VEM".into(), "T-VEM".into(), "T-B3".into()];
        g.players[0].deck = vec!["T-B3".into(); 2]; // §8-1-3 draw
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
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // Pick the two [Vemmon] (the first two candidates).
                    let take: Vec<usize> = (0..options.len().min(2)).collect();
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(take))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT18-065"))
            .expect("スナッチモン");
        let vem_under = me.stack().iter().filter(|x| *x == "T-VEM").count();
        assert_eq!(
            vem_under, 2,
            "2 [Vemmon] were placed from trash as bottom dv-cards"
        );
    }

    // [End of Your Turn]: with ≥4 dv-cards, Snatchmon may digivolve into a [Vemmon]-text hand Digimon.
    #[test]
    fn end_of_turn_digivolves_into_vemmon_text() {
        let reg = Registry::new(vec![&CARD, &VEM, &DESTRO, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0; // your turn → End of Your Turn fires
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Snatchmon with 4 dv-cards (stack.len 5).
        g.players[0].battle.push(inst(
            1,
            &["T-VEM", "T-VEM", "T-VEM", "T-VEM", "BT18-065"],
            false,
        ));
        g.players[0].hand = vec!["BT18-092".into()]; // Destromon ([Vemmon]-text)
        g.players[0].deck = vec!["T-B3".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT18-092"),
            "Snatchmon digivolved into the [Vemmon]-text Digimon"
        );
    }

    // DigiXros -1: 4 [Vemmon] play (verify the requirement shape).
    #[test]
    fn digixros_requires_four_vemmon() {
        let req = CARD.digixros.first().expect("DigiXros req");
        assert_eq!(req.cost_reduction, 1);
        let slot = req.materials.first().expect("slot");
        assert!(matches!(slot.name, NameRequirement::Exact(["ベムモン"])));
        assert_eq!(slot.max, 4);
        assert!(!CARD.properties.contains(&Property::TrashDigiXrosMaterials));
        assert!(CARD.xros_trash_condition.is_some());
    }

    // Inherited [All Turns][OPT]: when a [Vemmon] returns to the deck bottom from this carrier's
    // digivolution cards, the carrier unsuspends and gains ＜Blocker＞.
    #[test]
    fn inherited_unsuspends_and_blocks_on_vemmon_return() {
        // A separate card whose [Main] returns a digivolution card from a host to the deck bottom.
        static RETURNER: CardDef = CardDef {
            number: "T-RET",
            name: "Returnermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    // Return the bottom dv-card (index 0 = the [Vemmon]) of host iid 1 to the deck bottom.
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnDigivolutionCardToHand {
                                card: crate::SelectedUnderCardData::test_selected(
                                    ctx.game.test_reference(1),
                                    0,
                                ),
                                to_deck_bottom: true,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEM, &BLACK3, &RETURNER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // The carrier (iid 1) is suspended, with BT18-065 as a digivolution card (so its INHERITED box
        // is live) and a [Vemmon] at the BOTTOM (index 0). Stack bottom→top: [T-VEM, BT18-065, TOP].
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "BT18-065", "T-B3"], true));
        g.players[0].battle.push(inst(2, &["T-RET"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !me.suspended,
            "the carrier unsuspended when its under-[Vemmon] returned to the deck bottom"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the carrier gained ＜Blocker＞"
        );
    }
    #[test]
    fn printed_trash_permission_checks_the_current_digimon() {
        let reg = Registry::new(vec![&CARD, &VEM, &BLACK3]);
        for other in [None, Some("T-VEM"), Some("T-B3")] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.next_iid = 10;
            game.players[0].hand = vec!["BT18-065".into()];
            game.players[0].trash = vec!["T-VEM".into()];
            if let Some(card) = other {
                game.players[0].battle.push(inst(1, &[card], false));
            }
            let mut engine = Engine::new(game, &reg);
            let step = engine.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![crate::XrosMaterialData::Trash(0)],
            });
            assert_eq!(step, StepResult::Idle);
            let game = engine.committed();
            if other == Some("T-B3") {
                assert_eq!(game.memory, 10);
                assert_eq!(game.players[0].hand, ["BT18-065"]);
                assert_eq!(game.players[0].trash, ["T-VEM"]);
            } else {
                assert_eq!(game.memory, 5);
                assert_eq!(
                    game.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 10)
                        .unwrap()
                        .stack(),
                    &["T-VEM", "BT18-065"]
                );
                assert!(game.players[0].trash.is_empty());
            }
        }
    }
}
