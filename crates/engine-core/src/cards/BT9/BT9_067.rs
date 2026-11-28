//! BT9-067 Raidenmon（ライデンモン） — Black Digimon, Lv.6, DP 12000, play cost 12, Mega, [Machine], Virus.
//! Digivolve: Black Lv.5: Cost 4 / Black Lv.6: Cost 2 (two printed lines).
//! Effect: [On Play][When Digivolving] Place 1 [Raijinmon], 1 [Fujinmon], and 1 [Suijinmon] from your
//!         trash under this Digimon in any order as its bottom digivolution cards. Gain 1 memory for
//!         each card placed.
//!         [When Attacking] If the level 6 cards in this Digimon's digivolution cards have 3 or more
//!         colors among them, this Digimon gets +3000 DP until the end of your opponent's turn. If
//!         they have 4 or more colors, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[1] `[When Attacking]` (top, self-trigger): count the DISTINCT effective-printed colours
//!   among the Lv.6 cards in this Digimon's DIGIVOLUTION CARDS (the under-stack, strictly below the
//!   top — read printed `def.colors` of each Lv.6 under-card, a pure board read). Q1855: 3+ colours
//!   → +3000 DP until the opponent's turn end; 4+ colours → ALSO ＜De-Digivolve 1＞ 1 opponent Digimon
//!   (both apply at 4+).
//!
//! References: Q1854.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_067::DEDIGIVOLVE_PICK;

/// The FIRST trash index of a card whose name IS exactly `name` (alias-aware `name_is`), if any.
fn first_named_trash_index(ctx: &Ctx, player: Pid, name: &crate::NameRef) -> Option<usize> {
    ctx.game
        .trash(player)
        .iter()
        .position(|c| ctx.registry.get(c).is_some_and(|d| name.matches(&d)))
}

fn place_three_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q1854: place 1 of each NAME that is present (any subset). The names are fixed → no player pick;
    // grab the first copy of each. Dedup is automatic (three distinct names → distinct indices).
    let mut indices: Vec<usize> = [
        &crate::card_query::catalog::bt9_067::NAME_EXACT_1,
        &crate::card_query::catalog::bt9_067::NAME_EXACT_2,
        &crate::card_query::catalog::bt9_067::NAME_EXACT_3,
    ]
    .iter()
    .filter_map(|n| first_named_trash_index(ctx, p, n))
    .collect();
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // `PlaceTrashCardsUnder` removes high→low internally, but pass them as found; the op dedups and
    // orders defensively. Gain 1 memory per card PLACED — the number the placement really
    // landed, off its report.
    indices.sort_unstable();
    Ok(Outcome::then_sequence(
        vec![Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Choose,
            player: p,
            host,
            indices,
            below_top: false, // §4-4-2 BOTTOM digivolution cards
        }],
        move |_ctx, applied| {
            let n = applied.count(0) as i32;
            if n == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: n,
            }]))
        },
    ))
}

/// The number of DISTINCT printed colours among the Lv.6 cards in `iid`'s digivolution cards (the
/// under-stack, strictly below the top). A pure board read of printed `def.colors`/`def.level`.
fn distinct_colors_of_lv6_under_cards(ctx: &Ctx, iid: Iid) -> usize {
    let Some(inst) = ctx.game.instance(&iid) else {
        return 0;
    };
    // Digivolution cards = every position BELOW the active top.
    let mut colors: Vec<Color> = Vec::new();
    for (_, d) in inst.under_cards(ctx.registry) {
        if d.printed_level().equal_to(6) {
            for c in d.printed_colors() {
                if !colors.contains(c) {
                    colors.push(*c);
                }
            }
        }
    }
    colors.len()
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if distinct_colors_of_lv6_under_cards(ctx, me.clone()) >= 3 {
        return Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid: me.clone(),
                delta: 3000,
                duration: until_their_turn_end(ctx),
            }],
            move |ctx, _| dedigivolve_if_four_colors(ctx, me),
        ));
    }
    dedigivolve_if_four_colors(ctx, me)
}

