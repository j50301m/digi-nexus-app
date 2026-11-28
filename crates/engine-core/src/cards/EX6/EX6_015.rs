//! EX6-015 Xiangpengmon（シャンポンモン） — Digimon / Blue / Lv.6 / DP 12000 / play cost 12 / Mega / Vaccine /
//!   [Holy Bird]. (Rule) Trait: Has [Aquatic] type.
//! Digivolve: Blue Lv.5: Cost 4.
//! [Effect]
//!   [On Play] [When Digivolving] You may place up to 3 of your other blue Digimon as this Digimon's
//!     bottom digivolution cards. Then, return all other level 4 or lower Digimon to the hand. For
//!     each digivolution card this effect placed, add 1 to this effect's level maximum.
//!   [Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, you may
//!     play 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in one of its traits from this
//!     Digimon's digivolution cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3709, Q3710, Q3711.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_015::PLACE_PICK;
use crate::decision::prompt::catalog::ex6_015::PLAY_GATE;
use crate::decision::prompt::catalog::ex6_015::PLAY_PICK;

/// The chosen Digimon's printed level, if any (a level-less Digimon reads `None`).
fn printed_level(ctx: &Ctx, iid: Iid) -> CardNumber<u8> {
    top_card_def(ctx.game, ctx.registry, iid).map_or(CardNumber::ABSENT, |d| d.effective_level())
}

fn return_other_digimon(ctx: &Ctx, me: Iid, level_max: u8) -> RunResult {
    let ops = Simultaneous::ReturnToHand {
        targets: ctx
            .all_digimons(Filter::any_digimon())
            .into_iter()
            .filter(|iid| *iid != me)
            .filter(|iid| printed_level(ctx, iid.clone()).matches(|level| level <= level_max))
            .collect(),
    }
    .into_ops();
    Ok(ops_or_nothing(ops))
}

/// box 1 `[On Play][When Digivolving]`: place up to 3 other blue Digimon under self, then return all
/// other Lv.≤(4+actually placed) Digimon to hand.
fn on_play_place_and_return(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Clause 1 — "place up to 3 of your OTHER blue Digimon" (mass "up to N" pick, label only).
    let cands = ctx.all_digimons(
        Filter::your_digimon()
            .color(Color::Blue)
            .exclude(Some(me.clone())),
    );
    let placed: Vec<Iid> = if cands.is_empty() {
        Vec::new()
    } else {
        ctx.pick_from_iids_prompt(cands, 0, 3, &PLACE_PICK)?
    };
    let ops = Simultaneous::PlaceUnder {
        targets: placed,
        host: me.clone(),
    }
    .into_ops();
    if ops.is_empty() {
        return return_other_digimon(ctx, me, 4);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
        let placed = applied
            .reports()
            .iter()
            .enumerate()
            .map(|(index, _)| applied.count(index))
            .sum::<usize>();
        return_other_digimon(ctx, me, 4u8.saturating_add(placed.min(3) as u8))
    }))
}

