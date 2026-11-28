//! BT16-069 Gesomon (X Antibody)（ゲソモンX抗体） — Digimon / Purple,Blue / Lv.4 / DP 6000 / play 5 / digivolve
//!   Purple,Blue 3 from Lv.3 / Champion / Virus / [Mollusk]·[X Antibody].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Gesomon]: Cost 0
//!   [On Play] [When Digivolving] If [Gesomon] or [X Antibody] is in this Digimon's digivolution cards,
//!     trash any 3 cards under 1 of your opponent's Digimon or Tamers. Then, 1 of your opponent's
//!     Digimon or Tamers without cards under it can't suspend until the end of their turn.
//! [Inherited] [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! [Security] (none)
//! Q&A: Q4708 — the "then" part (1 opp D/T without cards under it can't suspend) processes EVEN IF the
//!   "if [Gesomon]/[X Antibody]" condition isn't met. Q4709 — "with cards under it" = a state where a
//!   card has one or more cards (such as digivolution cards) stacked under it (≥1 under-card).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_069::CANT_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt16_069::TARGET_PICK;

/// The opponent's battle-area Digimon AND Tamers (the BT15-026 idiom — Tamers have no `Filter`).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let mut targets: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
    let opp = 1 - ctx.controller;
    for iid in ctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
    {
        // A Tamer treated as a Digimon belongs to both sets, but is one target.
        if !targets.contains(&iid) {
            targets.push(iid);
        }
    }
    targets
}

/// The number of cards under `iid`'s top — Q4709's "cards under it" (face-up, face-down, and a
/// Tamer's stored pile; link cards sit beside, not under).
fn under_count(ctx: &Ctx, iid: Iid) -> usize {
    ctx.game
        .instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

/// "[Gesomon] or [X Antibody] in this Digimon's digivolution cards" — name "ゲソモン" OR a card NAMED
/// [X Antibody] (BT9-109) on any UNDER-card (strictly below the top). "[X Antibody]" is a §2-3-1-2
/// exact NAME reference: Q1827/Q1834 answer this exact idiom with "having a card with [X Antibody] in
/// its traits doesn't count", so an X-Antibody-TRAIT material does NOT satisfy it.
/// BOTH brackets are bare, so BOTH are §2-3-1-2 exact names — Q1827 answers this
/// idiom as "a card whose name IS EITHER [Gesomon] OR [X Antibody]", one ruling covering the
/// pair. A buried "Gesomon (X Antibody)" satisfies neither.
fn gesomon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt16_069::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt16_069::NAME_EXACT_2)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // Ordinary host selection does not require trashable cards.
    if gesomon_or_xab_in_digivolution(ctx, me) {
        let hosts = opponent_digimon_or_tamers(ctx);
        if let Some(target) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &TARGET_PICK)?
            .first()
            .cloned()
        {
            // "trash any 3 cards under it" — the engine builds the pick over the whole pile
            // (a Tamer's stored cards included); §1-3-2 do-what-you-can when fewer than 3.
            ops.push(Op::TrashChosenDigivolution {
                iid: target,
                count: Declared::Fixed(3),
                digiburst: false,
                selected: None,
            });
        }
    }
    if ops.is_empty() {
        return restrict_after_trash(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        restrict_after_trash(ctx)
    }))
}

