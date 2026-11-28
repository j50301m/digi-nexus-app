//! EX8-047 Sunarizamon（スナリザモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Reptile]/[LIBERATOR]. (Rule) Trait: Has [Mineral] Type.
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Mineral] or [Rock] trait and 1
//!     card with the [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck.
//!   (Rule) Trait: Has [Mineral] Type.
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete
//!     1 of your opponent's Digimon with a play cost of 4 or less.
//! [Security] (none)
//!

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_047::GROUP_MINERAL_OR_ROCK;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_047::GROUP_LIBERATOR;

use crate::decision::prompt::catalog::ex8_047::DELETE_PICK;
use crate::decision::prompt::catalog::ex8_047::REVEAL_ADD;

/// A card with the [Mineral] or [Rock] trait.
fn mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_047::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex8_047::TRAIT_EXACT_2.matches(&d)
}

/// A card with the [LIBERATOR] trait.
fn liberator(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_047::TRAIT_EXACT_3.matches(&d)
}

/// `[On Play]`: reveal top 3, forced add ≤1 [Mineral]/[Rock] + ≤1 [LIBERATOR], rest → deck bottom.
fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group = |accept: fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                let n = eligible.len().min(1) as u8; // forced "add 1" per criterion, up to availability
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // Keep shared candidates so distinct cards can fill both roles.
            let a = group(mineral_or_rock, &GROUP_MINERAL_OR_ROCK);
            let b = group(liberator, &GROUP_LIBERATOR);

            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, vec![a, b], &REVEAL_ADD)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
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
    number: "EX8-047",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Mineral] or [Rock] trait and 1 card with the [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「鉱物型」/「鉱石型」を持つカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「礦物型」/「礦石型」特徵的卡片和擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“矿物型”/“矿石型”特征的卡牌和1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play_reveal_add(ctx),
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
                            &crate::card_query::catalog::ex8_047::TRAIT_EXACT_1,
                            &crate::card_query::catalog::ex8_047::TRAIT_EXACT_2,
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

    // A [Mineral]-trait card (group A candidate).
    static MINERAL_CARD: CardDef = CardDef {
        number: "T-MIN",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    // A [LIBERATOR]-trait card (group B candidate).
    static LIB_CARD: CardDef = CardDef {
        number: "T-LIB",
        name: "Libmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A non-matching card (returned to deck bottom).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Rock]-trait Lv.4 host over Sunarizamon (for the trash reactor).
    static ROCK_HOST: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that trashes the bottom digivolution card (index 0 = Sunarizamon) of iid 1.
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
    // The opponent Digimon with play cost ≤4 to be deleted by the reactor.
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

    // [On Play]: reveals a [Mineral] card + a [LIBERATOR] card + a plain → force-adds the first two,
    // returns the plain to deck bottom. Driven through the real engine.
    #[test]
    fn on_play_adds_mineral_and_liberator() {
        let reg = Registry::new(vec![&CARD, &MINERAL_CARD, &LIB_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX8-047".into()];
        // Deck top→down: MINERAL (offset0), LIB (offset1), PLAIN (offset2). Top = Vec tail.
        g.players[0].deck = vec!["T-PLAIN".into(), "T-LIB".into(), "T-MIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MIN"),
            "the [Mineral] card was added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LIB"),
            "the [LIBERATOR] card was added"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PLAIN"),
            "the plain card was NOT added"
        );
    }

    // Inherited: an effect trashes Sunarizamon from a digivolution stack → delete 1 opponent Digimon
    // with play cost ≤4. Revert-sensitive: without the body no opponent Digimon is deleted.
    #[test]
    fn effect_trash_deletes_opponent_le4() {
        let reg = Registry::new(vec![&CARD, &ROCK_HOST, &TRASHER, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can ActivateMain
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX8-047", "T-ROCK"])); // Sunarizamon at stack index 0
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // deletable ≤4 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                .any(|i| i.stack().iter().any(|x| x == "EX8-047")),
            "Sunarizamon was trashed from the digivolution cards"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4 opponent Digimon was deleted by the reactor"
        );
    }

    #[test]
    fn reveal_keeps_all_available_overlapping_roles() {
        for seat in [0, 1] {
            let filler = &crate::cards::card_bt1_010::CARD;
            let matched = &CARD;
            let reg = Registry::new(vec![&CARD, filler]);
            for count in [0usize, 1, 2] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 10;
                g.next_iid = 100;
                g.players[0].hand = vec![CARD.number.into()];
                g.players[0].deck = vec![filler.number.into(); 3 - count];
                g.players[0]
                    .deck
                    .extend(std::iter::repeat_n(matched.number.into(), count));
                let script = if count == 0 {
                    vec![]
                } else {
                    vec![Answer::Indices((0..count).collect())]
                };
                let mut e =
                    Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
                crate::cards::common::act_scripted_with_placement_order(
                    &mut e,
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    },
                    &script,
                );
                assert_eq!(e.committed().players[seat].hand.len(), count);
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .all(|card| card.number() == matched.number)
                );
                assert_eq!(e.committed().players[seat].deck.len(), 3 - count);
            }
        }
    }
}
