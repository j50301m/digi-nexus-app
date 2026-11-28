//! BT11-065 Snatchmon（スナッチモン） — Black Digimon, Lv.4, DP 6000, play cost 6, Champion, Unknown type, Unknown attr.
//! Digivolve: Black Lv.3: Cost 3.
//! Effect: [When Digivolving] You may place up to 2 [Vemmon] from your trash under this Digimon as its
//!           bottom digivolution cards. Then, if there are 4 or more [Vemmon] in this Digimon's
//!           digivolution cards, return 1 [Fusionize] from your trash to your hand.
//! Inherited: [All Turns][Once Per Turn] When [Vemmon] is placed from this Digimon's digivolution cards
//!           at the bottom of its owner's deck, unsuspend this Digimon, and it gains ＜Blocker＞ until
//!           the end of your opponent's turn.
//! Security: (none)

use crate::card_query::catalog::bt11_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_065::PLACE_GATE;
/// Count of [Vemmon]-named digivolution cards (strictly below the top) of `host`.
fn vemmon_in_stack(ctx: &Ctx, host: Iid) -> usize {
    ctx.game.instance(&host).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| query::PRINTED_1.matches(d))
            .count()
    })
}

/// The first [Fusionize]-named trash index of `player`, or `None`.
fn fusionize_trash_index(ctx: &Ctx, player: Pid) -> Option<usize> {
    ctx.game.trash(player).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "You may place up to 2 [Vemmon] from your trash …" — a labeled 0..2 trash pick (no gate, an
    // "up to N" optional mass pick is label-only). Empty candidate ⇒ no prompt. The
    // returned indices are positions in the CURRENT trash.
    let vemmon_picks = {
        let have_vemmon = ctx.game.trash(p).iter().any(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        });
        if have_vemmon {
            ctx.for_ordered_placement(
                ctx.pick_zone_cards_prompt(
                    p,
                    CardZone::Trash,
                    CardFilter::any().matches_name(&query::PRINTED_1),
                    0,
                    2,
                    &PLACE_GATE,
                ),
                &[],
            )?
        } else {
            Vec::new()
        }
    };
    if vemmon_picks.is_empty() {
        return return_fusionize(ctx, me);
    }
    Ok(Outcome::then_sequence(
        vec![Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Selected,
            player: p,
            host: me.clone(),
            indices: vemmon_picks,
            below_top: false,
        }],
        move |ctx, _| return_fusionize(ctx, me),
    ))
}

fn return_fusionize(ctx: &Ctx, me: Iid) -> RunResult {
    if vemmon_in_stack(ctx, me) < 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(match fusionize_trash_index(ctx, ctx.controller) {
        Some(index) => Outcome::Sequence(vec![Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Trash,
            indices: vec![index],
        }]),
        None => Outcome::Nothing,
    })
}

