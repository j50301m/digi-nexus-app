//! EX12-047 Amaterasumon（アマテラスモン） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Shaman]/[Sanmyojin]/[Tentei Hachibushu]/[Shambala]/[TB].
//! Digivolve (standard): Yellow·Red Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Shambala] trait: Cost 3
//! [Effect]
//!   ＜Piercing＞ ＜Security A. +1＞ ＜Ascension＞ (When this Digimon is deleted, you may place
//!     this card as the top security card.)
//!   [On Play] [When Digivolving] Delete 1 of your opponent's lowest DP Digimon. Then, by
//!     returning 2 cards from their trash to the bottom of the deck, for the turn, this Digimon
//!     gets +6000 DP and, to 1 of their Digimon, give -5000 DP for each of those returned cards'
//!     colors.
//!   [On Deletion] You may return 1 [TB] trait card from your trash to the hand. Then, you may
//!     play 1 level 5 or lower [TB] trait Digimon card from your hand without paying the cost.
//! [Inherited] (none) / [Security] (none)
//!
//! References: Q6815, Q6816, Q6817, Q6818, Q6819, Q6820, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_047::FREE_PLAY_PICK;

use crate::decision::prompt::catalog::ex12_047::TRASH_RETURN_PICK;

use crate::decision::prompt::catalog::ex12_047::DEBUFF_PICK;

use crate::decision::prompt::catalog::ex12_047::RETURN_PICK;

use crate::decision::prompt::catalog::ex12_047::DELETE_PICK;
/// The delete metric: live DP, existence preserved. Ruling 57 invariant A (§2-5-3 / Q6480 /
/// Q6267): a DP-LESS Digimon has no DP at all, so it neither sets nor ties the DP extreme —
/// `NoDP` is not `DP(0)`.
fn dp_metric(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.dp(&iid)
}

/// A card with the [TB] trait (any card type — "1 [TB] trait card").
fn tb_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_047::TRAIT_EXACT_1.matches(&d)
}

/// The free-play candidate: a Lv.≤5 [TB]-trait Digimon card.
fn tb_digimon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::ex12_047::TRAIT_EXACT_1.matches(&d)
}

/// box1 `[On Play]`/`[When Digivolving]`: delete 1 lowest-DP opponent Digimon; then the optional
/// exactly-2 trash return "by" with the +6000 / −5000-per-distinct-colour payoff.
static DELETE_LOWEST_THEN_RETURN_TWO_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return Ok(vec![]);
        }
        // Step 1: the mandatory lowest-DP delete (no-op with an empty opposing board).
        let ops = match delete_one_lowest_opponent(ctx, dp_metric, &DELETE_PICK)? {
            Outcome::Sequence(v) => v,
            _ => Vec::new(),
        };

        Ok(ops)
    },
    next: &THEN_RETURN_TWO_FROM_OPP_TRASH_STAGES,
};

/// "Then, by returning 2 cards in your opponent's trash to the bottom of the deck, this Digimon gets
/// +6000 DP and 1 of their Digimon gets −5000 DP per distinct colour among the returned cards, for
/// the turn." — the pool is the opponent's trash AS IT THEN STANDS (§15-8-3-7): the stack the delete
/// really sent there is in it at real indices (Q6819), a deletion that was prevented adds nothing,
/// and the deleted Digimon is simply no longer a debuff target.
static THEN_RETURN_TWO_FROM_OPP_TRASH_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: true,
        accept: |_| true,
        count: CostCardCount::OptionalExact(2),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let mut colours = Vec::new();
        for id in paid.applied().returned_cards(0) {
            if let Some(d) = ctx.registry.get(id) {
                for &color in d.printed_colors() {
                    if !colours.contains(&color) {
                        colours.push(color);
                    }
                }
            }
        }
        {
            let mut ops = vec![Op::ModifyDp {
                iid: me,
                delta: 6000,
                duration: Duration::ThisTurn,
            }];
            let targets: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
            if !targets.is_empty()
                && let Some(t) = ctx
                    .pick_from_iids_prompt(targets, 1, 1, &DEBUFF_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::ModifyDp {
                    iid: t,
                    delta: -5000 * colours.len() as i32,
                    duration: Duration::ThisTurn,
                });
            }
            Ok(Outcome::Sequence(ops))
        }
    }),
});

