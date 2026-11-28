//! EX10-025 Sunarizamon（スナリザモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Reptile]/[LIBERATOR]. (Rule) Trait: Has [Mineral] Type.
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect]
//!   [On Play] You may place 2 cards with the [Mineral] or [Rock] trait from your trash as 1 of your
//!     [Mineral] or [Rock] trait Digimon's bottom digivolution cards.
//!   (Rule) Trait: Has [Mineral] Type.
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete
//!     1 of your opponent's Digimon with a play cost of 4 or less.
//! [Security] (none)
//! Q&A:
//!   Q5078 — with 2+ [Mineral]/[Rock] cards in the trash you MUST place 2 whenever possible (you can't
//!     place just 1); Q5079 — with only 1 such card in the trash you may place that 1.
//!
//! - digivolve: only the printed Black Lv.2 cost-0 line (mono-black, no SDC per oracle).
//!
//! - The inherited trigger checks the original host traits captured before trashing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_025::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_025::HOST_PICK;
use crate::decision::prompt::catalog::ex10_025::PLACE_CARDS_PICK;
use crate::decision::prompt::catalog::ex10_025::PLACE_GATE;

/// A card with the [Mineral] or [Rock] trait.
fn mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_025::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex10_025::TRAIT_EXACT_2.matches(&d)
}