/// box 2 `[Your Turn][Once Per Turn]` `When::WhenUnderPlaced`: an effect added to this Digimon's
/// digivolution cards → may play a Lv.≤5 [Aqua]/[Sea Animal] under-card from THIS Digimon free.
fn on_under_placed_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Eligible under-card positions: below the top, a Lv.≤5 Digimon whose traits contain [Aqua] or
    // [Sea Animal] (substring match over trait NAMES — "Aqua" also matches "Aquatic"/"Aquabeast" etc.).
    let cands: Vec<usize> = inst
        .under_cards(ctx.registry)
        .filter(|&(_, d)| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 5)
                // "[Aqua] or [Sea Animal] in one of its traits" — over PRINTED + rule traits
                // (a card like EX6-013 Xiquemon carries [Aquatic] only as a rule-trait).
                && has_aqua_trait(&d, &crate::card_query::catalog::ex6_015::TRAIT_CONTAINS_1)
        })
        .map(|(pos, _)| pos)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-015",
    name: "シャンポンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BIRD],
    rule_traits: &["水棲型"],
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
                "[On Play] [When Digivolving] You may place up to 3 of your other blue Digimon as this Digimon's bottom digivolution cards. Then, return all other level 4 or lower Digimon to the hand. For each digivolution card this effect placed, add 1 to this effect's level maximum.",
                "【登場時】【進化時】青の他の自分のデジモン3体までをこのデジモンの進化元の下に置ける。その後、Lv.4以下の他のデジモン全てを手札に戻す。この効果で進化元に置いた1枚ごとに、この効果のLv.上限+1。",
                "【登場時】【進化時】可將我方至多3隻其他藍色的數碼寶貝放置在此數碼寶貝的進化元下面。之後，將其他Lv.4以下的數碼寶貝全數放回手牌。每有1張以此效果放置在進化元的卡片，此效果的Lv.上限+1。",
                "【登场时】【进化时】可以将我方最多3只其它的蓝色数码宝贝置于此数码宝贝的进化源最下方。此后，将其它所有等级不高于Lv.4的数码宝贝放回到手牌中。通过此效果每放置1张进化源，此效果的Lv.数值上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, you may play 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in one of its traits from this Digimon's digivolution cards without paying the cost.",
                "【自分のターン】[ターンに1回]効果でこのデジモンの進化元が増えたとき、このデジモンの進化元から、特徴に「水棲」を含むLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］因效果增加此數碼寶貝的進化元時，從此數碼寶貝的進化元中，1張含有「水棲」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，可以从此数码宝贝的进化源中，不支付费用登场1张特征中包含“水栖”且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| on_play_place_and_return(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_place_and_return(ctx),
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_under_placed_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Aqua]-family Digimon (the box-2 eligible under-card).
    static AQUA5: CardDef = CardDef {
        number: "T-AQ5",
        name: "Aqua5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // box 1 via a hard PLAY from hand: place 0 blue Digimon (none available) → base level max 4 →
    // return all other Lv.≤4 Digimon (both players), keeping Lv.5/6 (Q3711 — return runs at 0 placed).
    #[test]
    fn box1_returns_lv4_and_lower_when_zero_placed() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-015".into()];
        // Your Lv.5 (kept) — NOT blue-eligible-to-place since it stays a candidate only if placed; here
        // we place 0, so it must survive (Lv.5 > max 4).
        g.players[0].battle.push(inst(2, &["T-B5"]));
        g.players[1].battle.push(inst(3, &["T-B4"])); // opponent Lv.4 → returned
        g.players[1].battle.push(inst(4, &["T-OPP6"])); // opponent Lv.6 → kept
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // "place up to 3": choose NONE (place 0).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "your Lv.5 survives (> max 4)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "opponent Lv.4 returned to hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 4),
            "opponent Lv.6 survives"
        );
        // Xiangpengmon itself ("all OTHER") is never returned.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-015")),
            "Xiangpengmon stays in play (all OTHER)"
        );
    }

    // box 1: place 1 blue Digimon under self → level max becomes 5 → a Lv.5 opponent Digimon is now
    // also returned. The placed source leaves the field (becomes a dv card) and is NOT returned.
    #[test]
    fn box1_scaling_lifts_level_max_and_placed_source_leaves() {
        static OPP5: CardDef = CardDef {
            number: "T-OPP5",
            name: "Opp5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-015".into()];
        g.players[0].battle.push(inst(2, &["T-B4"])); // your OTHER blue Lv.4 — the place-under source
        g.players[1].battle.push(inst(3, &["T-OPP5"])); // opponent Lv.5 → returned once max = 5
        g.players[1].battle.push(inst(4, &["T-OPP6"])); // opponent Lv.6 → kept
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // "place up to 3": choose the blue Lv.4 (iid 2) if offered.
                    if options.contains(&2) {
                        e.answer_choice(Answer::Iids(vec![2]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let xiang = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX6-015"))
            .expect("Xiangpengmon in play");
        assert!(
            xiang.stack().iter().any(|x| x == "T-B4"),
            "the blue Lv.4 became a bottom digivolution card of Xiangpengmon"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "opponent Lv.5 returned (max lifted to 5)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 4),
            "opponent Lv.6 survives"
        );
    }

    // effect[1] `[When Digivolving]`: the same box-1 body off the DIGIVOLVE entry (both tests above
    // enter through `[On Play]`). Digivolving onto the blue Lv.5, placing one other blue Digimon
    // under, lifts the return's level maximum to 5.
    #[test]
    fn when_digivolving_places_and_returns_with_lifted_level_max() {
        static OPP5: CardDef = CardDef {
            number: "T-OPP5",
            name: "Opp5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-015".into()];
        g.players[0].battle.push(inst(2, &["T-B5"])); // the blue Lv.5 digivolve target
        g.players[0].battle.push(inst(3, &["T-B4"])); // your OTHER blue Lv.4 — the place-under source
        g.players[0].deck = vec!["T-B4".into()]; // for the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(4, &["T-OPP5"])); // opponent Lv.5 → returned once max = 5
        g.players[1].battle.push(inst(5, &["T-OPP6"])); // opponent Lv.6 → kept
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Iids(vec![3])], // "place up to 3": the other blue Lv.4
        );
        let c = e.committed();
        let xiang = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Xiangpengmon in play");
        assert_eq!(
            xiang.stack(),
            vec![
                "T-B4".to_string(), // the placed source became the BOTTOM digivolution card
                "T-B5".to_string(),
                "EX6-015".to_string(),
            ],
            "the placement went under the digivolved stack"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the placed source left the field"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 4),
            "opponent Lv.5 returned (1 placed lifts the maximum to 5)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 5),
            "opponent Lv.6 survives"
        );
    }

    // box 2: an effect adds a Lv.5 [Aqua] Digimon under Xiangpengmon on your turn → may play it from
    // under, free. Driven by a helper card whose [Main] places a trash card under Xiangpengmon.
    #[test]
    fn box2_plays_aqua_under_card_on_effect_placement() {
        static PLACER: CardDef = CardDef {
            number: "T-PLC",
            name: "Placermon",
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
                        // place trash card 0 under host iid 1 (Xiangpengmon), below the top.
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlaceTrashCardsUnder {
                                order: PlacementOrder::Choose,
                                player: 0,
                                host: ctx.game.test_reference(1),
                                indices: vec![0],
                                below_top: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AQUA5, &PLACER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-015"])); // Xiangpengmon (host / reactor)
        g.players[0].battle.push(inst(2, &["T-PLC"])); // the placer
        g.players[0].trash = vec!["T-AQ5".into()]; // the Lv.5 [Aqua] card to be placed then played
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-AQ5".to_string()]),
            "the Lv.5 [Aqua] under-card was played out as a fresh Digimon (free)"
        );
        assert_eq!(CARD.rule_traits, ["水棲型"], "(Rule) Trait [Aquatic]");
    }

    // REVERT-PROOF for box 2's [Aqua]/[Sea Animal] gate: a placed non-[Aqua] under-card must NOT be
    // playable (no eligible under-card ⇒ the box never asks).
    #[test]
    fn box2_ignores_non_aqua_under_card() {
        static PLAIN5: CardDef = CardDef {
            number: "T-PL5",
            name: "Plain5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::MACHINE], // NOT Aqua/Sea Animal
            ..CardDef::EMPTY
        };
        static PLACER: CardDef = CardDef {
            number: "T-PLC",
            name: "Placermon",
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
                            crate::OpData::PlaceTrashCardsUnder {
                                order: PlacementOrder::Choose,
                                player: 0,
                                host: ctx.game.test_reference(1),
                                indices: vec![0],
                                below_top: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN5, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-015"]));
        g.players[0].battle.push(inst(2, &["T-PLC"]));
        g.players[0].trash = vec!["T-PL5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // The non-[Aqua] card stayed a digivolution card of Xiangpengmon (never played out).
        let xiang = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("シャンポンモン");
        assert!(
            xiang.stack().iter().any(|x| x == "T-PL5"),
            "non-[Aqua] card stays under (not played)"
        );
    }
}