/// inherited M3 reactor: when a [Vemmon] under-card of THIS Digimon returns to the deck bottom,
/// unsuspend self + grant ＜Blocker＞ until the end of the opponent's turn.
fn on_vemmon_under_returned(ctx: &Ctx) -> RunResult {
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
    // Host-keyed: the host whose under-card returned is this carrier.
    if *host != me {
        return Ok(Outcome::Nothing);
    }
    // Gate on the returned card's name CONTAINING [Vemmon].
    if !ctx
        .registry
        .get(card.as_str())
        .is_some_and(|d| query::PRINTED_1.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::Unsuspend { iid: me.clone() },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-065",
    name: "スナッチモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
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
                "[When Digivolving] You may place up to 2 [Vemmon] from your trash under this Digimon as its bottom digivolution cards. Then, if there are 4 or more [Vemmon] in this Digimon's digivolution cards, return 1 [Fusionize] from your trash to your hand.",
                "【進化時】自分のトラッシュから、「ベムモン」2枚までをこのデジモンの進化元の下に置ける。その後、このデジモンの進化元に「ベムモン」が4枚以上あるとき、自分のトラッシュから、「フュージョナイズ」1枚を手札に戻す。",
                "【進化時】從我方廢卡區中，可將至多2張「異眼獸」放置在此數碼寶貝的進化元下面。之後，此數碼寶貝的進化元中有「異眼獸」4張以上時，從我方廢卡區中，將1張「化敵為己」放回手牌。",
                "【进化时】可以从我方的废弃区中，将最多2张“贝姆兽”置于此数码宝贝的进化源最下方。此后，当此数码宝贝的进化源中存在4张或更多“贝姆兽”时，从我方的废弃区中，将1张“合体吸收”放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When [Vemmon] is placed from this Digimon's digivolution cards at the bottom of its owner's deck, unsuspend this Digimon, and it gains ＜Blocker＞ until the end of your opponent's turn.",
                "【お互いのターン】[ターンに1回]このデジモンの進化元から、「ベムモン」がデッキの下に戻ったとき、このデジモンをアクティブにし、次の相手のターン終了まで、このデジモンは≪ブロッカー≫を得る。",
                "【雙方回合】［每回合1次］從此數碼寶貝的進化元中，將「異眼獸」放回卡組下面時，此數碼寶貝置為活動狀態，並在下一個對方回合結束前，此數碼寶貝獲得《格擋》。",
                "【双方的回合】[每回合1次]当从此数码宝贝的进化源中，将“贝姆兽”放回到卡组最下方时，将此数码宝贝转换为活跃状态，且直到下个对方的回合结束为止，此数码宝贝获得《阻挡者》效果。",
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
            When::DigivolutionCardReturnedToDeckBottom,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_vemmon_under_returned(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static FUSIONIZE: CardDef = CardDef {
        number: "T-FZ",
        name: "フュージョナイズ",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOPPER: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A [Main] source returning the host's bottom under-card (idx 0) to deck bottom (drives M3).
    fn return_bottom(ctx: &Ctx) -> RunResult {
        let me = ctx.self_iid.clone();
        let host = ctx
            .all_digimons(crate::FilterData::your_digimon())
            .into_iter()
            .find(|iid| Some(iid) != me.as_ref());
        match host {
            Some(h) => Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                    order: PlacementOrder::Choose,
                    host: h.clone(),
                    cards: crate::UnderCardSetData::Chosen(
                        vec![0]
                            .into_iter()
                            .map(|position| {
                                crate::SelectedUnderCardData::test_selected(h.clone(), position)
                            })
                            .collect(),
                    ),
                },
            ])),
            None => Ok(crate::OutcomeData::Nothing),
        }
    }
    static RETURNER: CardDef = CardDef {
        number: "T-RET",
        name: "Returner",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_bottom(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: place 2 [Vemmon] from trash under self; with 2 already under, the actual
    // count reaches 4 → return 1 [Fusionize] from trash to hand.
    #[test]
    fn places_vemmon_and_returns_fusionize_at_four() {
        let reg = Registry::new(vec![&CARD, &SRC, &VEM, &FUSIONIZE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        // Source stack already has 2 Vemmon under (so after placing 2 more → 4 in dv-cards).
        g.players[0]
            .battle
            .push(inst(1, &["T-VEM", "T-VEM", "T-SRC"], false));
        g.players[0].hand = vec!["BT11-065".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw fodder
        g.players[0].trash = vec!["T-VEM".into(), "T-FZ".into(), "T-VEM".into()];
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
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Pick positions 0/1 are the Vemmon at trash indices 0/2.
                DecisionKind::ChooseCards { min: 0, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                // Fusionize pick: take the sole [Fusionize].
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        let vem_under = me.stack().iter().filter(|x| *x == "T-VEM").count();
        assert_eq!(
            vem_under, 4,
            "4 [Vemmon] under Snatchmon after placing 2 more"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FZ".to_string()),
            "[Fusionize] returned to hand (≥4 Vemmon)"
        );
    }

    #[test]
    fn only_a_face_up_vemmon_returns_with_its_name() {
        let reg = Registry::new(vec![&CARD, &VEM, &TOPPER, &RETURNER]);
        for face_down in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 8;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["T-RET"], false));
            let mut host = inst(2, &["T-VEM", "BT11-065", "T-TOP"], true);
            if face_down {
                host.stack_mut()[0] = StackCard::down("T-VEM".into());
            }
            g.players[0].battle.push(host);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 1 });
            while r == StepResult::AwaitDecision {
                r = e.answer_choice(Answer::Bool(true));
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
            assert_eq!(host.suspended, face_down);
            assert_eq!(
                crate::has_keyword(c, &reg, 2, Property::Blocker),
                !face_down
            );
            assert_eq!(
                c.players[0].deck.first().map(|card| card.as_str()),
                Some("T-VEM")
            );
        }
    }
}
