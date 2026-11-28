//! EX3-023 Plesiomon（プレシオモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, [Plesiosaur], Data, rarity SR.
//! Digivolve: Blue Lv.5, cost 3.
//! Effect: [When Digivolving] You may play 1 blue level 3 Digimon card or 1 level 4 or lower Digimon
//!         card with [Aqua] or [Sea Animal] in one of its traits from 1 of your blue Digimon's
//!         digivolution cards without paying the cost. Then, you may place 1 blue Digimon card from
//!         your hand under this Digimon as its bottom digivolution card.
//! Inherited: [All Turns][Once Per Turn] When you play a Digimon from digivolution cards, you may
//!            return 1 of your opponent's Digimon of the same level to the bottom of its owner's deck.
//! Security: (none)
//!
//! - Digivolve line = Blue Lv.5 cost 3 (the EX1-020 Plesiomon reprint; the official Q&A header, over
//!   the dump).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_023::PLACE_PICK;
use crate::decision::prompt::catalog::ex3_023::PLAY_PICK;
use crate::decision::prompt::catalog::ex3_023::RETURN_GATE;
use crate::decision::prompt::catalog::ex3_023::RETURN_PICK;

/// Whether an under-card def qualifies for clause 1: a blue Lv.3 Digimon, OR a ≤Lv4 Digimon with
/// [Aqua] or [Sea Animal] in a trait.
fn playable_under(d: LiveCard<'_>) -> bool {
    if d.printed_card_type() != CardType::Digimon {
        return false;
    }
    let blue_l3 = d.printed_level().equal_to(3) && d.printed_colors().contains(&Color::Blue);
    let aqua_le4 = d.printed_level().matches(|l| l <= 4)
        && has_aqua_trait(&d, &crate::card_query::catalog::ex3_023::TRAIT_CONTAINS_1);
    blue_l3 || aqua_le4
}

/// `(host, stack_index, card)` for every clause-1-eligible under-card sitting UNDER the top of one of
/// the controller's BLUE battle-area Digimon.
fn under_candidates(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        if !ctx
            .game
            .effective_colors(ctx.registry, &inst.iid())
            .contains(&Color::Blue)
        {
            continue;
        }
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if playable_under(d) {
                out.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    out
}

fn place_under_self(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // Clause 2 — place 1 blue Digimon card from hand under THIS Digimon (optional).
    let hand_cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Blue)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if !hand_cands.is_empty() {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        if let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first()
            && let Some(&hand_index) = hand_cands.get(pos)
        {
            ops.push(Op::PlaceHandCardUnderAsDigivolution {
                host: me,
                hand_index,
                bottom: true,
            });
        }
    }
    Ok(ops_or_nothing(ops))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = under_candidates(ctx);
    let ops = if !cands.is_empty() {
        ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (0, 1),
                &PLAY_PICK,
            ),
        )?
        .first()
        .cloned()
        .map(|selected| Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        })
        .into_iter()
        .collect()
    } else {
        Vec::new()
    };
    if ops.is_empty() {
        place_under_self(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            place_under_self(ctx, me)
        }))
    }
}

