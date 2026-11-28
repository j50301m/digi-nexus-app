//! EX8-067 Close（クローズ） — Tamer / Black / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When any of your Digimon digivolve into a [Mineral] or [Rock] trait Digimon, by
//!     suspending this Tamer, place up to 2 cards with the [Mineral] or [Rock] trait from your trash
//!     as that Digimon's bottom digivolution cards.
//!   [Security] Play this card without paying the cost.
//! [Inherited] (none)
//! Q&A: Q3953 — [Mineral] or [Rock] trait Digi-Egg cards in the trash CAN be placed by this effect
//!   (a Digi-Egg is still a card with the trait; the placement targets by trait, not card type).
//!
//! References: §15-7-2, §15-7-4, §15-7-5, §4-4-2, §6-2-1-1, §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_067::SUSPEND_GATE;

use crate::decision::prompt::catalog::ex8_067::PLACE_PICK;

/// A card with the [Mineral] or [Rock] trait (Q3953: a trait-matched Digi-Egg counts — filtered by
/// trait only, no card-type gate).
fn mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_067::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex8_067::TRAIT_EXACT_2.matches(&d)
}

/// effect[0] `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_three(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// [Mineral]/[Rock] cards in your trash (Q3953: Digi-Eggs count — trait-only filter), by index.
fn mineral_rock_trash_slots(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| mineral_or_rock(&d)))
        .map(|(i, _)| i)
        .collect()
}

