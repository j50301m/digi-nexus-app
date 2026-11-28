//! BT24-078 Creepymon (X Antibody)（デーモンX抗体） — Digimon / Purple / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Demon Lord]/[X-Antibody]/[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 5.
//! [Special Digivolution Condition]
//!   [Digivolve] [Creepymon]: Cost 2
//! [Effect]
//!   {Trash} [Your Turn] When one of your [Creepymon] attacks, if your opponent has 10 or more cards
//!     in their trash, by digivolving it into this card without paying the cost, trash your
//!     opponent's top security card.
//!   [When Digivolving] Delete all of your opponent's lowest level Digimon. Then, you may play up to
//!     4 play cost's total worth of [Evil] or [Fallen Angel] trait cards from your trash without
//!     paying the cost. For every 10 cards in your opponent's trash, add 4 to this effect's play
//!     cost maximum.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5655 — a {Trash} effect triggers/activates ONLY while its card is in the trash. Q5657 —
//!   the digivolution bonus draw happens when the card is stacked (a {Trash}-effect digivolution is
//!   still a digivolution; the remaining ops process after). Q5658 — the "by digivolving …" cost is
//!   met even with an empty deck (no bonus draw). Q5775 — the {Trash} effect can be activated only if
//!   this card is ALREADY in the trash when the [Creepymon] attack is declared. Q6028 — the [When
//!   Digivolving] effect fully resolves even if this card leaves the battle area mid-effect (its ops
//!   are all emitted by the pure run).

use crate::card_query::catalog::bt24_078 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_078::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt24_078::PLAY_TRASH;

/// effect[0] `{Trash}[Your Turn]`: your [Creepymon] attacks + opp trash ≥10 → digivolve it into THIS
/// trash copy free, then trash the opponent's top security.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    let me = ctx.controller;
    crate::find_instance(ctx.game, &attacker).is_some_and(|(p, _)| p == me)
        && ctx.matches_name(&attacker, &query::NAME_EXACT_CREEPYMON)
}

static TRASH_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.trash_len(1 - ctx.controller) >= 10,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::Digivolve {
            host: CostPlacementHost::Field {
                candidates: |ctx| match ctx.event.clone() {
                    Event::Attacking { iid, .. } => vec![iid],
                    _ => vec![],
                },
                prompt: &DIGIVOLVE_GATE,
                auto_single: true,
            },
            card: CostEvolutionCard::ThisTrash,
            payment: &Payment::WithoutPaying,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

/// effect[1] `[When Digivolving]`: delete ALL opponent lowest-level Digimon (step 1); then play up
/// to a sum-capped worth of [Evil]/[Fallen Angel] trash cards free (the continuation).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "Delete all of your opponent's lowest level Digimon" — mass, no pick.
    let with_levels: Vec<(Iid, CardNumber<u8>)> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .map(|iid| {
            (
                iid.clone(),
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level()),
            )
        })
        .collect();
    let min = CardNumber::lowest(with_levels.iter().map(|(_, l)| *l));
    if !min.exists() {
        // Nothing to delete — the play step is the whole effect.
        return play_capped_from_trash(ctx);
    };
    let deletes = Simultaneous::Delete {
        targets: with_levels
            .into_iter()
            .filter(|(_, l)| *l == min)
            .map(|(iid, _)| iid)
            .collect(),
    }
    .into_ops();
    Ok(Outcome::then_sequence(deletes, |ctx, _applied| {
        play_capped_from_trash(ctx)
    }))
}

