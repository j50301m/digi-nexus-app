//! BT17-051 Argomon（アルゴモン） — Digimon / Green·Purple / Lv.6 / DP 13000 / play 13 / digivolve Green·Purple 5
//!   from Lv.5 / Mega / Virus / [Mutant].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 [Argomon]: Cost 4
//!         [On Play] [When Digivolving] You may place up to 4 level 5 or lower [Argomon] from your
//!           trash as this Digimon's bottom digivolution cards. Then, delete up to 4 levels' total
//!           worth of your opponent's Digimon. For every 2 [Argomon] in this Digimon's digivolution
//!           cards, add 1 to this level deletion effect's maximum.
//!         [All Turns] This Digimon gets +1000 DP for every 2 [Argomon] in its digivolution cards.
//!         [Opponent's Turn] None of your opponent's Tamers can unsuspend.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q2806 — "up to 4" lets you place any number from 1 to 4 (or none); placing fewer is allowed.
//!   Q2807 — a "Lv.-" (level-less) opponent Digimon has NO level, so it CANNOT be chosen as a target
//!     for the "delete up to N levels' total worth" effect.
//!
//! Q&A references: Q2965.

use crate::card_query::catalog::bt17_051 as query;

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_051::DELETE_LEVEL_PICK;
use crate::decision::prompt::catalog::bt17_051::PLACE_ARGOMON_PICK;

/// "[Argomon]" — a card whose name contains "Argomon" (alias-aware, §A7).
fn argomon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_ARGOMON.matches(&d)
}
/// "level 5 or lower [Argomon]" Digimon.
fn lv5_or_lower_argomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && argomon(d)
        && d.printed_level().matches(|lv| lv <= 5)
}

/// How many [Argomon] sit in `host`'s digivolution cards (stack BELOW the active top) right now.
fn argomon_under_count(ctx: &Ctx, host: Iid) -> usize {
    let Some(inst) = ctx.game.instance(&host) else {
        return 0;
    };
    // The under-card index domain already excludes the active top (the Argomon itself).
    inst.under_cards(ctx.registry)
        .filter(|(_, d)| argomon(*d))
        .count()
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // (1) "you may place up to 4 Lv.≤5 [Argomon] from your trash as the bottom digivolution cards."
    let trash_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(lv5_or_lower_argomon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !trash_cands.is_empty() {
        let opts: Vec<CardId> = trash_cands.iter().map(|(_, c)| c.clone()).collect();
        let cap = (trash_cands.len()).min(4) as u8;
        // "up to 4" — label-only mass pick (0 = decline).
        let chosen = ctx.for_ordered_placement(
            ctx.pick_from_cards_prompt(opts, 0, cap, &PLACE_ARGOMON_PICK),
            &[],
        )?;
        let indices: Vec<usize> = chosen
            .iter()
            .filter_map(|&j| trash_cands.get(j).map(|(i, _)| *i))
            .collect();
        if !indices.is_empty() {
            ops.push(Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Selected,
                player: p,
                host: me.clone(),
                indices,
                below_top: false, // "bottom digivolution cards"
            });
        }
    }
    if ops.is_empty() {
        // Nothing placed: the delete step is judged on the stack as it stands.
        return then_delete_levels(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        then_delete_levels(ctx, me)
    }))
}

/// "Then, delete up to 4 levels' total worth of your opponent's Digimon. For every 2 [Argomon] in
/// this Digimon's digivolution cards, add 1 to this level deletion effect's maximum." — the
/// [Argomon] are counted on the stack AFTER the placement (§15-8-3-7), so cards the placement really
/// added count and a blocked placement adds nothing.
fn then_delete_levels(ctx: &Ctx, me: Iid) -> RunResult {
    let cap = 4 + (argomon_under_count(ctx, me) / 2) as i32;
    let chosen =
        ctx.pick_sum_capped_level_prompt(Filter::opponent_digimon(), cap, &DELETE_LEVEL_PICK)?;
    let ops: Vec<Op> = Simultaneous::Delete { targets: chosen }.into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}
/// Opponent recipient: a Tamer top.
fn opponent_tamer(def: &FieldCard<'_>, _: crate::CardInstanceRead<'_>) -> bool {
    def.is_tamer()
}

