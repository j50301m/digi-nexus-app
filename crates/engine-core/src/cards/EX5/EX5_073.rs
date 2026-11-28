//! EX5-073 GraceNovamon（グレイスノヴァモン） — Digimon / Red·Blue / Lv.7 / DP 15000 / play 15 / Mega / Vaccine / [Galaxy].
//! Digivolve: Red·Blue Lv.6: Cost 6 (§4-24 OR → two single-colour lines).
//!   [Special Digivolution Condition] [DNA Digivolve] [Apollomon]+[Dianamon]: Cost 0.
//! [Effect]
//!   ＜Security A. +1＞ ＜Blocker＞
//!   [When Digivolving][When Attacking] If DNA digivolving, trash any 8 digivolution cards from your
//!     opponent's Digimon. Then, delete 1 of their Digimon with as many or fewer digivolution cards as
//!     this Digimon.
//!   [All Turns] When this Digimon would leave the battle area by an opponent's effect, by trashing 2
//!     same-level cards in this Digimon's digivolution cards, prevent it from leaving.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q3686/Q3689 — "trash any 8" spreads across MULTIPLE opponent Digimon, as many as possible.
//!   Q3687 — the [When Attacking] activation runs ONLY the "then delete" half (not the trash-8). Q3688
//!   — the "then delete" half runs even when NOT DNA digivolving.
//!
//! References: §1-3-2, §15-4-1, §15-8-3, §15-8-3-7, §2-3-1-2, §4-3-2, §8-2-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_073::DELETE_PICK;
use crate::decision::prompt::catalog::ex5_073::LEVEL_MODE;
use crate::decision::prompt::catalog::ex5_073::PREVENT_GATE;
use crate::decision::prompt::catalog::ex5_073::TRASH2_PICK;
use crate::decision::prompt::catalog::ex5_073::TRASH8_PICK;

/// `[When Digivolving]/[When Attacking]`: (Part A, DNA-digivolve only) trash any 8 opponent
/// digivolution cards spread across the combined opponent under-card pool (Q3686/Q3689 — as many as
/// possible); (Part B, always) delete 1 opponent Digimon whose POST-trash §4-3-2 digivolution-card
/// count is ≤ this Digimon's count. Emitted as one op batch so the delete precedes any trash-raised
/// trigger.
fn dna_trash_then_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // Part A — "If DNA digivolving, trash any 8 …" (only on a DNA digivolve; never on attack).
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        let mut pool: Vec<(Iid, usize, CardId)> = Vec::new();
        for iid in ctx.all_digimons(Filter::opponent_digimon()) {
            if let Some(inst) = ctx.game.instance(&iid) {
                for (pos, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
                    pool.push((iid.clone(), pos, source_id.to_string()));
                }
            }
        }
        if !pool.is_empty() {
            // MANDATORY (no "may"): trash min(8, pool) — §1-3-2 do-what-you-can (Q3689).
            let want = u8::try_from(pool.len().min(8)).unwrap_or(u8::MAX);
            let picks = ctx.choose_under_locations_prompt(
                &pool
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (want, want),
                &TRASH8_PICK,
            )?;

            ops.extend(
                Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
                    cards: picks,
                    count: None,
                })
                .into_ops(),
            );
        }
    }
    if ops.is_empty() {
        // Nothing trashed (a non-DNA digivolve, or an empty pool): the delete is judged on the
        // board as it stands.
        return then_delete_within_own_dv_count(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        then_delete_within_own_dv_count(ctx, me)
    }))
}