/// effect[1] `[Your Turn]`: when your Digimon digivolve into a [Mineral]/[Rock] Digimon, suspend this
/// Tamer and place up to 2 [Mineral]/[Rock] trash cards under it as bottom dv cards.
const WHEN_DIGIVOLVE_PLACE_UNDER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return false;
        };
        let host = iid.clone();
        // "ANY OF YOUR Digimon" digivolving INTO a [Mineral]/[Rock] Digimon — own side + the NEW top carries
        // the trait (after a digivolve the digivolved-into card is the top).
        if crate::find_instance(ctx.game, &host).is_none_or(|(o, _)| o != ctx.controller)
            || !top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| mineral_or_rock(&d))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: the suspend cost must be payable.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        // §15-7-4: paying the suspend is the player's choice. §15-7-5: it may be paid even when the
        // trash holds nothing to place, so the trash is NOT checked before the cost.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { iid, .. } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let host = iid.clone();
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the trash is read, and chosen from, on the post-cost board.
            // "up to 2" is a mass pick (labeled, not gated) — it counts the place, it is not a
            // second chance to decline the suspend the cost already took.
            let trash_cands = mineral_rock_trash_slots(ctx);
            if trash_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let cards: Vec<CardId> = trash_cands
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            let indices: Vec<usize> = ctx
                .for_ordered_placement(ctx.pick_from_cards_prompt(cards, 0, 2, &PLACE_PICK), &[])?
                .iter()
                .filter_map(|&pos| trash_cands.get(pos).copied())
                .collect();
            if indices.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Selected,
                player: p,
                host,
                indices,
                below_top: false, // "bottom digivolution cards" (§4-4-2)
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX8-067",
    name: "クローズ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a [Mineral] or [Rock] trait Digimon, by suspending this Tamer, place up to 2 cards with the [Mineral] or [Rock] trait from your trash as that Digimon's bottom digivolution cards.",
                "【自分のターン】自分のデジモンが特徴に「鉱物型」/「鉱石型」を持つデジモンに進化したとき、このテイマーをレストさせることで、自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード2枚までをそのデジモンの進化元の下に置く。",
                "【我方回合】我方數碼寶貝進化成擁有「礦物型」/「礦石型」特徵的數碼寶貝時，使此馴獸師休息，從我方廢卡區中，將至多2張擁有「礦物型」/「礦石型」特徵的卡片放置在該數碼寶貝的進化元下面。",
                "【我方的回合】当我方数码宝贝进化成拥有“矿物型”/“矿石型”特征的数码宝贝时，可将此驯兽师转换为休息状态，并从我方的废弃区中，将最多2张拥有“矿物型”/“矿石型”特征的卡牌置于该数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_set_three(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVE_PLACE_UNDER_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Mineral]-trait Lv.4 (the digivolved-INTO top) with a printed Lv.3 line.
    static MINERAL: CardDef = CardDef {
        number: "T-MIN",
        name: "ゴーレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MINERAL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A NON-[Mineral]/[Rock] Lv.4 top (same line) — the trait gate must reject it.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 [Rock] base to sit under the digivolved top.
    static ROCK3: CardDef = CardDef {
        number: "T-RK3",
        name: "ゴツモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A [Rock]-trait Digi-Egg in the trash (Q3953: a trait-matched egg is placeable).
    static ROCK_EGG: CardDef = CardDef {
        number: "T-RKEGG",
        name: "ゴロモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The file charged 3; the printed card charges 4. The site swapped this Tamer's cost with
    // EX8-065's on the `_P2` faces, and both files copied the swap. Set `play_cost` back to
    // `Some(3)` to fail.
    #[test]
    fn playing_this_tamer_costs_four() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX8-067".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(before - e.committed().memory, 4, "printed play cost 4");
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-067"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Start of Your Turn] negative: >2 memory → no set (revert-proof for the `<= 2` gate).
    #[test]
    fn start_of_turn_no_set_above_two() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 5; // memory_for(p0) = 5 > 2
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-067"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 5, "no set when memory > 2");
    }

    // [Your Turn] when your Digimon digivolves INTO a [Mineral] Digimon → suspend the Tamer, place up to
    // 2 [Mineral]/[Rock] trash cards (here a [Rock] Digi-Egg, Q3953) under that Digimon.
    #[test]
    fn digivolve_into_mineral_suspends_and_places_from_trash() {
        let reg = Registry::new(vec![&CARD, &MINERAL, &ROCK3, &ROCK_EGG, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-067"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-RK3"])); // the Lv.3 [Rock] base to digivolve
        g.players[0].hand = vec!["T-MIN".into()];
        g.players[0].trash = vec!["T-RKEGG".into()]; // a [Rock] Digi-Egg to place (Q3953)
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
            .find(|i| i.iid == 2)
            .expect("the digivolved host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-MIN"),
            "digivolved into [Mineral]"
        );
        assert!(
            host.stack().iter().any(|s| s == "T-RKEGG"),
            "the [Rock] Digi-Egg was placed under it from the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // Direct-body negative: digivolving into a NON-[Mineral]/[Rock] top → the trait gate rejects, so no
    // suspend / no placement (revert-proof for the trait gate).
    #[test]
    fn digivolve_into_non_trait_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &ROCK3, &ROCK_EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-067"]));
        g.players[0].battle.push(on_field(2, &["T-RK3", "T-PL4"])); // digivolved into a NON-trait top
        g.players[0].trash = vec!["T-RKEGG".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "digivolving into a non-[Mineral]/[Rock] top never suspends or places"
        );
    }

    // Direct-body: into a [Mineral] top with a [Rock] egg in trash → suspend + place op present.
    #[test]
    fn body_places_trait_card_from_trash() {
        let reg = Registry::new(vec![&CARD, &MINERAL, &ROCK3, &ROCK_EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-067"]));
        g.players[0].battle.push(on_field(2, &["T-RK3", "T-MIN"])); // [Mineral] top
        g.players[0].trash = vec!["T-RKEGG".into()];
        // The gate (yes) is the run's first question, then the mass pick.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends this Tamer as the cost, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::PlaceTrashCardsUnder {
                            host: 2,
                            below_top: false,
                            ..
                        }
                    )),
                    "places the trash trait card under the host as a bottom dv card, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // §15-7-4: declining the gate pays nothing — no suspend, no placement.
    #[test]
    fn declining_the_gate_never_suspends() {
        let reg = Registry::new(vec![&CARD, &MINERAL, &ROCK3, &ROCK_EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-067"]));
        g.players[0].battle.push(on_field(2, &["T-RK3", "T-MIN"]));
        g.players[0].trash = vec!["T-RKEGG".into()];
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Bool(true))),
        )]; // the activation gate
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "answering no to the suspend gate leaves the Tamer unsuspended and places nothing"
        );
    }

    // §15-7-5: accepting the gate pays the suspend even when the trash holds no [Mineral]/[Rock]
    // card — the cost is paid, nothing is placed.
    #[test]
    fn accepting_the_gate_suspends_even_with_an_empty_trash() {
        let reg = Registry::new(vec![&CARD, &MINERAL, &ROCK3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-067"]));
        g.players[0].battle.push(on_field(2, &["T-RK3", "T-MIN"]));
        g.players[0].trash = vec!["T-OPP".into()]; // no [Mineral]/[Rock] card to place
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
            "the suspend is paid regardless of what the trash holds, got {ops:?}"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::PlaceTrashCardsUnder { .. })),
            "nothing is placed when the trash holds no trait card, got {ops:?}"
        );
    }

    // [Security]: a checked Close is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX8-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-067")),
            "the Tamer played from security for free"
        );
    }
}