/// `[On Play]`: optionally place min(2, available) [Mineral]/[Rock] trash cards as a [Mineral]/[Rock]
/// host Digimon's bottom digivolution cards (Q5078 — exactly 2 when 2+ available; Q5079 — 1 when 1).
fn on_play_place_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // [Mineral]/[Rock] trash cards (index + card).
    let trash_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| mineral_or_rock(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Hosts = your field Digimon with the [Mineral]/[Rock] trait (effective, so a granted trait counts).
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| mineral_or_rock(&d)))
        .collect();
    if trash_cands.is_empty() || hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        // Q5078/Q5079: place EXACTLY min(2, available) — no under-placing at the cap.
        let n = trash_cands.len().min(2) as u8;
        let Some((picks, host)) = ctx.for_ordered_placement(
            ctx.choose_cards_and_host(
                trash_cands.iter().map(|(_, card)| card.clone()).collect(),
                vec![CardZone::Trash; trash_cands.len()],
                (n, n),
                &hosts,
                false,
                &PLACE_CARDS_PICK,
                &HOST_PICK,
            ),
            &[CardZone::Battle],
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let chosen = picks
            .iter()
            .filter_map(|&j| trash_cands.get(j).map(|(i, _)| *i))
            .collect();
        Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
            player: p,
            host,
            indices: chosen,
            below_top: false, // "bottom digivolution cards"
            order: PlacementOrder::Selected,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited M1 reactor: when an effect trashes this card from a digivolution stack, delete 1 opponent
/// Digimon with play cost ≤ 4.
fn inherited_trashed_delete(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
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
    number: "EX10-025",
    name: "スナリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    rule_traits: &["鉱物型"],
    effect_texts: &[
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
                "[On Play] You may place 2 cards with the [Mineral] or [Rock] trait from your trash as 1 of your [Mineral] or [Rock] trait Digimon's bottom digivolution cards.",
                "【登場時】自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード2枚を特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体の進化元の下に置ける。",
                "【登場時】從我方廢卡區中，可將2張擁有「礦物型」/「礦石型」特徵的卡片放置在我方1隻擁有「礦物型」/「礦石型」特徵的數碼寶貝的進化元下面。",
                "【登场时】可以从我方的废弃区中，将2张拥有“矿物型”/“矿石型”特征的卡牌置于我方1只拥有“矿物型”/“矿石型”特征的数码宝贝进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，消灭对方1只登场费用不高于4的数码宝贝。",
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
                run: |ctx| on_play_place_from_trash(ctx),
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    trashed_from_host_with_traits(
                        ctx,
                        &[
                            &crate::card_query::catalog::ex10_025::TRAIT_EXACT_1,
                            &crate::card_query::catalog::ex10_025::TRAIT_EXACT_2,
                        ],
                    )
                })),
                run: |ctx| inherited_trashed_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Mineral]-trait Lv.4 card (trash-source / [Mineral]/[Rock] host top).
    static MIN4: CardDef = CardDef {
        number: "T-MIN4",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    // A [Rock]-trait Lv.3 card.
    static ROCK3: CardDef = CardDef {
        number: "T-RCK3",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A non-[Mineral]/[Rock] card (never a trash-source; a non-host if on top).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Rock]-trait Lv.4 host over Sunarizamon (for the trash reactor).
    static ROCK_HOST: CardDef = CardDef {
        number: "T-ROCK",
        name: "RockHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that trashes the bottom dv card (index 0 = Sunarizamon) of iid 1.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: with 2 [Mineral]/[Rock] trash cards + a [Mineral] host, place BOTH under the host as
    // its bottom digivolution cards (Q5078 — exactly 2). Pure `run` (revert-proof via the op count).
    #[test]
    fn on_play_places_two_under_host() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        // Host = a [Mineral] Digimon (iid 1). Trash = 2 eligible + 1 plain (index 2, ineligible).
        g.players[0].battle.push(inst(1, &["T-MIN4"]));
        g.players[0].trash = vec!["T-MIN4".into(), "T-RCK3".into(), "T-PLN".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 1, 2,
        ]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(9), // self is the just-played Sunarizamon (not on field in this pure test)
            Some("EX10-025".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 9 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_play_place_from_trash(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::PlaceTrashCardsUnder { host: expected_instance_0, below_top: false, indices, .. } if expected_instance_0.eq(&ctx.game.test_reference(1)) && (indices.len() == 2))),
                    "places exactly 2 [Mineral]/[Rock] trash cards under the host, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // box #0 [On Play] (real drive): playing Sunarizamon places 2 [Mineral]/[Rock] trash cards under a
    // [Mineral]/[Rock] host's bottom digivolution cards.
    #[test]
    fn on_play_real_places_two_under_host() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MIN4"])); // the host
        g.players[0].hand = vec!["EX10-025".into()];
        g.players[0].trash = vec!["T-MIN4".into(), "T-RCK3".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            &host.stack()[..2],
            &["T-RCK3".to_string(), "T-MIN4".to_string()],
            "both trash cards placed at the bottom of the host's digivolution cards"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-MIN4"));
        assert!(!c.players[0].trash.iter().any(|x| x == "T-RCK3"));
    }

    #[test]
    fn one_selection_places_reversed_sources_without_ordering_the_host() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MIN4"]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec!["T-MIN4".into(), "T-RCK3".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1]);
        assert_eq!(
            e.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
                2, 1, 0
            ]))))),
            StepResult::Idle,
            "choose the host first and the sources top-to-bottom without another order window"
        );
        let state = e.committed();
        let host = state.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            &[
                "T-MIN4".to_string(),
                "T-RCK3".to_string(),
                "T-MIN4".to_string()
            ]
        );
        assert_eq!(state.players[0].trash, vec!["T-PLN".to_string()]);
    }

    // [On Play] REVERT-PROOF: no [Mineral]/[Rock] host Digimon → no prompt, no-op.
    #[test]
    fn on_play_skips_without_host() {
        let reg = Registry::new(vec![&CARD, &MIN4, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        // Only a NON-[Mineral]/[Rock] Digimon on field → no valid host.
        g.players[0].battle.push(inst(1, &["T-PLN"]));
        g.players[0].trash = vec!["T-MIN4".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(9),
            Some("EX10-025".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 9 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                on_play_place_from_trash(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no [Mineral]/[Rock] host → the effect is skipped"
        );
    }

    // Inherited: an effect trashes Sunarizamon from a digivolution stack → delete 1 opponent Digimon
    // with play cost ≤4. Revert-sensitive through the real engine.
    #[test]
    fn effect_trash_deletes_opponent_le4() {
        let reg = Registry::new(vec![&CARD, &ROCK_HOST, &TRASHER, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can ActivateMain
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-025", "T-ROCK"])); // Sunarizamon at stack index 0
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // deletable ≤4 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX10-025")),
            "Sunarizamon was trashed from the digivolution cards"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4 opponent Digimon was deleted by the reactor"
        );
    }
}