/// Part B — "Then, delete 1 of their Digimon with as many or fewer digivolution cards as this
/// Digimon" (ALWAYS, Q3688). Both counts are read on the board AFTER Part A's trash (§15-8-3-7), so
/// a stack the trash really thinned qualifies and one whose trash was blocked keeps its cards.
fn then_delete_within_own_dv_count(ctx: &Ctx, me: Iid) -> RunResult {
    let me_count = digivolution_card_count(ctx.game, me);
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| digivolution_card_count(ctx.game, iid) <= me_count)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(target) => Outcome::Sequence(vec![Op::Delete {
                iid: target.clone(),
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[All Turns]` `When::WouldLeave`: when this Digimon would leave by an OPPONENT's effect, optionally
/// trash 2 same-level own digivolution cards to prevent the leave.
static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-keyed (also swept to board observers)
        }
        // "by an opponent's effect" — only an opponent-caused leave.
        if by_player != Some(1 - ctx.controller) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL_MODE,
            pair_prompt: &TRASH2_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-073",
    name: "グレイスノヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // Printed "Red·Blue Lv.6 cost 6" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] [Apollomon]+[Dianamon]: Cost 0 — the printed line names only the two
    // Digimon (no colour/level), carried by the NEW-3 `dna_card_reqs` pair.
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: None,
        },
        right: DnaSourceSpec {
            color: None,
            level: None,
        },
        cost: 0,
    }],
    // Brackets-only "[X]" = the §2-3-1-2 EXACT-name wording (an ACE still
    // qualifies through its `also_named` alias).
    dna_card_reqs: &[[
        Some(DnaCardReq::Is("アポロモン")),
        Some(DnaCardReq::Is("ディアナモン")),
    ]],
    traits: &[crate::TypeTrait::GALAXY],
    properties: &[Property::SecurityAttack(1), Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking] If DNA digivolving, trash any 8 digivolution cards from your opponent's Digimon. Then, delete 1 of their Digimon with as many or fewer digivolution cards as this Digimon.",
                "【進化時】【アタック時】ジョグレス進化していたなら、相手のデジモンの進化元を選んで8枚破棄する。その後、進化元の枚数がこのデジモン以下の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】若進行合體進化，選擇並廢除8張對方數碼寶貝的進化元卡。之後，消滅對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝。",
                "【进化时】【攻击时】若进行了合步进化，则选择并丢弃对方数码宝贝的8张进化源。此后，消灭对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area by an opponent's effect, by trashing 2 same-level cards in this Digimon's digivolution cards, prevent it from leaving.",
                "【お互いのターン】このデジモンが相手の効果でバトルエリアを離れるとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、離れない。",
                "【雙方回合】此數碼寶貝因對方的效果即將離開戰鬥區時，從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，即不會離開。",
                "【双方的回合】当此数码宝贝因对方的效果将要离开战斗区时，可丢弃此数码宝贝进化源中2张Lv.相同的卡牌，并使此数码宝贝不会离开。",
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
                run: |ctx| dna_trash_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dna_trash_then_delete(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED6: CardDef = CardDef {
        number: "T-R6",
        name: "アポロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "ディアナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter of iid 1 by effect (drives the [On Deletion]-adjacent WouldLeave prevent).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Regression: the DNA line requires the NAMES [Apollomon]+[Dianamon] — a red Lv.6
    // that is NOT named Apollomon no longer satisfies the line (the old colour+level
    // approximation accepted any red Lv.6 + blue Lv.6). Revert `dna_card_reqs` to `&[]` (and the
    // sides to red/blue Lv.6) → the mismatched pair DNA-digivolves → this fails.
    #[test]
    fn dna_requires_the_printed_names() {
        static RED6_OTHER: CardDef = CardDef {
            number: "T-R6X",
            name: "ボルケーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED6_OTHER, &BLUE6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-R6X"], false)); // red Lv.6, NOT [Apollomon]
        g.players[0].battle.push(inst(2, &["T-B6"], false)); // blue Lv.6 [Dianamon]
        g.players[0].hand = vec!["EX5-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX5-073".to_string()),
            "a non-[Apollomon] red Lv.6 does not satisfy the named DNA line (r={r:?})"
        );
        // The named pair still works in EITHER order (§8-2-2 swap): Dianamon listed first.
        let reg2 = Registry::new(vec![&CARD, &RED6, &BLUE6, &FILL]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 8;
        g2.memory = 5;
        g2.next_iid = 100;
        g2.players[0].battle.push(inst(1, &["T-B6"], false)); // [Dianamon] as source A
        g2.players[0].battle.push(inst(2, &["T-R6"], false)); // [Apollomon] as source B
        g2.players[0].hand = vec!["EX5-073".into()];
        g2.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e2 = Engine::new(g2, &reg2);
        let mut r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r2 = match e2.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e2.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e2.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX5-073")),
            "[Apollomon]+[Dianamon] DNA-digivolves in either order"
        );
    }

    // Regression (Is-vs-Contains discriminator): brackets-only "[Apollomon]" is the
    // §2-3-1-2 EXACT name — a synthetic strict-superset name must NOT fill the side (the pool's
    // only strict container today is [Apollomon ACE], which legitimately qualifies through its
    // `also_named` alias; this pins the variant choice). Revert `DnaCardReq::Is` to `Contains`
    // on this card → the pair fuses → this fails.
    #[test]
    fn dna_named_line_rejects_apollomon_superset_name() {
        static APOLLO_SUPER: CardDef = CardDef {
            number: "T-ASUP",
            name: "アポロモン Wizard",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &APOLLO_SUPER, &BLUE6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-ASUP"], false));
        g.players[0].battle.push(inst(2, &["T-B6"], false)); // the real [Dianamon]
        g.players[0].hand = vec!["EX5-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        // Drain to Idle so a WRONGLY-accepted fusion cannot hide behind a pending decision
        // (`committed()` on a stalled run is the pre-action state — a vacuous pass).
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX5-073".to_string()),
            "a strict-superset [Apollomon…] name does not satisfy the exact [Apollomon] side"
        );
    }

    // DNA digivolve (Apollomon red Lv.6 + Dianamon blue Lv.6): [When Digivolving] trashes 8 opponent
    // digivolution cards spread across two hosts, then deletes 1 opponent whose post-trash count ≤ 2.
    #[test]
    fn dna_when_digivolving_trashes_eight_then_deletes() {
        let reg = Registry::new(vec![&CARD, &RED6, &BLUE6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-R6"], false)); // red Lv.6 source
        g.players[0].battle.push(inst(2, &["T-B6"], false)); // blue Lv.6 source
        g.players[0].hand = vec!["EX5-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-2-3 draw
        // Opponent pool = exactly 8 under-cards: iid 10 has 5 under, iid 11 has 3 under.
        g.players[1].battle.push(inst(
            10,
            &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL"],
            false,
        )); // 5 under + top
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL", "T-FILL", "T-FILL"], false)); // 3 under + top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The trash-8 mass pick (min==max==8, pool==8): trash all offered.
                DecisionKind::ChooseCards { options, .. } => {
                    e.answer_choice(Answer::Indices((0..options.len()).collect()))
                }
                // Part B delete pick.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // All 8 opponent under-cards were trashed → both hosts reduced to their top only.
        let s10 = c.players[1].battle.iter().find(|i| i.iid == 10);
        let s11 = c.players[1].battle.iter().find(|i| i.iid == 11);
        let survivors = c.players[1].battle.len();
        // One of the two (post-trash count 0 ≤ 2) was deleted by Part B; the other has 0 under-cards.
        assert_eq!(
            survivors, 1,
            "Part B deleted 1 of the two count-0 opponents"
        );
        let remaining = s10.or(s11).expect("one host survives");
        assert_eq!(
            remaining.stack().len(),
            1,
            "its 8→0 digivolution cards were trashed"
        );
    }

    // Q3688: a NORMAL (non-DNA) digivolve skips Part A (no trash-8) but STILL runs Part B (delete).
    #[test]
    fn non_dna_digivolve_still_deletes_without_trashing() {
        let reg = Registry::new(vec![&CARD, &RED6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-R6"], false)); // red Lv.6 → normal digivolve source (cost 6)
        g.players[0].hand = vec!["EX5-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        // Opponent iid 10 (count 1 ≤ me's count 1 → deletable) with an under-card that must NOT be trashed.
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_trash_pick = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    saw_trash_pick = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&0)]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !saw_trash_pick,
            "Part A (trash-8) did NOT run on a non-DNA digivolve"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Q3688: Part B deleted the opponent"
        );
    }

    // Q3687: [When Attacking] runs ONLY Part B (delete) — the trash-8 does not run on attack.
    #[test]
    fn attack_only_deletes_le_count() {
        let reg = Registry::new(vec![&CARD, &RED6, &BLUE6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        // GraceNovamon over 2 under-cards (count 2), able to attack.
        let mut atk = inst(1, &["T-R6", "T-B6", "EX5-073"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // iid 10: count 3 (> 2 → NOT deletable, its under-cards must stay). iid 11: count 1 (≤ 2 → deletable).
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-FILL", "T-FILL"], false)); // 3 under
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL"], false)); // 1 under
        // Two security cards so ＜Security A. +1＞ (checks 2) doesn't empty the stack into a game-over.
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Only iid 11 (count 1 ≤ 2) is a candidate.
                    assert!(
                        !options.contains(&10),
                        "the count-3 opponent is not a Part B target"
                    );
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&11)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the count-1 opponent was deleted"
        );
        let s10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("count-3 opponent survives");
        assert_eq!(
            s10.stack().len(),
            4,
            "its digivolution cards were NOT trashed (no Part A on attack)"
        );
    }

    // [All Turns] WouldLeave: an opponent-effect deletion is prevented by trashing 2 same-level (Lv.6)
    // digivolution cards. Revert-proof: without the payable pair the leave would resolve.
    #[test]
    fn would_leave_prevented_by_trashing_two_same_level() {
        let reg = Registry::new(vec![&CARD, &RED6, &BLUE6, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn: p1 deletes p0's GraceNovamon by effect
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -5;
        g.next_iid = 40;
        // GraceNovamon over 2 same-level (Lv.6) under-cards — a payable pair.
        g.players[0]
            .battle
            .push(inst(1, &["T-R6", "T-B6", "EX5-073"], false));
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay to prevent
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
            .expect("GraceNovamon survives");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("EX5-073"),
            "still on the field"
        );
        assert_eq!(
            me.stack().len(),
            1,
            "the 2 same-level digivolution cards were trashed as the cost"
        );
    }

    // Without a same-level pair (one Lv.6 + one Lv.5), the cost is unpayable → the leave resolves.
    #[test]
    fn would_leave_not_prevented_without_same_level_pair() {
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
        let reg = Registry::new(vec![&CARD, &RED6, &BLUE5, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -5;
        g.next_iid = 40;
        // GraceNovamon over one Lv.6 + one Lv.5 → NO same-level pair.
        g.players[0]
            .battle
            .push(inst(1, &["T-R6", "T-B5", "EX5-073"], false));
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "no payable pair → GraceNovamon left"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &RED6,
            &BLUE6,
            &DELETER,
            &FILL,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-R6", "T-B6", "EX5-073"], false));
        g.players[0].battle.push(inst(2, &["BT10-084"], false)); // bare Tactimon
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ GraceNovamon left"
        );
    }
}
