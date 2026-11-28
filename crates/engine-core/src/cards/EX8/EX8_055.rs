//! EX8-055 Pyramidimon（ピラミディモン） — Digimon / Black / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Mineral]/[LIBERATOR].
//! Digivolve: Black Lv.5: Cost 4 (printed same-colour cost-area line).
//! [Effect]
//!   ＜Fragment ≪3≫＞ (When this Digimon would be deleted, by trashing any 3 of its digivolution cards,
//!     it isn't deleted.)
//!   [When Digivolving] [When Attacking] By trashing any 3 digivolution cards with the [Mineral] or
//!     [Rock] trait from your Digimon, this Digimon unsuspends and gains ＜Security A. +1＞ for the turn.
//!   [End of Your Turn] [Once Per Turn] You may place up to 3 cards with the [Mineral] or [Rock] trait
//!     from your trash as this Digimon's bottom digivolution cards.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q3937 — the [When Digivolving][When Attacking] cost may trash a total of 3 digivolution cards from
//!           MULTIPLE DIFFERENT Digimon of yours.
//!   Q3938/Q3986-style — a "by doing X" cost is ALL-OR-NOTHING: you cannot trash just 2; the effect
//!           requires trashing exactly the specified number (3).
//!   Q3939 — the [End of Your Turn] effect MAY place Digi-Egg cards with the [Mineral]/[Rock] trait from
//!           the trash (a Digi-Egg is a "card with the [Mineral] or [Rock] trait").
//!   Q3940 — if the [End of Your Turn] effect ACTIVATES, you must place at least 1 card; but you may
//!           choose NOT to activate it (then nothing is placed). Modeled: a labeled yes/no gate to
//!           activate, then place 1–3 (a mandatory pick of ≥1 once opted in).
//!
//! - digivolve: only the printed Black Lv.5 cost-4 line (mono-black).
//!
//! References: §15-7, §15-7-4, §16-37.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_055::PLACE_GATE;
use crate::decision::prompt::catalog::ex8_055::PLACE_PICK;
use crate::decision::prompt::catalog::ex8_055::TRASH3_GATE;
use crate::decision::prompt::catalog::ex8_055::TRASH3_PICK;

/// Whether `d` carries the [Mineral] or [Rock] trait.
fn is_mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_055::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex8_055::TRAIT_EXACT_2.matches(&d)
}

/// `[When Digivolving]`/`[When Attacking]`: by trashing any 3 [Mineral]/[Rock] dv cards from YOUR
/// Digimon, this Digimon unsuspends and gains ＜Security A. +1＞ for the turn.
static TRASH3_UNSUSPEND_SECA_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH3_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(|d| is_mineral_or_rock(&d)),
        count: CostCardCount::Exact(3),
        prompt: &TRASH3_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::Unsuspend { iid: me.clone() },
            Op::GrantKeyword {
                targets: vec![me],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            },
        ]))
    }),
});