/// "Then, you may play up to 4 play cost's total worth of [Evil] or [Fallen Angel] trait cards
/// from your trash without paying the cost. For every 10 cards in your opponent's trash, add 4 to
/// this effect's play cost maximum." — the opponent's trash is counted on the board as it stands
/// when this step resolves (§15-8-3-7), so the cards the deletions just sent there count and a
/// blocked deletion adds nothing.
fn play_capped_from_trash(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    let opp_trash = ctx.game.trash_len(opp);
    let cap = 4 + 4 * (opp_trash / 10) as i32;
    // M14 zone-card sum-capped pick with the [Evil]-OR-[Fallen Angel] OR-trait pool.
    let mut idxs = ctx.for_play(
        me,
        CardZone::Trash,
        ctx.pick_cards_sum_capped_play_cost_prompt(
            me,
            CardZone::Trash,
            CardFilter::any().any_traits(
                const {
                    &[
                        &crate::card_query::catalog::bt24_078::TRAIT_EXACT_1,
                        &crate::card_query::catalog::bt24_078::TRAIT_EXACT_2,
                    ]
                },
            ),
            cap,
            &PLAY_TRASH,
        ),
    )?;
    // Play each free; DESCENDING zone index so earlier removals don't shift the remaining ones.
    idxs.sort_unstable_by(|a, b| b.cmp(a));
    let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: idxs
            .into_iter()
            .map(|index| PlaySource::Zone {
                player: me,
                zone: Zone::Trash,
                index,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT24-078",
    name: "デーモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special] [Creepymon]: Cost 2 — a bare-name digivolution line (any colour/level source
        // named [Creepymon], alias-aware).
        DigivolveReq {
            cost: 2,
            name_exact: Some("デーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete all of your opponent's lowest level Digimon. Then, you may play up to 4 play cost's total worth of [Evil] or [Fallen Angel] trait cards from your trash without paying the cost. For every 10 cards in your opponent's trash, add 4 to this effect's play cost maximum.",
                "【進化時】最もLv.の低い相手のデジモン全てを消滅させる。その後、自分のトラッシュから、特徴に「小悪魔型」/「堕天使型」を持つカードを登場コスト合計4まで、コストを支払わずに登場できる。相手のトラッシュ10枚ごとに、この効果の登場コスト上限+4。",
                "【進化時】消滅對方全數Lv.最低的數碼寶貝。之後，從我方廢卡區中，擁有「小惡魔型」/「墮天使型」特徵合計在登場消耗值4以內的卡片不需耗費消耗值即可登場。對方的廢卡區每有10張卡片，此效果的登場消耗值上限+4。",
                "【进化时】消灭对方所有Lv.数值最低的数码宝贝。此后，可以从我方的废弃区中，不支付费用登场拥有“小恶魔型”/“堕天使型”特征且登场费用合计最多为4的卡牌。对方的废弃区中每有10张卡牌，此效果的登场费用上限+4。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [Your Turn]",
                "{トラッシュ}【自分のターン】",
                "｛廢卡區｝【我方回合】",
                "{废弃区}【我方的回合】",
            )),
            text: PromptText::new(
                "{Trash} [Your Turn] When one of your [Creepymon] attacks, if your opponent has 10 or more cards in their trash, by digivolving it into this card without paying the cost, trash your opponent's top security card.",
                "{トラッシュ}【自分のターン】自分の「デーモン」がアタックしたとき、相手のトラッシュが10枚以上なら、そのデジモンをこのカードにコストを支払わずに進化させることで、相手のセキュリティを上から1枚破棄する。",
                "｛廢卡區｝【我方回合】我方的「究極魔獸」攻擊時，若對方廢卡區的卡片10張以上，該數碼寶貝不需耗費消耗值進化成這張卡片，並從對方安全區最上面廢除1張卡片。",
                "{废弃区}【我方的回合】当我方的“究极魔兽”进行攻击时，若对方的废弃区中有10张或更多卡牌，则可不支付费用将该数码宝贝进化成此卡牌，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &TRASH_ATTACK_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The named digivolve source [Creepymon].
    static CREEPY: CardDef = CardDef {
        number: "T-CRE",
        name: "デーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    // [Fallen Angel] playable trash candidates (play costs 2 and 3).
    static FA2: CardDef = CardDef {
        number: "T-FA2",
        name: "FallenAngel2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static FA3: CardDef = CardDef {
        number: "T-FA3",
        name: "FallenAngel3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &CREEPY, &OPP3, &OPP5, &FA2, &FA3, &PURPLE, &FILL,
        ])
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("デーモン") && r.cost == 2)
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "X抗体"),
            "X-Antibody hyphenated"
        );
    }

    // effect[1] [When Digivolving]: delete ALL opponent lowest-level Digimon, then play a
    // [Fallen Angel] trash card whose play cost is within the cap.
    #[test]
    fn when_digivolving_mass_delete_then_plays_capped_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CRE"])); // Lv.5 to digivolve into Creepymon (X)
        g.players[0].hand = vec!["BT24-078".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // Trash: FA2 (cost 2), FA3 (cost 3), PURPLE (no trait). Cap: opp trash small → 4.
        g.players[0].trash = vec!["T-FA2".into(), "T-FA3".into(), "T-PUR".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // Lv.3
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5
        let mut e = Engine::new(g, &reg);
        // Digivolve BT24-078 onto the Lv.5 Creepymon source.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_pick = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCardsSumCapped {
                    options,
                    values,
                    cap,
                    ..
                } => {
                    saw_pick = true;
                    // Only [Fallen Angel] cards are offered (T-PUR excluded); cap 4.
                    assert!(
                        options.iter().all(|c| c == "T-FA2" || c == "T-FA3"),
                        "only [Fallen Angel]"
                    );
                    assert_eq!(cap, 4);
                    // Pick FA2 (cost 2 ≤ 4) — index 0 in the matching list.
                    let pick_idx = options.iter().position(|c| c == "T-FA2").unwrap_or(0);
                    assert_eq!(values.get(pick_idx).copied(), Some(2));
                    e.answer_choice(Answer::Indices(vec![pick_idx]))
                }
                // The digivolve onto T-CRE matches two lines → a line-cost pick (["2","5"]); take
                // the first so the digivolve completes and [When Digivolving] raises the M14 pick.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(saw_pick, "the M14 sum-capped pick was raised");
        // The lowest-level (Lv.3) opponent Digimon was deleted; the Lv.5 survived.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 survives"
        );
        // FA2 was played from the trash to the battle area.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FA2")),
            "the [Fallen Angel] card was played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-FA2"),
            "FA2 left the trash"
        );
    }

    // The step-1 deletion is BLOCKED (the lowest-level opponent Digimon can't be
    // deleted by effects), so nothing reaches the opponent's trash. The continuation reads the
    // real count — 9, not the 10 a "current + deleted" arithmetic would have assumed — so the
    // cap stays 4 (not 8), and the shielded Lv.3 is still on the board.
    #[test]
    fn blocked_deletion_leaves_the_cap_at_the_real_trash_count() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CRE"]));
        g.players[0].hand = vec!["BT24-078".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-FA2".into()];
        let mut shielded = inst(10, &["T-OPP3"]); // the sole lowest-level Digimon
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        g.players[1].trash = vec!["T-FILL".into(); 9]; // one short of the next +4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut seen_cap = None;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCardsSumCapped { cap, .. } => {
                    seen_cap = Some(cap);
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the deletion was blocked — the Lv.3 is still there"
        );
        assert_eq!(
            c.players[1].trash.len(),
            9,
            "nothing reached the opponent's trash"
        );
        assert_eq!(
            seen_cap,
            Some(4),
            "the cap read the real 9-card trash (4), not a predicted 10 (8)"
        );
    }

    // Revert-proof for the M14 sum-cap: an over-cap subset (FA3+FA3 = 6 > cap 4) is rejected.
    #[test]
    fn over_cap_subset_is_rejected() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CRE"]));
        g.players[0].hand = vec!["BT24-078".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-FA3".into(), "T-FA3".into()]; // 3 + 3 = 6 > cap 4
        // no opponent Digimon → the mass-delete is a no-op; the pick still runs. The recorded answer
        // is the ILLEGAL over-cap subset — the M14 helper must reject it and re-raise the decision.
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT24-078".into()),
            0,
            crate::LiveEvent::Digivolved {
                by_effect: false,
                iid: 1,
                dna: false,
                from_trash: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let res = when_digivolving(&ctx);
        assert!(
            res.is_err(),
            "the over-cap subset is rejected → the decision is re-raised"
        );
    }

    // effect[0] {Trash}[Your Turn]: a [Creepymon] attack with opp trash ≥10 digivolves it into this
    // trash copy free and trashes the opponent's top security.
    #[test]
    fn trash_reactor_digivolves_creepymon_and_trashes_security() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CRE"])); // the attacking [Creepymon]
        g.players[0].trash = vec!["BT24-078".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // Q5657 bonus draw source
        g.players[1].trash = vec!["T-FILL".into(); 10]; // opp trash ≥ 10
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        // The §15-7-4 activation gate is the run's first question.
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Iids(vec![1]))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT24-078".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        )
        .test_from_trash(0))
        .test_activation();
        let out = CARD.effects[0].test_run(&ctx).expect("runs");
        let ops = common::flatten_paid(&ctx, out);
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::EffectDigivolveFromTrash {
                    target: 1,
                    payment: Payment::WithoutPaying,
                    // Q1740: the face waives the price, not the requirements. This card's own
                    // restriction ("one of your [Creepymon]") is the same fact its
                    // [Special Digivolution Condition] line asks for, so no board can satisfy the
                    // one and fail the other — the axis is asserted on the op itself.
                    requirements,
                    ..
                } if *requirements == RequirementMode::test_respect()
            )),
            "digivolves the attacker into this trash copy for free, requirements respected"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashSecurityTop { player: 1, n: 1 })),
            "trashes the opponent's top security card"
        );
    }

    // Revert-proof for the opp-trash ≥10 gate: with < 10 opponent trash the reactor is silent.
    #[test]
    fn trash_reactor_silent_below_ten_opp_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CRE"]));
        g.players[0].trash = vec!["BT24-078".into()];
        g.players[1].trash = vec!["T-FILL".into(); 9]; // < 10
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT24-078".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("runs"),
                crate::OutcomeData::Nothing
            ),
            "silent below 10 opp trash"
        );
    }

    // Box coverage: effect[0] `{Trash}[Your Turn]`, driven end-to-end through the engine
    // — a [Creepymon] attack with opp trash ≥10 digivolves it into the trash copy and trashes the
    // opponent's top security (the existing pure-`Ctx::new` test above leaves no trace evidence).
    #[test]
    fn trash_reactor_engine_driven_digivolves_and_trashes_security() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CRE"])); // the attacking [Creepymon]
        g.players[0].trash = vec!["BT24-078".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // Q5657 bonus draw source
        g.players[1].trash = vec!["T-FILL".into(); 10]; // opp trash ≥ 10
        // 3 security: 1 trashed by our own effect, 1 consumed by the attack's own security check.
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCardsSumCapped { .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-078")),
            "the [Creepymon] digivolved into the trash copy for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT24-078"),
            "left the trash"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed by our effect (the attack's own \
             security check consumed a second)"
        );
    }

    // §15-7-4: "by digivolving it …" is an optional processing condition — the gate is offered and
    // declining it pays nothing (the [Creepymon] stays a [Creepymon], this copy stays in the trash).
    #[test]
    fn declining_the_digivolve_gate_pays_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CRE"]));
        g.players[0].trash = vec!["BT24-078".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].trash = vec!["T-FILL".into(); 10];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE))
            {
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                saw_gate = true;
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE) =>
                {
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the §15-7-4 gate was offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT24-078"),
            "declined → this copy stayed in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-CRE"),
            "the [Creepymon] never digivolved"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "only the attack's own security check consumed a card"
        );
    }
}