fn dedigivolve_if_four_colors(ctx: &Ctx, me: Iid) -> RunResult {
    if distinct_colors_of_lv6_under_cards(ctx, me) >= 4
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-067",
    name: "ライデンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    // Two printed digivolve lines: Black Lv.5 cost 4, Black Lv.6 cost 2.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Place 1 [Raijinmon], 1 [Fujinmon], and 1 [Suijinmon] from your trash under this Digimon in any order as its bottom digivolution cards. Gain 1 memory for each card placed.",
                "【登場時】【進化時】自分のトラッシュから、「ライジンモン」と「フウジンモン」と「スイジンモン」1枚ずつをこのデジモンの進化元の下に好きな順番で置く。置いた1枚ごとにメモリー+1。",
                "【登場時】【進化時】從我方廢卡區中，將「雷神獸」和「風神獸」和「水神獸」各1張依任意順序放置在此數碼寶貝的進化元下面。每放置1張記憶體+1。",
                "【登场时】【进化时】从我方的废弃区中，将1张“雷神兽”和1张“风神兽”和1张“水神兽”自选顺序置于此数码宝贝的进化源最下方。每放置1张内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If the level 6 cards in this Digimon's digivolution cards have 3 or more colors among them, this Digimon gets +3000 DP until the end of your opponent's turn. If they have 4 or more colors, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】このデジモンの進化元にある、Lv.6のカードの色の合計が3色以上なら、次の相手のターン終了まで、このデジモンをDP+3000。4色以上なら、相手のデジモン1体を≪退化1≫。",
                "【攻擊時】此數碼寶貝的進化元中，若Lv.6卡片的顏色合計有3色以上，在下一個對方回合結束前，此數碼寶貝的DP值+3000。若有4色以上，將對方1隻數碼寶貝《退化1》。",
                "【攻击时】若此数码宝贝的进化源中Lv.6卡牌的颜色合计为3种或更多，则直到下个对方的回合结束为止，此数码宝贝的DP+3000。若颜色为4种或更多，将对方的1只数码宝贝《退化1》。",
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
                run: |ctx| place_three_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_three_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 4th distinct-colour Lv.6 under-card (green) so the under-stack reaches 4 colours.
    static G4: CardDef = CardDef {
        number: "T-G4",
        name: "G4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Opponent Digimon for the ＜De-Digivolve 1＞ pick. The stack is `[OPP_TOP(under), OPP_UNDER(top)]`
    // (Vec tail = the active top); §16-12 only peels a Lv.4+ top, so OPP_UNDER (the peeled top) is Lv.4.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The three named Lv.6 jinmon (distinct colours so the under-stack reaches 3/4 colours).
    static RAIJIN: CardDef = CardDef {
        number: "T-RAI",
        name: "ライジンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FUJIN: CardDef = CardDef {
        number: "T-FUJ",
        name: "フウジンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SUIJIN: CardDef = CardDef {
        number: "T-SUI",
        name: "スイジンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 40;
        g
    }

    // [On Play]: places all 3 jinmon from trash under, gains 3 memory. Hard-play pays the 12 play
    // cost, so the NET memory change for p0 = -12 (cost) + 3 (gain) = -9.
    #[test]
    fn on_play_places_all_three_and_gains_three_memory() {
        let reg = Registry::new(vec![&CARD, &RAIJIN, &FUJIN, &SUIJIN, &SRC]);
        let mut g = base();
        g.memory = 10; // cost 12 crosses zero; the OnPlay effect still resolves
        g.players[0].hand = vec!["BT9-067".into()];
        g.players[0].trash = vec!["T-RAI".into(), "T-FUJ".into(), "T-SUI".into()];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // Hard-play Raidenmon — the [On Play] fires on the fresh play.
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand { player: 0, idx: 0 }
            ),
            StepResult::Idle,
            "no decision — the three named cards are placed automatically"
        );
        let c = e.committed();
        // Raidenmon is the only battle instance for p0.
        let host = &c.players[0].battle[0];
        assert_eq!(
            host.stack_top(),
            Some(&"BT9-067".to_string()),
            "Raidenmon is the active top"
        );
        // All 3 jinmon are now under Raidenmon (bottom of the stack), so its stack has 4 cards.
        assert_eq!(
            host.stack().len(),
            4,
            "3 jinmon placed under Raidenmon (top + 3)"
        );
        assert!(c.players[0].trash.is_empty(), "all 3 left the trash");
        // Net memory change = -12 (play cost) + 3 (gain) = -9 (so start − end = 9).
        assert_eq!(
            start - crate::memory_from(c, 0),
            9,
            "12 paid − 3 gained = 9 net memory spent (gained 1 per placed card)"
        );
    }

    // effect[1] [When Digivolving]: digivolving (not a fresh hard-play) fires the same
    // place-three-from-trash body.
    #[test]
    fn when_digivolving_places_all_three_and_gains_three_memory() {
        let reg = Registry::new(vec![&CARD, &RAIJIN, &FUJIN, &SUIJIN, &SRC]);
        let mut g = base();
        g.memory = 4; // enough for the Black Lv.5 cost-4 digivolve line
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-067".into()];
        g.players[0].trash = vec!["T-RAI".into(), "T-FUJ".into(), "T-SUI".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 digivolve draw
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            ),
            StepResult::Idle,
            "no decision — the three named cards are placed automatically"
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_top(),
            Some(&"BT9-067".to_string()),
            "digivolved into Raidenmon"
        );
        assert_eq!(
            host.stack().len(),
            5,
            "SRC + 3 jinmon placed under + Raidenmon top"
        );
        assert!(c.players[0].trash.is_empty(), "all 3 left the trash");
        assert_eq!(
            start - crate::memory_from(c, 0),
            1,
            "4 paid − 3 gained = 1 net memory spent"
        );
    }

    // [On Play] with only 1 jinmon present (Q1854): place that 1, gain 1 memory.
    #[test]
    fn on_play_partial_subset_q1854() {
        let reg = Registry::new(vec![&CARD, &FUJIN, &SRC]);
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["BT9-067".into()];
        g.players[0].trash = vec!["T-FUJ".into()];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "the 1 present jinmon was placed"
        );
        // Net = -12 (cost) + 1 (gain for the single placed card) = -11.
        assert_eq!(
            start - crate::memory_from(c, 0),
            11,
            "12 paid − 1 gained = 11 (gained 1 memory for the 1 placed card, Q1854)"
        );
    }

    // [When Attacking]: 3 distinct colours among the Lv.6 under-cards → +3000 DP, no de-digivolve.
    #[test]
    fn attacking_three_colors_plus_3000_only() {
        let reg = Registry::new(vec![&CARD, &RAIJIN, &FUJIN, &SUIJIN]);
        let mut g = base();
        g.turn_count = 3;
        // Raidenmon (top) with 3 distinct-colour Lv.6 under-cards (black/red/blue).
        g.players[0]
            .battle
            .push(inst(1, &["T-RAI", "T-FUJ", "T-SUI", "BT9-067"]));
        let dp = crate::effective_dp(&g, &reg, 1);
        assert_eq!(dp, 12000, "base DP before attacking");
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // No de-digivolve at exactly 3 colours → no pick from the [When Attacking] box (the security
        // check may still pause; resolve with empty picks).
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            r = e.answer_choice(Answer::Iids(vec![]));
            guard += 1;
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            15000,
            "+3000 DP from 3 distinct Lv.6 colours"
        );
    }

    // [When Attacking] at 4 distinct Lv.6 colours: +3000 DP AND a ＜De-Digivolve 1＞ pick is offered
    // (Q1855 — both apply). Here we drive the attack and answer the de-digivolve pick.
    #[test]
    fn attacking_four_colors_plus_3000_and_dedigivolve() {
        let reg = Registry::new(vec![
            &CARD, &RAIJIN, &FUJIN, &SUIJIN, &G4, &OPP_TOP, &OPP_UNDER,
        ]);
        let mut g = base();
        g.turn_count = 3;
        // Raidenmon with 4 distinct-colour Lv.6 under-cards (black/red/blue/green).
        g.players[0]
            .battle
            .push(inst(1, &["T-RAI", "T-FUJ", "T-SUI", "T-G4", "BT9-067"]));
        g.players[1].battle.push(inst(10, &["T-OTOP", "T-OUND"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Resolve picks: the de-digivolve target is the opponent Digimon (iid 10); a security check
        // may also pause (answer empty / target as needed).
        let mut guard = 0;
        let mut dedigivolved = false;
        while r == StepResult::AwaitDecision && guard < 12 {
            assert_eq!(
                crate::effective_dp(e.game(), &reg, 1),
                15000,
                "DP grant before De-Digivolve choice"
            );
            // Offer iid 10 for the de-digivolve pick; empty otherwise.
            r = e.answer_choice(Answer::Iids(vec![10]));
            dedigivolved = true;
            guard += 1;
        }
        let _ = dedigivolved;
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            15000,
            "+3000 DP at 4 colours"
        );
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "opponent ＜De-Digivolve 1＞'d at 4 colours (Q1855)"
        );
    }

    // "Gain 1 memory for each card placed" — the number the placement reported, not the number
    // of names found in the trash.
    #[test]
    fn the_memory_follows_the_cards_that_really_landed() {
        let reg = Registry::new(vec![&CARD, &RAIJIN, &FUJIN, &SUIJIN, &SRC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT9-067"]));
        g.players[0].trash = vec!["T-RAI".into(), "T-FUJ".into(), "T-SUI".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT9-067".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            place_three_from_trash(&ctx).expect("no pause")
        else {
            panic!("expected the two-step place-then-gain shape");
        };
        assert!(
            matches!(ops.as_slice(), [crate::OpData::PlaceTrashCardsUnder { indices, .. }] if indices.len() == 3)
        );
        let outcome = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                CountSubject::Cards,
                2,
                false,
            )]),
        )
        .expect("no pause");
        assert!(
            matches!(
                outcome,
                crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(), [crate::OpData::GainMemory { player: 0, delta: 2 }])
            ),
            "two of three placed ⇒ +2 memory, got {outcome:?}"
        );
    }
}