/// inherited `[All Turns][OPT]` `When::WhenPlayed` gated on `from_digivolution`: when YOU play a
/// Digimon from digivolution cards, you may return 1 opponent Digimon of the SAME LEVEL to deck bottom.
fn on_play_from_dvc_return(ctx: &ActivationCtx) -> RunResult {
    let levels: Vec<CardNumber<u8>> = ctx
        .event
        .digimon_plays()
        .filter(|play| play.player == ctx.controller && play.from_digivolution())
        .filter_map(|play| top_card_def(ctx.game, ctx.registry, play.iid.clone()))
        .map(|d| d.effective_level())
        .collect();
    let targets = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |card| card.effective_level())
                .matches(|level| levels.contains(&level))
        })
        .collect::<Vec<_>>();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let Some(t) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &RETURN_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: t,
            top: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-023",
    name: "プレシオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PLESIOSAUR],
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
                "[When Digivolving] You may play 1 blue level 3 Digimon card or 1 level 4 or lower Digimon card with [Aqua] or [Sea Animal] in one of its traits from 1 of your blue Digimon's digivolution cards without paying the cost. Then, you may place 1 blue Digimon card from your hand under this Digimon as its bottom digivolution card.",
                "【進化時】青の自分のデジモン1体の進化元から、青のLv.3のデジモンカードか特徴に「水棲」を含むLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、自分の手札から、青のデジモンカード1枚をこのデジモンの進化元の下に置ける。",
                "【進化時】從我方1隻藍色數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡或含有「水棲」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，從我方手牌中，1張藍色的數碼寶貝卡可以放置在此數碼寶貝的進化元下面。",
                "【进化时】可以从我方1只蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌或特征中包含“水栖”且等级不高于Lv.4的数码宝贝卡牌。此后，可以从我方的手牌中，将1张蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When you play a Digimon from digivolution cards, you may return 1 of your opponent's Digimon of the same level to the bottom of its owner's deck.",
                "【お互いのターン】［ターンに1回］進化元から自分のデジモンが登場したとき、そのデジモンと同じLv.の相手のデジモン1体をデッキの下に戻せる。",
                "【雙方回合】［每回合1次］我方數碼寶貝從進化元中登場時，將對方1隻和該數碼寶貝相同Lv.的數碼寶貝放回卡組下面。",
                "【双方的回合】[每回合1次]当我方的数码宝贝从进化源中登场时，可以将对方1只与该数码宝贝Lv.相同的数码宝贝放回到其卡组最下方。",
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
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_play_from_dvc_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A blue Lv.3 buried under the source (clause-1 play candidate).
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
    // A blue hand Digimon (clause-2 place-under candidate).
    static BLUEHAND: CardDef = CardDef {
        number: "T-BH",
        name: "BlueHandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Lv.3 Digimon (the same-level return target for the inherited box).
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A host whose [Main] plays its under-card at stack_index 0 out as a fresh Digimon (drives the
    // "played from digivolution cards" trigger while Plesiomon sits buried as an under-card).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayUnderCardAsDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(1),
                                0,
                            ),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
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

    // [When Digivolving]: play the blue Lv.3 under-card (clause 1) and place a blue hand card under
    // Plesiomon (clause 2). Plesiomon is on TOP here, so its inherited return box is dormant.
    #[test]
    fn digivolving_plays_under_and_places_hand() {
        let reg = Registry::new(vec![&CARD, &BASE5, &BLUE3, &BLUEHAND, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        // iid 1: Blue Lv.5 source over a blue Lv.3 (T-B3) → the clause-1 play candidate.
        g.players[0].battle = vec![inst(1, &["T-B3", "T-B5"])];
        g.players[0].hand = vec!["EX3-023".into(), "T-BH".into()];
        g.players[0].deck = vec!["T-B5".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle = vec![inst(10, &["T-F3"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut gates = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
                if gates == 2 {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| { i.stack_top().is_some_and(|card| card == "T-B3") })
                    );
                }
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    if gates == 2 {
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| { i.stack_top().is_some_and(|card| card == "T-B3") })
                        );
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let plesio = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("プレシオモン");
        assert_eq!(plesio.stack_top().map(String::as_str), Some("EX3-023"));
        assert!(
            plesio.stack().iter().any(|x| x == "T-BH"),
            "blue hand card placed under Plesiomon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3"))
        );
        // Plesiomon on top → its inherited return box is dormant, so the opponent stays.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no inherited return while on top"
        );
    }

    // Inherited [All Turns][OPT]: while Plesiomon is buried as an under-card, playing a Digimon from
    // digivolution cards lets you return an opponent Digimon of the SAME level to the deck bottom.
    #[test]
    fn inherited_returns_same_level_on_play_from_dvc() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &HOST, &FOE3, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // iid 1: HOST top, Plesiomon (inherited reactor) at index 1, blue Lv.3 (T-B3) at index 0.
        g.players[0].battle = vec![inst(1, &["T-B3", "EX3-023", "T-HOST"])];
        g.players[1].battle = vec![inst(10, &["T-F3"]), inst(11, &["T-F5"])];
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The played card (T-B3, Lv.3) triggered the inherited return of the same-level (Lv.3) opp.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "same-level opp returned"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "returned to deck bottom"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 opp stays (different level)"
        );
    }
}