pub static CARD: CardDef = CardDef {
    number: "BT17-051",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 [Argomon]: Cost 4
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name_exact: Some("アルゴモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may place up to 4 level 5 or lower [Argomon] from your trash as this Digimon's bottom digivolution cards. Then, delete up to 4 levels' total worth of your opponent's Digimon. For every 2 [Argomon] in this Digimon's digivolution cards, add 1 to this level deletion effect's maximum.",
            "【登場時】【進化時】自分のトラッシュから、Lv.5以下の「アルゴモン」4枚までをこのデジモンの進化元の下に置ける。その後、Lv.合計4まで、相手のデジモンを消滅させる。このデジモンの進化元の「アルゴモン」2枚ごとに、このLv.消滅効果の上限+1。",
            "【登場時】【進化時】從我方廢卡區中，可將至多4張Lv.5以下的「阿爾戈獸」放置在此數碼寶貝的進化元下面。之後，消滅對方Lv.合計至多4的數碼寶貝。此數碼寶貝的進化元中每有2張「阿爾戈獸」，此Lv.消滅效果的上限+1。",
            "【登场时】【进化时】可以从我方的废弃区中，将最多4张等级不高于Lv.5的“阿耳戈兽”置于此数码宝贝的进化源最下方。此后，消灭对方Lv.数值合计最高为4的数码宝贝。此数码宝贝的进化源中每存在2张“阿耳戈兽”，此Lv.消灭效果的上限+1。",
        ),
    }],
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
    ],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Counted {
                count: |pctx| {
                    pctx.count_under(pctx.self_iid.as_ref()?, |_, d| argomon(d))
                        .pairs()
                        .nonzero()
                },
                grants: &[CountedModifier::Dp(1000)],
            },
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(opponent_tamer),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Unsuspend)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARGO_LV5: CardDef = CardDef {
        number: "T-ARG5",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static ARGO_LV3: CardDef = CardDef {
        number: "T-ARG3",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_LV3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_LV5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A level-less opponent Digimon (a Tamer treated as Digimon — Q2807 it cannot be a level target).
    static FOE_NO_LEVEL: CardDef = CardDef {
        number: "T-FNL",
        name: "Foenolvlmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        // level intentionally None
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: +1000 DP per 2 [Argomon] under (4 Argomon under → +2000).
    #[test]
    fn dp_scales_with_argomon_under() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // BT17-051 on top of 4 Argomon under-cards → +1000 × (4/2) = +2000 → 15000.
        g.players[0].battle.push(inst(
            1,
            &["T-ARG3", "T-ARG3", "T-ARG3", "T-ARG3", "BT17-051"],
            false,
        ));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            13000 + 2000,
            "+1000 per 2 Argomon under"
        );
    }

    // [Opponent's Turn] aura: opponent Tamers can't unsuspend on the opponent's turn.
    #[test]
    fn opp_tamers_cant_unsuspend() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-051"], false));
        g.players[1].battle.push(inst(10, &["T-TAM"], true));
        crate::persistent_test_support::assert_unsuspend_allowed(&g, &reg, 10, false);
        let locked = |g: &Game, iid| {
            crate::collect_modifiers(g, &reg, iid)
                .contains(&Modifier::Restrict(Restriction::Unsuspend))
        };
        assert!(
            locked(&g, 10),
            "opponent Tamer locked on the opponent's turn"
        );
        g.turn = 0;
        assert!(!locked(&g, 10), "aura off on the controller's own turn");
    }

    // [On Play]/[When Digivolving]: place 2 Lv.≤5 Argomon from trash; then delete up to 4 levels.
    // 2 placed → +1 to max (4 + 2/2 = 5), so delete a Lv.5 (5 ≤ 5).
    #[test]
    fn places_argomon_then_deletes_levels() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV5, &ARGO_LV3, &FOE_LV5, &FOE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ARG5"], false)); // the Lv.5 Argomon source (cost-4 line)
        g.players[0].hand = vec!["BT17-051".into()];
        g.players[0].trash = vec!["T-ARG3".into(), "T-ARG3".into()]; // two Lv.3 Argomon to place
        g.players[0].deck = vec!["T-ARG5".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F5"], false)); // Lv.5 foe → deletable when cap ≥ 5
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
                // Lv.5 [Argomon] source matches both the cost-5 colour line and the cost-4
                // special line → ChooseMode over sorted-distinct costs [4, 5]; index 0 = cost 4.
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                // the "place up to 4" pick — place both Argomon (indices 0 and 1).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                // the level-sum-capped delete — pick the Lv.5 foe.
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    let pick: Vec<crate::Iid> = options.into_iter().filter(|i| *i == 10).collect();
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(pick))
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
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("self");
        // The stack now has the 1 original Argomon source + 2 placed Argomon under BT17-051.
        assert!(
            me.stack().iter().filter(|x| *x == "T-ARG3").count() == 2,
            "2 Argomon placed under"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 foe was deleted (cap 4 + 1)"
        );
    }

    // box0 [On Play] (same body as box1 [When Digivolving], but via a normal hand play): delete an
    // opponent Digimon whose level fits within the base cap of 4 (no Argomon placed).
    #[test]
    fn on_play_deletes_up_to_4_levels() {
        let reg = Registry::new(vec![&CARD, &FOE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-051".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // Lv.3 ≤ 4
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            // Trash is empty → no "place Argomon" pause at all; the only pause is the level-capped
            // delete pick.
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 foe deleted (within the base cap of 4)"
        );
    }

    // Q2807: a level-less opponent Digimon cannot be chosen for the level-total delete.
    #[test]
    fn level_less_foe_excluded() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV5, &FOE_NO_LEVEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ARG5"], false));
        g.players[0].hand = vec!["BT17-051".into()];
        g.players[0].deck = vec!["T-ARG5".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FNL"], false)); // level-less → never offered
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_levelless_option = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Two digivolve lines (cost-5 dual-colour + cost-4 special) → ChooseMode; pick index 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])), // place none
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    if options.contains(&10) {
                        saw_levelless_option = true;
                    }
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_levelless_option,
            "Q2807: the level-less foe is excluded from the level-total delete pool"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the level-less foe survives"
        );
    }
}
