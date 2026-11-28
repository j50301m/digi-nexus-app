//! BT11-105 Fusionize（フュージョナイズ） — Black Option, play cost 1.
//! Effect: When you would use this card, if you have a [Snatchmon] in play, reduce the cost by 1.
//!         [Main] By placing 1 [Vemmon] or [Destromon] from your trash under 1 of your Digimon as its
//!           bottom digivolution card, you may digivolve 1 of your Digimon into 1 [Destromon] or
//!           [Galacticmon] from your trash for its digivolution cost.
//! Inherited: (none)
//! Security: [Security] You may reveal the top 3 cards of your deck. Play 1 [Vemmon] among them
//!           without paying the cost. Trash the rest.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Security]`: "You may reveal the top 3. Play 1 [Vemmon] free. Trash the rest." Optional
//!   reveal — a labeled gate (no reveal at all on decline), then play a revealed [Vemmon] free,
//!   direct owned play, then trash the remaining public slots.
//!
//! References: Q2133, §1-3-6, §15-7, §2-3-5-2.

use crate::card_query::catalog::bt11_105 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_105::DIGIVOLVE_SOURCE_PICK;
use crate::decision::prompt::catalog::bt11_105::DIGIVOLVE_TARGET_PICK;
use crate::decision::prompt::catalog::bt11_105::HOST_PICK;
use crate::decision::prompt::catalog::bt11_105::PLACE_CARD_PICK;
use crate::decision::prompt::catalog::bt11_105::PLACE_GATE;
use crate::decision::prompt::catalog::bt11_105::SEC_REVEAL_GATE;

use crate::decision::prompt::catalog::bt11_105::SEC_PLAY_PICK;

/// "1 [Vemmon] or [Destromon]" — a card NAMED [Vemmon] or [Destromon] (exact name, §2-3-1-2).
fn vemmon_or_destromon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_EXACT_1)
}
/// "1 [Destromon] or [Galacticmon]" Digimon — the digivolve target from trash.
fn destromon_or_galacticmon(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_EXACT_1) || d.matches_name(&query::NAME_EXACT_GALACTICMON))
}
/// "1 [Vemmon]" Digimon — the [Security] play target.
fn vemmon_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && r.matches_name(&query::PRINTED_1)
}

/// `play_cost_mods`: −1 while the controller has a [Snatchmon]-name card in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_2))
    });
    if has { 1 } else { 0 }
}

static MAIN_FUSIONIZE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            prompt: &HOST_PICK,
            auto_single: false,
        },
        accept: |card| vemmon_or_destromon(&card),
        count: CostCardCount::Exact(1),
        auto_all: false,
        prompt: &PLACE_CARD_PICK,
        below_top: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| then_digivolve_from_trash(ctx)),
});