/// `[End of Your Turn][Once Per Turn]`: you may place up to 3 [Mineral]/[Rock] cards from your trash as
/// this Digimon's bottom digivolution cards.
fn end_of_turn_place_from_trash(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn] only
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let trash_indices: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| is_mineral_or_rock(&d)))
        .map(|(i, _)| i)
        .collect();
    if trash_indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        // "up to 3" — a mass pick (label only, no per-card gate). Q3940: once activated, place ≥1.
        let opts: Vec<CardId> = trash_indices
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let picks =
            ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 1, 3, &PLACE_PICK), &[])?;
        let chosen: Vec<usize> = picks
            .iter()
            .filter_map(|&j| trash_indices.get(j).copied())
            .collect();
        if chosen.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
            player: p,
            host: me,
            indices: chosen,
            below_top: false, // BOTTOM digivolution cards
            order: PlacementOrder::Selected,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-055",
    name: "ピラミディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Fragment { count: 3 }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By trashing any 3 digivolution cards with the [Mineral] or [Rock] trait from your Digimon, this Digimon unsuspends and gains ＜Security A. +1＞ for the turn.",
                "【進化時】【アタック時】自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード3枚を破棄することで、このデジモンをアクティブにし、ターン終了まで、≪Sアタック+1≫を得る。",
                "【進化時】【攻擊時】從我方數碼寶貝的進化元中，廢除3張擁有「礦物型」/「礦石型」特徵的卡片，並將此數碼寶貝置為活動狀態、在回合結束前，獲得《S攻擊+1》。",
                "【进化时】【攻击时】可丢弃我方数码宝贝进化源中3张拥有“矿物型”/“矿石型”特征的卡牌，并将此数码宝贝转换为活跃状态，且直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] You may place up to 3 cards with the [Mineral] or [Rock] trait from your trash as this Digimon's bottom digivolution cards.",
                "【自分のターン終了時】[ターンに1回]自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード3枚までをこのデジモンの進化元の下に置ける。",
                "【我方回合結束時】［每回合1次］從我方廢卡區中，可將至多3張擁有「礦物型」/「礦石型」特徵的卡片放置在此數碼寶貝的進化元下面。",
                "【我方的回合结束时】[每回合1次]可以从我方的废弃区中，将最多3张拥有“矿物型”/“矿石型”特征的卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        // effect[0]/[1] [When Digivolving] / [When Attacking] trash-3 → unsuspend + timed SecA+1.
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH3_UNSUSPEND_SECA_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH3_UNSUSPEND_SECA_STAGES,
            },
        ),
        // effect[2] [End of Your Turn][Once Per Turn] place up to 3 from trash.
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_place_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Mineral] Lv.4 dv card (a valid trash-3 candidate / trash-source).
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
    // A [Rock] Lv.3 dv card.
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
    // A NON-[Mineral]/[Rock] dv card (never a trash-3 candidate).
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // A plain black Lv.5 digivolve base — not [Mineral]/[Rock], so it is never a trash candidate.
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN, &BLACK5, &SEC_TAMER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].deck = vec!["T-PLN".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    // [When Digivolving]: trash 3 [Mineral]/[Rock] digivolution cards (Q3937 — any of yours) → this
    // Digimon unsuspends and gains ＜Security A. +1＞. The base is suspended, so the unsuspend is a
    // visible change and not the board's starting state.
    // A digivolution card that bars effects from trashing it (the [X Antibody] inherited
    // clause shape, `UnderCardGuard::NameIs`), trait-matched so it is still a cost candidate.
    static GUARDED_UNDER: CardDef = CardDef {
        number: "T-GRD",
        name: "Guardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("Guardmon") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2 / §15-7-3 (Q2006 / Q1923): one of the three chosen digivolution cards is
    // guarded ⇒ the all-or-nothing cost is only part-performed ⇒ NO unsuspend, NO ＜Security
    // Attack +1＞.
    #[test]
    fn a_fixed_cost_rejects_a_guarded_card_before_accepting_three_payable_cards() {
        let reg = Registry::new(vec![
            &CARD,
            &MIN4,
            &ROCK3,
            &PLAIN,
            &BLACK5,
            &SEC_TAMER,
            &GUARDED_UNDER,
        ]);
        let mut g = base_game();
        g.players[0].battle.push(inst(
            1,
            &["T-MIN4", "T-RCK3", "T-GRD", "T-RCK3", "T-B5"],
            true,
        ));
        g.players[0].hand = vec!["EX8-055".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2])))),
                Answer::Indices(vec![0, 1, 3]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(
            me.stack().iter().any(|x| x == "T-GRD"),
            "the guarded digivolution card stayed in the stack"
        );
        assert_eq!(me.stack().len(), 3);
        assert!(!me.suspended);
        assert!(crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)));
    }

    #[test]
    fn when_digivolving_trash_three_unsuspends_and_grants_seca() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(
            1,
            &["T-MIN4", "T-RCK3", "T-MIN4", "T-RCK3", "T-B5"],
            true,
        ));
        g.players[0].hand = vec!["EX8-055".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["T-RCK3", "T-B5", "EX8-055"],
            "exactly the three chosen digivolution cards were trashed"
        );
        assert!(!me.suspended, "it unsuspended");
        assert!(crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)));
        assert_eq!(c.memory, 12 - 4, "the black Lv.5 line");
    }

    // Fewer than 3 [Mineral]/[Rock] digivolution cards → the all-or-nothing cost (Q3938) can't be
    // paid, so nothing is asked and the Digimon stays suspended.
    //
    // The stack carries 2 eligible cards plus a PLAIN one, which is what makes this load-bearing on
    // `is_mineral_or_rock`: drop the trait clause and the plain card completes the 3, the cost is
    // paid, and this test reddens. Measured, so no one re-derives it: loosening
    // `cands.len() < 3` alone is NOT observable — the downstream `picks.len() < 3` guard absorbs a
    // short pool and still returns `Nothing`. The "3" is pinned from ABOVE by the positive tests.
    #[test]
    fn when_digivolving_no_effect_with_only_two_eligible() {
        let reg = reg();
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN4", "T-RCK3", "T-PLN", "T-B5"], true));
        g.players[0].hand = vec!["EX8-055".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(me.stack().len(), 5, "nothing was trashed");
        assert!(me.suspended, "no unsuspend without the cost");
        assert!(!crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)));
    }

    // §15-7-4: trashing 3 digivolution cards is the player's choice — declining the labeled gate
    // keeps them and leaves this Digimon suspended.
    #[test]
    fn declining_the_trash3_gate_keeps_the_dv_cards() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(
            1,
            &["T-MIN4", "T-RCK3", "T-MIN4", "T-RCK3", "T-B5"],
            true,
        ));
        g.players[0].hand = vec!["EX8-055".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH3_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH3_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(saw_gate, "the trash-3 cost was offered as a gate");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack().len(),
            6,
            "declined → the 5 dv cards are all still there"
        );
        assert!(me.suspended, "declined → no unsuspend");
    }

    // [When Attacking]: the declaration suspends it, the box unsuspends it again — and the granted
    // ＜Security A. +1＞ is real: this one attack checks TWO security cards.
    #[test]
    fn when_attacking_unsuspends_and_the_granted_seca_checks_two() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(
            1,
            &["T-MIN4", "T-RCK3", "T-MIN4", "T-RCK3", "EX8-055"],
            false,
        ));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(!me.suspended, "unsuspended again after declaring");
        assert!(
            c.players[1].security.is_empty(),
            "＜Security A. +1＞ made this attack check both security cards"
        );
    }

    // [End of Your Turn][OPT] (Q3939/Q3940): opting in places the chosen [Mineral]/[Rock] trash cards
    // as the BOTTOM digivolution cards; a non-[Mineral]/[Rock] card is never even offered.
    #[test]
    fn end_of_turn_places_from_trash_at_the_bottom() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0; // Pass hands memory over, opening the end-of-turn window
        g.players[0]
            .battle
            .push(inst(1, &["T-B5", "EX8-055"], false));
        g.players[0].trash = vec!["T-MIN4".into(), "T-PLN".into(), "T-RCK3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Pass,
            // The options are only the two [Mineral]/[Rock] cards, so these indices are 0 and 1.
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["T-RCK3", "T-MIN4", "T-B5", "EX8-055"],
            "placed at the BOTTOM, under the existing digivolution card"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLN".to_string()],
            "the non-[Mineral]/[Rock] card was never a candidate"
        );
    }

    // Declining the gate (Q3940: activating is optional) places nothing.
    #[test]
    fn end_of_turn_declined_places_nothing() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0;
        g.players[0]
            .battle
            .push(inst(1, &["T-B5", "EX8-055"], false));
        g.players[0].trash = vec!["T-MIN4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[Answer::Bool(false)]);
        assert_eq!(
            e.committed().players[0].trash,
            vec!["T-MIN4".to_string()],
            "nothing left the trash"
        );
    }

    // No [Mineral]/[Rock] card in the trash → the box never asks at all.
    #[test]
    fn end_of_turn_skips_without_eligible_trash() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0;
        g.players[0]
            .battle
            .push(inst(1, &["T-B5", "EX8-055"], false));
        g.players[0].trash = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
        );
    }
}