/// `[On Deletion]`: may return 1 [TB] card from the trash to hand; then may play 1 Lv.≤5
/// [TB]-trait Digimon from hand free (the just-returned card is an ordinary hand candidate).
fn on_deletion_return_then_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Step 1: the optional trash return (047's own card sits in the trash here and qualifies).
    let trash_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(tb_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if trash_cands.is_empty() {
        return then_free_play_from_hand(ctx);
    }
    let opts: Vec<CardId> = trash_cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(idx, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &TRASH_RETURN_PICK)?
        .first()
        .and_then(|&j| trash_cands.get(j))
    else {
        return then_free_play_from_hand(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![idx],
        }],
        |ctx, _applied| then_free_play_from_hand(ctx),
    ))
}

/// "Then, you may play 1 level 5 or lower [TB] trait Digimon card from your hand without paying the
/// cost." — the candidates are the hand AS IT THEN STANDS (§15-8-3-7), so the card step 1 returned
/// is an ordinary candidate at its real index.
fn then_free_play_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(tb_digimon_le5))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(index, _)) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &FREE_PLAY_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Hand,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-047",
    name: "アマテラスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::SANMYOJIN,
        crate::TypeTrait::TENTEI_HACHIBUSHU,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::Ascension,
    ],
    effect_texts: &[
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's lowest DP Digimon. Then, by returning 2 cards from their trash to the bottom of the deck, for the turn, this Digimon gets +6000 DP and, to 1 of their Digimon, give -5000 DP for each of those returned cards' colors.",
                "【登場時】【進化時】最もDPの低い相手のデジモン1体を消滅させる。その後、相手のトラッシュ2枚をデッキの下に戻すことで、ターン終了まで、このデジモンをDP+6000し、相手のデジモン1体を戻したカードの色1色ごとに、DP-5000。",
                "【登場時】【進化時】消滅對方1隻DP值最低的數碼寶貝。之後，將2張對方廢卡區中的卡片放回卡組下面，在回合結束前，此數碼寶貝的DP值+6000、放回卡組的卡片每有1種顏色，對方1隻數碼寶貝的DP值-5000。",
                "【登场时】【进化时】消灭对方1只DP最低的数码宝贝。此后，可将对方废弃区中的2张卡牌放回到其卡组最下方，直到回合结束为止，此数码宝贝DP+6000，且选择对方的1只数码宝贝，放回的卡牌每有1种颜色，被选中的数码宝贝DP-5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may return 1 [TB] trait card from your trash to the hand. Then, you may play 1 level 5 or lower [TB] trait Digimon card from your hand without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴「TB」を持つカード1枚を手札に戻せる。その後、自分の手札から、特徴「TB」を持つLv.5以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，可將1張擁有「TB」特徵的卡片放回手牌。之後，從我方手牌中，1張擁有「TB」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，将1张拥有“TB”特征的卡牌放回到手牌中。此后，可以从我方的手牌中，不支付费用登场1张拥有“TB”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_LOWEST_THEN_RETURN_TWO_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_LOWEST_THEN_RETURN_TWO_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_return_then_play(ctx),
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 20;
        g.next_iid = 100;
        g
    }

    // The lowest-DP opponent Digimon (deleted by box1).
    static LOW: CardDef = CardDef {
        number: "T-LOW47",
        name: "T-LOW47",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The 16000-DP bystander (takes the −15000 and survives at 1000).
    static BIG: CardDef = CardDef {
        number: "T-BIG47",
        name: "T-BIG47",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    // The Q6820 pair: red&blue + blue&yellow = 3 distinct colours.
    static RB: CardDef = CardDef {
        number: "T-RB47",
        name: "T-RB47",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BY: CardDef = CardDef {
        number: "T-BY47",
        name: "T-BY47",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [TB] Digimon — the [On Deletion] return-then-free-play target.
    static TB4: CardDef = CardDef {
        number: "T-TB447",
        name: "T-TB447",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-BASE47",
        name: "T-BASE47",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's iid 1 (drives the [On Deletion] test).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL47",
        name: "T-OPPDEL47",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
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

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &LOW,
            &BIG,
            &RB,
            &BY,
            &TB4,
            &OPP_DELETER,
            &BASE5,
        ])
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "two §4-24 colour lines + the Shambala SDC"
        );
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(
            CARD.properties.contains(&Property::Ascension),
            "the deletion-site security placement is engine-fixed off this icon"
        );
    }

    // Q6820: returning 1 red&blue + 1 blue&yellow card = 3 DISTINCT colours → -15000 to one of
    // their Digimon, +6000 to this one, both for the turn; the returns land at their deck bottom.
    #[test]
    fn on_play_deletes_lowest_then_distinct_colour_debuff() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-047".into()];
        g.players[1].battle.push(inst(10, &["T-LOW47"]));
        g.players[1].battle.push(inst(11, &["T-BIG47"]));
        g.players[1].trash = vec!["T-RB47".into(), "T-BY47".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        ); // pays 12 → 8
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // the "by" gate
                // The 2-card return: the two dual-colour trash cards (the predicted just-deleted
                // T-LOW47 sits at option 2, unpicked).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Iids(vec![11]),
                ), // the −15000 target
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP Digimon (3000) was deleted"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            1000,
            "Q6820: 3 distinct colours (red/blue/yellow, blue deduped) → 16000 − 15000"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 100),
            18000,
            "+6000 to this Digimon for the turn"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-LOW47".to_string()],
            "both picked cards left the trash; the deleted card stayed"
        );
        assert_eq!(
            c.players[1].deck.len(),
            2,
            "the two returns went to their deck"
        );
        assert!(c.players[1].deck.iter().any(|x| x == "T-RB47"));
        assert!(c.players[1].deck.iter().any(|x| x == "T-BY47"));
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card deletes the lowest-DP opponent, then the distinct-colour "by".
    #[test]
    fn when_digivolving_deletes_lowest_then_distinct_colour_debuff() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE47"])); // Yellow Lv.5 — matches the digivolve req
        g.players[0].hand = vec!["EX12-047".into()];
        g.players[1].battle.push(inst(10, &["T-LOW47"]));
        g.players[1].battle.push(inst(11, &["T-BIG47"]));
        g.players[1].trash = vec!["T-RB47".into(), "T-BY47".into()];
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
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // the "by" gate
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Iids(vec![11]),
                ), // the −15000 target
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP Digimon (3000) was deleted"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            1000,
            "3 distinct colours (red/blue/yellow, blue deduped) → 16000 − 15000"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000 + 6000,
            "+6000 to this Digimon for the turn"
        );
    }

    // Q6818: with fewer than 2 returnable cards (empty trash + the 1 predicted deleted card),
    // the "by" is never offered — no gate, no +6000.
    #[test]
    fn fewer_than_two_candidates_skips_the_by_entirely() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-047".into()];
        g.players[1].battle.push(inst(10, &["T-LOW47"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "unique lowest (no pick) + pool < 2 (no gate) — nothing pauses"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the delete still ran"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 100),
            12000,
            "no +6000 — the 2-or-nothing \"by\" was unpayable (Q6818)"
        );
    }

    // [On Deletion]: return the trash [TB] card to hand, then play it for free (the returned
    // card is the predicted hand candidate).
    #[test]
    fn on_deletion_returns_tb_then_plays_it_free() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX12-047"]));
        g.players[0].trash = vec!["T-TB447".into()];
        g.players[1].battle.push(inst(10, &["T-OPPDEL47"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut picks = 0;
        let mut guard = 0;
        let mut first_pause_is_picker = false;
        while r == StepResult::AwaitDecision && guard < 7 {
            guard += 1;
            let d = e.decision().expect("d");
            // Round 3 (A10): the ChoosePendingEffect arm below accommodates the
            // §15-4-3 picker — assert it is the FIRST pause, turning the accommodation
            // into evidence of the Q6815 ordering window.
            if guard == 1 {
                first_pause_is_picker = matches!(d.kind, DecisionKind::ChoosePendingEffect { .. });
            }
            // Round 2 (Q6815): ＜Ascension＞ queues INTO the §15-4-3 batch with the
            // [On Deletion], so the picker asks first — take the default order (AskEach:
            // the [On Deletion] resolves, then the keyword's own you-may, declined here so
            // the body stays in the trash).
            let is_ascension = format!("{:?}", d.prompt).contains("Ascension");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(!is_ascension))
                }
                DecisionKind::ChooseCards { .. } => {
                    picks += 1;
                    // Return pick: T-TB447 (index 0; 047's own card is option 1). Play pick: the
                    // returned card (the only Lv.≤5 candidate).
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            first_pause_is_picker,
            "the first pause is the §15-4-3 picker over [On Deletion] + ＜Ascension＞"
        );
        assert_eq!(picks, 2, "the trash-return pick, then the free-play pick");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TB447")),
            "the returned [TB] Digimon was played for free"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["EX12-047".to_string()],
            "only this card's own deleted body remains in the trash"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the returned card went on to the field"
        );
        assert_eq!(c.memory, 0, "the play was free");
    }
}