/// "…you may digivolve 1 of your Digimon into 1 [Destromon] or [Galacticmon] from your trash for its
/// digivolution cost." Read on the trash the placement left (§15-8-3-7): the placed card is simply
/// gone from it, and every remaining index is the live one.
fn then_digivolve_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sources = ctx.all_digimons(Filter::your_digimon());
    // (source, trash_index, card) for trash [Destromon]/[Galacticmon] whose own preparation from the
    // trash has a payable path at full price.
    let mut digivolve_cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        let Some(d) = ctx.registry.get(c) else {
            continue;
        };
        if !destromon_or_galacticmon(&d) {
            continue;
        }
        for src in &sources {
            if ctx.trash_digivolution_payment_allows(src, i, &Payment::FULL) {
                digivolve_cands.push((src.clone(), i, c.clone()));
            }
        }
    }
    if digivolve_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Pick the SOURCE (each distinct source iid offered once).
    let mut src_opts: Vec<Iid> = Vec::new();
    for (s, _, _) in &digivolve_cands {
        if !src_opts.contains(s) {
            src_opts.push(s.clone());
        }
    }
    let Some(src) = ctx
        .pick_from_iids_prompt(src_opts, 0, 1, &DIGIVOLVE_SOURCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // §1-3-6 / §15-11-1: "1 [Destromon] or [Galacticmon] from your trash" is the controller's
    // choice — several may be in there.
    let for_src: Vec<(usize, CardId)> = digivolve_cands
        .iter()
        .filter(|(s, _, _)| *s == src)
        .map(|(_, i, c)| (*i, c.clone()))
        .collect();
    let opts: Vec<CardId> = for_src.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_TARGET_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((trash_index, _)) = for_src.get(j).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: p,
        target: src,
        trash_index,
        payment: Payment::FULL,
        requirements: crate::effect_evolution::catalog::bt11_105::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn security_reveal_vemmon(ctx: &ActivationCtx) -> RunResult {
    let deck_len = ctx.game.deck_len(ctx.controller);
    // "You may reveal the top 3" — an optional reveal: decline = no reveal at all.
    if deck_len == 0 {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SEC_REVEAL_GATE, |ctx| {
        Ok(Outcome::reveal(
            ctx.controller,
            3,
            RevealRemainder::Trash,
            |ctx, batch| {
                let revealed = ctx.revealed(&batch.clone());
                let play_offset = ctx.for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_one_revealed_where(ctx, &revealed, vemmon_digimon, &SEC_PLAY_PICK),
                )?;
                let mut ops = Vec::new();
                if let Some(offset) = play_offset {
                    ops.push(Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    });
                }
                ops.push(Op::TrashRevealed { batch });
                Ok(Outcome::Sequence(ops))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-105",
    name: "フュージョナイズ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(1),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By placing 1 [Vemmon] or [Destromon] from your trash under 1 of your Digimon as its bottom digivolution card, you may digivolve 1 of your Digimon into 1 [Destromon] or [Galacticmon] from your trash for its digivolution cost.",
                "【メイン】自分のトラッシュから、「ベムモン」か「デストロモン」1枚を自分のデジモン1体の進化元の下に置くことで、自分のデジモン1体を自分のトラッシュの「デストロモン」か「ラグナモン」1枚に進化コストを支払って進化できる。",
                "【主要】從我方廢卡區中，將1張「異眼獸」或「殲滅獸」放置在我方1隻數碼寶貝的進化元下面，我方1隻數碼寶貝可以耗費進化消耗值進化成我方廢卡區中1張「殲滅獸」或「末日浩劫獸」。",
                "【主要】可从我方的废弃区中，将1张“贝姆兽”或“歼灭兽”置于我方1只数码宝贝的进化源最下方，并可以支付进化费用，将我方1只数码宝贝进化成我方废弃区中的1张“歼灭兽”或“诸神黄昏兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may reveal the top 3 cards of your deck. Play 1 [Vemmon] among them without paying the cost. Trash the rest.",
                "【セキュリティ】自分のデッキの上から3枚オープンできる。その中の「ベムモン」1枚をコストを支払わずに登場させる。残りは破棄する。",
                "【安全區】可以從我方卡組最上面翻開3張卡片。其中1張「異眼獸」不需耗費消耗值即可登場。廢除其餘卡片。",
                "【安防】可以翻开我方卡组最上方的3张卡牌。不支付费用登场其中1张“贝姆兽”。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_FUSIONIZE_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_reveal_vemmon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SNATCHMON: CardDef = CardDef {
        number: "T-SNAT",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static VEMMON: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Destromon] in the trash whose printed line accepts a black Lv.4 source.
    static DESTROMON: CardDef = CardDef {
        number: "T-DEST",
        name: "デストロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Galacticmon] in the trash whose printed line also accepts a black Lv.4 source, at a
    // DIFFERENT cost — so which trash card the controller picks is visible in the memory paid.
    static GALACTICMON: CardDef = CardDef {
        number: "T-GAL",
        name: "ラグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A black Lv.4 host / digivolve source.
    static HOST4: CardDef = CardDef {
        number: "T-H4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn cost_reduced_with_snatchmon() {
        let reg = Registry::new(vec![&CARD, &SNATCHMON]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, &["T-SNAT"]));
        assert_eq!(reduction(&g), 1);
    }

    // [Main]: place a Vemmon from trash under a host, then digivolve another host into a Destromon
    // from the trash for its line cost (4).
    #[test]
    fn main_places_then_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &DESTROMON, &HOST4, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-105".into()];
        g.players[0].battle.push(inst(1, &["T-H4"])); // host for placement + §4-22 colour
        g.players[0].battle.push(inst(2, &["T-H4"])); // the digivolve source
        g.players[0].trash = vec!["T-VEM".into(), "T-DEST".into()]; // a Vemmon + a Destromon
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // place-card pick: choose the Vemmon.
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options.iter().position(|c| c == "T-VEM").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                // host pick (place under iid 1) / source pick (digivolve iid 2).
                DecisionKind::ChooseDigimon { options, .. } => {
                    // prefer iid 2 as the digivolve source when offered; else iid 1 as the host.
                    let pick = if options.contains(&2) && options.len() == 1 {
                        2
                    } else {
                        *options.first().unwrap_or(&1)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // A host now holds the Destromon on top (digivolved from trash).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEST")),
            "a source digivolved into Destromon from the trash"
        );
        // The Vemmon was placed under a host (it is now a digivolution card somewhere, off the trash).
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-VEM"),
            "the placed Vemmon left the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DEST"),
            "the digivolve-target Destromon left the trash"
        );
        // Paid the Fusionize use cost (1, no [Snatchmon] in play to reduce it) + the Destromon line
        // digivolution cost (4) = 5 total.
        assert_eq!(
            mem_before - crate::memory_from(c, 0),
            1 + 4,
            "paid the Fusionize use cost (1) + the Destromon digivolution cost (4)"
        );
    }

    /// §1-3-6 / §15-11-1: with BOTH a [Destromon] and a [Galacticmon] in the trash, the controller
    /// picks which one to digivolve into — the engine must not take the first one it finds.
    #[test]
    fn the_player_chooses_which_trash_card_to_digivolve_into() {
        let reg = Registry::new(vec![
            &CARD,
            &VEMMON,
            &DESTROMON,
            &GALACTICMON,
            &HOST4,
            &FILLER,
        ]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-105".into()];
        g.players[0].battle.push(inst(1, &["T-H4"])); // placement host AND digivolve source
        g.players[0].trash = vec!["T-VEM".into(), "T-DEST".into(), "T-GAL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut target_options: Vec<CardId> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    if let Some(i) = options.iter().position(|c| c == "T-VEM") {
                        e.answer_choice(Answer::Indices(vec![i])) // the card to place under a Digimon
                    } else {
                        target_options = options.clone();
                        let i = options.iter().position(|c| c == "T-GAL").unwrap_or(0);
                        e.answer_choice(Answer::Indices(vec![i])) // the DEARER digivolve target
                    }
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            target_options,
            vec!["T-DEST".to_string(), "T-GAL".to_string()],
            "both eligible trash cards were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAL")),
            "digivolved into the [Galacticmon] the controller chose"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DEST"),
            "the [Destromon] stayed in the trash"
        );
        assert_eq!(
            mem_before - crate::memory_from(c, 0),
            1 + 6,
            "paid the Fusionize use cost (1) + the chosen line's digivolution cost (6)"
        );
    }

    // [Main] Q2133: place a Vemmon even when there's NO Destromon/Galacticmon in the trash to digivolve
    // into — the placement still happens.
    #[test]
    fn main_places_even_without_digivolve_target() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &HOST4]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-105".into()];
        g.players[0].battle.push(inst(1, &["T-H4"]));
        g.players[0].trash = vec!["T-VEM".into()]; // a Vemmon, but NO Destromon/Galacticmon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Vemmon was placed under the host (Q2133), even with no digivolve target.
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            host.stack().contains(&"T-VEM".to_string()),
            "Vemmon placed under the host (Q2133)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-VEM"),
            "left the trash"
        );
    }

    // [Security]: reveal 3, play a [Vemmon] free, trash the rest.
    #[test]
    fn security_plays_vemmon_free() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-FILL"])); // p1 attacker
        // reveal top 3 (tail = top): VEMMON(o0), FILLER, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-VEM".into()];
        g.players[0].security = vec!["BT11-105".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // do the reveal
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEM")),
            "Vemmon played from the reveal for free"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "the rest trashed"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real use — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        let reg = Registry::new(vec![&CARD, &SNATCHMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-105".into()];
        g.players[0].battle.push(inst(1, &["T-SNAT"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10, "printed 1 − 1 = free");
    }
    #[test]
    fn declining_security_reveal_leaves_all_three_cards_unrevealed() {
        let reg = Registry::new(vec![&CARD, &VEMMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT11-105".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-VEM".into()];
        g.ensure_card_ids();
        let before = g.players[0].deck.clone();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.game().players[0].deck, before);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].deck, before);
        assert!(e.committed().players[0].battle.is_empty());
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { .. }))
        );
    }
}