fn restrict_after_trash(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // STEP 2 (Q4708 — always, even if STEP 1's `if` failed): 1 opp D/T WITHOUT under-cards can't
    // suspend until the end of their turn.
    let without_under: Vec<Iid> = opponent_digimon_or_tamers(ctx)
        .into_iter()
        .filter(|iid| under_count(ctx, iid.clone()) == 0)
        .collect();
    if let Some(victim) = ctx
        .pick_from_iids_prompt(without_under, 1, 1, &CANT_SUSPEND_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Restrict {
            iid: victim,
            restriction: Restriction::Suspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT16-069",
    name: "ゲソモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Gesomon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ゲソモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターンに1回]≪1ドロー≫し、自分の手札を1枚破棄する。",
                "【攻擊時】［每回合1次］《1抽》，並廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] If [Gesomon] or [X Antibody] is in this Digimon's digivolution cards, trash any 3 cards under 1 of your opponent's Digimon or Tamers. Then, 1 of your opponent's Digimon or Tamers without cards under it can't suspend until the end of their turn.",
                "【登場時】【進化時】このデジモンの進化元に「ゲソモン」/「X抗体」があるなら、相手のデジモン/テイマー1体の下から選んで3枚破棄する。その後、相手のターン終了まで、下にカードが無い相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】若此數碼寶貝的進化元中有「墨魚獸」/「X抗體」，選擇並廢除3張對方1隻數碼寶貝/馴獸師下面的卡片。之後，在對方回合結束前，對方1隻下面沒有卡片的數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】若此数码宝贝的进化源中存在“墨鱼兽”/“X抗体”，则选择并丢弃对方1只数码宝贝/驯兽师下方的3张卡牌。此后，直到对方的回合结束为止，对方1只下方没有卡牌的数码宝贝/驯兽师无法转换为休息状态。",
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
        // inherited [When Attacking][OPT] ＜Draw 1＞ + trash 1 hand card.
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The [X-Antibody] TRAIT under a name matching NEITHER bracket — what the trait reading would
    // wrongly accept (Q1827/Q1834).
    static XTRAIT3: CardDef = CardDef {
        number: "T-XT3",
        name: "Xabmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait — the real match.
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with NO under-cards (a lone Lv.3) — the STEP 2 "can't suspend" target.
    static OPP_LONE: CardDef = CardDef {
        number: "T-OL",
        name: "OppLone",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn ordinary_trash_offers_bare_digimon_and_tamers() {
        static TAMER: CardDef = CardDef {
            number: "T-TAMER",
            card_type: CardType::Tamer,
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![
            &CARD,
            &SRC3,
            &XAB_OPTION,
            &OPP_BASE,
            &OPP_TOP,
            &OPP_LONE,
            &TAMER,
        ]);
        for player in [0, 1] {
            for bare in ["T-OL", "T-TAMER"] {
                for evolved in [false, true] {
                    let opponent = 1 - player;
                    let mut game = Game::new();
                    game.turn = player;
                    game.phase = Phase::Main;
                    game.turn_count = 5;
                    game.memory = if player == 0 { 5 } else { -5 };
                    game.next_iid = 50;
                    game.players[player]
                        .battle
                        .push(inst(1, &["T-XAB", "T-S3"]));
                    game.players[player].hand = vec!["BT16-069".into()];
                    game.players[player].deck = vec!["T-S3".into(); 3];
                    game.players[opponent].battle.push(inst(10, &[bare]));
                    if evolved {
                        game.players[opponent]
                            .battle
                            .push(inst(11, &["T-OB", "T-OB", "T-OB", "T-OT"]));
                    }
                    let mut engine = Engine::new(game, &registry);
                    let mut step = engine.act(Action::Digivolve {
                        player,
                        hand_idx: 0,
                        target: 1,
                    });
                    for _ in 0..8 {
                        assert_eq!(step, StepResult::AwaitDecision);
                        let decision = engine.decision().expect("trash host");
                        if decision.prompt.label.as_ref() == Some(TARGET_PICK.text()) {
                            break;
                        }
                        let DecisionKind::ChoosePendingEffect { options } =
                            decision.kind.selection_kind()
                        else {
                            panic!("trash host must precede the independent lock: {decision:?}");
                        };
                        step = engine.answer_choice(Answer::Number(options.len() as i32));
                    }
                    let decision = engine.decision().expect("trash host");
                    assert_eq!(decision.prompt.label.as_ref(), Some(TARGET_PICK.text()));
                    assert_eq!(decision.chooser, player);
                    assert!(
                        matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::ChooseDigimon { options, min: 1, max: 1, .. }
                                if options.contains(&10) && options.len() == if evolved { 2 } else { 1 }
                        ),
                        "a bare {bare} remains an ordinary host target: {decision:?}"
                    );
                    let continuation = engine.snapshot();
                    let roundtrip = serde_json::from_slice(
                        &serde_json::to_vec(&continuation).expect("serialize pause"),
                    )
                    .expect("deserialize pause");
                    for mut engine in [
                        engine,
                        Engine::restore(continuation.clone(), &registry),
                        Engine::restore(roundtrip, &registry),
                    ] {
                        assert_eq!(
                            engine.answer_choice(Answer::Iids(vec![10])),
                            StepResult::AwaitDecision
                        );
                        let decision = engine.decision().expect("independent lock");
                        assert_eq!(
                            decision.prompt.label.as_ref(),
                            Some(CANT_SUSPEND_PICK.text())
                        );
                        assert_eq!(
                            engine.answer_choice(Answer::Iids(vec![10])),
                            StepResult::Idle
                        );
                        let state = engine.committed();
                        assert!(state.players[opponent].trash.is_empty());
                        if evolved {
                            assert_eq!(state.players[opponent].battle[1].stack().len(), 4);
                        }
                        assert!(
                            crate::collect_modifiers(state, &registry, 10)
                                .contains(&Modifier::Restrict(Restriction::Suspend))
                        );
                        assert_eq!(state.memory, if player == 0 { 2 } else { -2 });
                    }
                }
            }
        }
    }

    #[test]
    fn digivolution_replacement_follows_the_hosts_current_card_type() {
        static TAMER: CardDef = CardDef {
            number: "T-TAMER",
            card_type: CardType::Tamer,
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![
            &CARD,
            &SRC3,
            &XAB_OPTION,
            &OPP_BASE,
            &TAMER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        for player in [0, 1] {
            for stored in [false, true] {
                for converted in [false, true] {
                    let opponent = 1 - player;
                    let mut game = Game::new();
                    game.turn = player;
                    game.phase = Phase::Main;
                    game.turn_count = 5;
                    game.memory = if player == 0 { 5 } else { -5 };
                    game.next_iid = 50;
                    game.players[player]
                        .battle
                        .push(inst(1, &["T-XAB", "T-S3"]));
                    game.players[player].hand = vec!["BT16-069".into()];
                    game.players[player].deck = vec!["T-S3".into(); 3];
                    let mut host = inst(
                        10,
                        if stored {
                            &["T-OB", "T-TAMER"]
                        } else {
                            &["T-TAMER"]
                        },
                    );
                    if converted {
                        host.buffs_mut().push(Buff::rule(
                            BuffKind::TreatTamerAsDigimon { dp: 3000 },
                            crate::DurationData::ThisTurn,
                        ));
                    }
                    game.players[opponent].battle =
                        vec![host, inst(20, &["T-OB", "T-OB", "T-OB", "BT10-084"])];
                    let mut engine = Engine::new(game, &registry);
                    assert_eq!(
                        engine.act(Action::Digivolve {
                            player,
                            hand_idx: 0,
                            target: 1
                        }),
                        StepResult::AwaitDecision
                    );
                    let decision = engine.decision().expect("host");
                    assert_eq!(decision.prompt.label.as_ref(), Some(TARGET_PICK.text()));
                    assert!(
                        matches!(decision.kind.selection_kind(),
                        DecisionKind::ChooseDigimon { options, .. }
                            if options.iter().filter(|&&iid| iid == 10).count() == 1),
                        "one physical host must appear once: {decision:?}"
                    );
                    let mut step = engine.answer_choice(Answer::Iids(vec![10]));
                    let mut gates = 0;
                    for _ in 0..12 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let decision = engine.decision().expect("replacement, stored card or lock");
                        let answer = match decision.kind.selection_kind() {
                            DecisionKind::YesNo | DecisionKind::Confirm => {
                                assert!(converted, "stored Tamer cards are not digivolution cards");
                                assert_eq!(decision.chooser, opponent);
                                assert_eq!(decision.prompt.source.as_deref(), Some("BT10-084"));
                                gates += 1;
                                Answer::Bool(true)
                            }
                            DecisionKind::ChooseCards { options, max, .. } => {
                                assert!(stored || converted);
                                assert_eq!(
                                    decision.chooser,
                                    if converted { opponent } else { player }
                                );
                                Answer::Indices((0..usize::from(*max).min(options.len())).collect())
                            }
                            DecisionKind::ChooseDigimon { options, .. } => {
                                assert_eq!(decision.chooser, player);
                                assert_eq!(
                                    decision.prompt.label.as_ref(),
                                    Some(CANT_SUSPEND_PICK.text())
                                );
                                let target = if converted && stored { 20 } else { 10 };
                                assert!(options.contains(&target));
                                if converted && stored {
                                    assert!(!options.contains(&10));
                                }
                                Answer::Iids(vec![target])
                            }
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            _ => panic!("unexpected trash decision: {decision:?}"),
                        };
                        step = engine.answer_choice(answer);
                    }
                    assert_eq!(step, StepResult::Idle);
                    assert_eq!(gates, usize::from(converted));
                    let state = engine.committed();
                    assert_eq!(
                        state.players[opponent].battle[0].stack().len(),
                        if converted && stored { 2 } else { 1 }
                    );
                    assert_eq!(
                        state.players[opponent].battle[1].stack().len(),
                        if converted { 1 } else { 4 }
                    );
                    assert_eq!(
                        state.players[opponent].trash.len(),
                        if converted { 3 } else { usize::from(stored) }
                    );
                    assert!(
                        crate::collect_modifiers(
                            state,
                            &registry,
                            if converted && stored { 20 } else { 10 }
                        )
                        .contains(&Modifier::Restrict(Restriction::Suspend))
                    );
                }
            }
        }
    }

    #[test]
    fn digivolve_has_gesomon_special_line_and_xab_trait() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("ゲソモン") && d.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "[X Antibody] canonical trait is hyphenated"
        );
    }

    // [When Digivolving] with a card NAMED [X Antibody] among the digivolution cards (§2-3-1-2,
    // Q1827): STEP 1 trashes 3 under-cards of a stacked opponent, STEP 2 (Q4708) restricts a lone
    // opponent from suspending.
    #[test]
    fn on_play_trashes_three_under_and_restricts_lone() {
        let reg = Registry::new(vec![
            &CARD,
            &XAB_OPTION,
            &OPP_BASE,
            &OPP_TOP,
            &OPP_LONE,
            &SRC3,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // p0 source stack, bottom→top: the [X Antibody] Option, then a plain Lv.3 — after the
        // digivolve the Option sits among the digivolution cards.
        g.players[0].battle.push(inst(1, &["T-XAB", "T-S3"]));
        g.players[0].hand = vec!["BT16-069".into()];
        g.players[0].deck = vec!["T-S3".into(); 3];
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OB", "T-OB", "T-OT"]));
        g.players[1].battle.push(inst(11, &["T-OL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(&CANT_SUSPEND_PICK) =>
                {
                    assert!(
                        options.contains(&10),
                        "newly bare target is in the fresh pool"
                    );
                    assert_eq!(e.game().players[1].battle[0].stack().len(), 1);
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                // STEP 1 target pick → the stacked opponent (iid 10).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // STEP 1 under-card pick (trash 3).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                // STEP 2 "can't suspend" pick → the lone opponent (iid 11).
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(11);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let stacked = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("stacked opp");
        assert_eq!(
            stacked.stack().len(),
            1,
            "all 3 under-cards trashed (only the top remains)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the lone opponent can't suspend (Q4708 'then' runs)"
        );
    }

    // Q4708: even WITHOUT [Gesomon]/[X Antibody] in the digivolution cards, STEP 2 still runs (the lone
    // opponent can't suspend); STEP 1 is skipped. Driven via a digivolve onto a PLAIN Lv.3 source.
    #[test]
    fn then_runs_even_without_gesomon_or_xab() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP_BASE, &OPP_TOP, &OPP_LONE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S3"])); // PLAIN Lv.3 source (no X-Antibody)
        g.players[0].hand = vec!["BT16-069".into()];
        g.players[0].deck = vec!["T-S3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        g.players[1].battle.push(inst(11, &["T-OL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut under_pick_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::ChooseCards { .. }) {
                under_pick_offered = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !under_pick_offered,
            "STEP 1 skipped (no [Gesomon]/[X Antibody] in digivolution cards)"
        );
        let c = e.committed();
        // The stacked opponent kept its under-card (STEP 1 didn't trash).
        let stacked = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("stacked opp");
        assert_eq!(
            stacked.stack().len(),
            2,
            "STEP 1 didn't run → under-card intact"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "STEP 2 still ran (Q4708)"
        );
    }

    // Q1827/Q1834: a digivolution card carrying only the [X-Antibody] TRAIT does NOT satisfy
    // "[X Antibody] is in this Digimon's digivolution cards" → STEP 1 is skipped (STEP 2 still runs,
    // which is what proves the effect body ran at all).
    #[test]
    fn step1_skipped_for_x_antibody_trait_only_under() {
        let reg = Registry::new(vec![&CARD, &XTRAIT3, &SRC3, &OPP_BASE, &OPP_TOP, &OPP_LONE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-XT3"])); // [X-Antibody] TRAIT, name "Xabmon"
        g.players[0].hand = vec!["BT16-069".into()];
        g.players[0].deck = vec!["T-S3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        g.players[1].battle.push(inst(11, &["T-OL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut under_pick_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::ChooseCards { .. }) {
                under_pick_offered = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !under_pick_offered,
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → STEP 1 skipped"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "STEP 1 didn't run → the opponent's under-card is intact"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "STEP 2 still ran (Q4708) — so the effect body really executed"
        );
    }

    // Own-name half: "[Gesomon]" is printed BARE, so it is a §2-3-1-2 EXACT name too.
    // A buried copy of THIS card is named "Gesomon (X Antibody)" — it CONTAINS [Gesomon] without
    // being named it, and its [X-Antibody] trait is not the name [X Antibody] (Q1827), so it
    // satisfies neither bracket. The legacy `name_contains` read accepted it.
    #[test]
    fn step1_skipped_for_a_buried_lookalike_name() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP_BASE, &OPP_TOP, &OPP_LONE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // A copy of this very card sits UNDER the Lv.3 source.
        g.players[0].battle.push(inst(1, &["BT16-069", "T-S3"]));
        g.players[0].hand = vec!["BT16-069".into()];
        g.players[0].deck = vec!["T-S3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        g.players[1].battle.push(inst(11, &["T-OL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut under_pick_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::ChooseCards { .. }) {
                under_pick_offered = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the run drained");
        assert!(
            !under_pick_offered,
            "a buried \"Gesomon (X Antibody)\" is named neither [Gesomon] nor [X Antibody] → STEP 1 skipped"
        );
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "STEP 2 still ran — so the effect body really executed"
        );
    }

    // box0 [On Play]: playing Gesomon X from hand (no digivolution cards at all → STEP 1 skipped)
    // still runs STEP 2 (Q4708).
    #[test]
    fn on_play_step2_runs_without_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_TOP, &OPP_LONE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-069".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        g.players[1].battle.push(inst(11, &["T-OL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut under_pick_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::ChooseCards { .. }) {
                under_pick_offered = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !under_pick_offered,
            "STEP 1 skipped (no [Gesomon]/[X Antibody] in digivolution cards)"
        );
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "STEP 2 still ran (Q4708)"
        );
    }

    // box2 [Inherited][When Attacking][OPT]: the carrier attacking draws 1 then trashes 1.
    #[test]
    fn inherited_attack_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-069", "T-S3"])); // Gesomon X buried, attacks
        g.players[0].deck = vec!["T-S3".into()];
        g.players[0].hand = vec!["T-S3".into()]; // a hand card to trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].trash.is_empty(),
            "a hand card was trashed by the inherited ＜Draw 1＞ box"
        );
    }
}
