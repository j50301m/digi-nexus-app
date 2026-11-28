//! EX5-023 WereGarurumon (X Antibody)（ワーガルルモンX抗体） — Digimon / Blue·Purple / Lv.5 / DP 8000 / play 8 /
//!   Ultimate / Vaccine / [Beastkin]·[X-Antibody].
//! Digivolve: Blue·Purple Lv.4: Cost 4 (§4-24 dump row `["blue","purple"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] [WereGarurumon]: Cost 1.
//! [Effect]
//!   [When Digivolving] By trashing 2 cards in your hand, unsuspend this Digimon. Then, if
//!     [WereGarurumon] or [X Antibody] is in this Digimon's digivolution cards, you may return 1
//!     Digimon card with [Garurumon] or [X Antibody] in its name from your trash to the hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If this Digimon has [Garurumon] or [Omnimon] in its name, by
//!     trashing 1 card in your hand, unsuspend this Digimon.
//! [Security] (none)
//!
//! References: Q1827, Q3583, §15-7-2, §2-3-1-2, §2-3-1-3.

use crate::card_query::catalog::ex5_023 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_023::INH_TRASH1_PICK;
use crate::decision::prompt::catalog::ex5_023::INH_UNSUSPEND_GATE;
use crate::decision::prompt::catalog::ex5_023::RETURN_PICK;
use crate::decision::prompt::catalog::ex5_023::TRASH2_PICK;
use crate::decision::prompt::catalog::ex5_023::UNSUSPEND_GATE;

/// Whether a card NAMED [WereGarurumon] or NAMED [X Antibody] is among `me`'s digivolution cards.
/// 「進化元に「ワーガルルモン」/「X抗体」がある」 — two BARE brackets ⇒ §2-3-1-2 EXACT name on both halves.
/// Q1827 answers this exact idiom on BT9-028, this card's earlier printing: "you must have a card
/// whose name is either [WereGarurumon] or [X Antibody] … Having a card with [X Antibody] in its
/// traits doesn't count."
fn weregarurumon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex5_023::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex5_023::NAME_EXACT_2)
}

/// A trash Digimon whose NAME CONTAINS [Garurumon] or [X Antibody] — this one IS a §2-3-1-3
/// substring reference (「名称に「ガルルモン」/「X抗体」を含む」 / "with […] in its name"), the opposite
/// half of the same card's bare-bracket gate above. Still a NAME test: the [X-Antibody] trait is
/// not a name (Q1827/Q1899), so a trait-only Digimon is not a candidate.
fn garurumon_or_xab_named_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::PRINTED_1.matches(&d) || query::NAME_CONTAINS_X_ANTIBODY.matches(&d))
}

/// `[When Digivolving]`: Part A optional trash-2 → unsuspend self; Part B optional return-1 from
/// trash (independent, gated on the digivolution-card condition).
static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return false;
        }

        let hand_len = ctx.game.own_hand().len();
        if hand_len < 2 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(2),
            auto_single: false,
            prompt: &TRASH2_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::then_sequence(
                vec![Op::Unsuspend { iid: me.clone() }],
                move |ctx, _applied| then_return_a_garurumon(ctx, me),
            ))
        }),
    }),
};

/// Part B, reached only because Part A's cost was paid (Q3583): "if [WereGarurumon] or [X Antibody]
/// is in this Digimon's digivolution cards, you may return 1 [Garurumon]/[X Antibody]-named Digimon
/// card from your trash to the hand." Read on the trash the cost left, so a card trashed to pay it
/// is an ordinary candidate at its real index (Q3663).
fn then_return_a_garurumon(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;
    if !weregarurumon_or_xab_in_digivolution(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(garurumon_or_xab_named_digimon)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(idx) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
        .first()
        .and_then(|&j| cands.get(j))
        .map(|(i, _)| *i)
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// Inherited `[When Attacking][OPT]`: while buried under a [Garurumon]/[Omnimon]-named carrier, the
/// optional cost "by trashing 1 hand card, unsuspend this Digimon".
static INHERITED_ON_ATTACKING_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !(ctx.matches_name(&me, &query::PRINTED_1)
            || ctx.matches_name(&me, &query::NAME_CONTAINS_OMNIMON))
        {
            return false;
        }
        let hand_len = ctx.game.own_hand().len();
        if hand_len < 1 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&INH_UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &INH_TRASH1_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-023",
    name: "ワーガルルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed "Blue·Purple Lv.4 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [WereGarurumon]: Cost 1 (bare-bracket name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ワーガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing 2 cards in your hand, unsuspend this Digimon. Then, if [WereGarurumon] or [X Antibody] is in this Digimon's digivolution cards, you may return 1 Digimon card with [Garurumon] or [X Antibody] in its name from your trash to the hand.",
                "【進化時】自分の手札を2枚破棄することで、このデジモンをアクティブにする。その後、このデジモンの進化元に「ワーガルルモン」/「X抗体」があるなら、自分のトラッシュから、名称に「ガルルモン」/「X抗体」を含むデジモンカード1枚を手札に戻せる。",
                "【進化時】廢除我方手牌2張，並將此數碼寶貝置為活動狀態。之後，若此數碼寶貝的進化元中有「獸人加魯魯」/「X抗體」，從我方廢卡區中，可將1張名稱包含「加魯魯獸」/「X抗體」的數碼寶貝卡放回手牌。",
                "【进化时】可丢弃我方的2张手牌，并将此数码宝贝转换为活跃状态。此后，若此数码宝贝的进化源中存在“狼人加鲁鲁兽”/“X抗体”，则可以从我方的废弃区中，将1张名称中包含“加鲁鲁兽”/“X抗体”的数码宝贝卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has [Garurumon] or [Omnimon] in its name, by trashing 1 card in your hand, unsuspend this Digimon.",
                "【アタック時】［ターンに1回］このデジモンが名称に「ガルルモン」/「オメガモン」を含むなら、自分の手札を1枚破棄することで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「加魯魯獸」/「奧米加獸」，廢除我方手牌1張，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“加鲁鲁兽”/“奥米加兽”，则可丢弃我方的1张手牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_ON_ATTACKING_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 named "WereGarurumon" — the [WereGarurumon] cost-1 source AND a [WereGarurumon]-name
    // digivolution card (so Part B's condition holds).
    static WERE4: CardDef = CardDef {
        number: "T-WERE4",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEASTKIN],
        ..CardDef::EMPTY
    };
    // A plain Blue Lv.4 (via the cost-4 line) — no [WereGarurumon]/[X Antibody] under-card.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A trash [Garurumon]-named Digimon (Part B return target).
    static GARU_TRASH: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the Part B GATE at once: its name CONTAINS both
    // "WereGarurumon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named
    // neither [WereGarurumon] nor [X Antibody]. Q1827 answers precisely this idiom on BT9-028, this
    // card's earlier printing.
    static WERE_X4: CardDef = CardDef {
        number: "T-WEREX4",
        name: "ワーガルルモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A trash Digimon carrying ONLY the [X-Antibody] TRAIT: the Part B return candidate reads
    // 「名称に…を含む」 (§2-3-1-3 NAME contains), so a trait is not enough (Q1827/Q1899).
    static TRAIT_ONLY_TRASH: CardDef = CardDef {
        number: "T-TRO",
        name: "Foomon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // Inherited fixtures: a [Garurumon]-named top over the buried WereGarurumon(X).
    static GARU_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PTOP",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ワーガルルモン") && r.cost == 1)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [When Digivolving] from a SUSPENDED [WereGarurumon] source: pay Part A (trash 2 hand) →
    // unsuspend self; Part B returns 1 [Garurumon] Digimon from trash (a WereGarurumon under-card
    // satisfies the condition). Revert-proof for the unsuspend: without paying it stays suspended.
    #[test]
    fn digivolving_unsuspends_and_returns_from_trash() {
        let reg = Registry::new(vec![&CARD, &WERE4, &FILL, &GARU_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-WERE4"], true)); // suspended source
        g.players[0].hand = vec!["EX5-023".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-GARU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // [WereGarurumon] source satisfies cost-1 / cost-4 lines → pick the cost-1 line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..min.max(1) as usize).collect()))
                }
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
            .expect("WereGarurumon(X)");
        assert!(
            !me.suspended,
            "Part A trashed 2 hand cards → unsuspended this Digimon"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GARU".to_string()),
            "Part B returned the [Garurumon] from trash"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-GARU".to_string()),
            "the returned card left the trash"
        );
    }

    // Declining Part A leaves the Digimon suspended (revert-proof for the unsuspend). Part B also
    // does not fire (a plain source has no [WereGarurumon]/[X Antibody] digivolution card).
    #[test]
    fn declining_leaves_suspended_and_no_return() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FILL, &GARU_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PL4"], true)); // suspended plain source
        g.players[0].hand = vec!["EX5-023".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-GARU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("WereGarurumon(X)");
        assert!(me.suspended, "declined Part A → still suspended");
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-GARU".to_string()),
            "no [WereGarurumon]/[X Antibody] under-card → no return"
        );
    }

    /// Digivolves this card onto `under`, always paying Part A, and returns whether the single trash
    /// card ended up back in hand (= Part B both passed its gate and found a candidate).
    fn part_b_returned(under: &[&str], trash: &str, extra: Vec<&'static CardDef>) -> bool {
        let mut defs: Vec<&'static CardDef> = vec![&CARD, &FILL];
        defs.extend(extra);
        let reg = Registry::new(defs);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, under, true));
        g.players[0].hand = vec!["EX5-023".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec![trash.into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..min.max(1) as usize).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &trash.to_string())
    }

    // The two name references in Part B are DIFFERENT kinds and are tested separately:
    // the GATE 「進化元に「ワーガルルモン」/「X抗体」がある」 is §2-3-1-2 EXACT (Q1827 on BT9-028),
    // the CANDIDATE 「名称に「ガルルモン」/「X抗体」を含む」 is §2-3-1-3 CONTAINS. Neither is the trait.
    #[test]
    fn part_b_gate_is_exact_name_and_candidate_is_name_contains() {
        // gate: a look-alike under-card (containing name + [X-Antibody] trait) does NOT open it.
        assert!(
            !part_b_returned(&["T-WEREX4"], "T-GARU", vec![&WERE_X4, &GARU_TRASH]),
            "\"WereGarurumon (X Antibody)\" is neither a card NAMED [WereGarurumon] nor one NAMED \
             [X Antibody] — Part B never runs"
        );
        // gate: a card NAMED exactly "X Antibody" DOES open it.
        assert!(
            part_b_returned(
                &["T-XAB", "T-WEREX4"],
                "T-GARU",
                vec![&WERE_X4, &X_ANTIBODY, &GARU_TRASH]
            ),
            "a card NAMED exactly \"X Antibody\" satisfies the gate"
        );
        // candidate: with the gate open, a trash Digimon carrying only the [X-Antibody] TRAIT is
        // not a "[Garurumon]/[X Antibody] in its NAME" card, so there is nothing to return.
        assert!(
            !part_b_returned(
                &["T-XAB", "T-WEREX4"],
                "T-TRO",
                vec![&WERE_X4, &X_ANTIBODY, &TRAIT_ONLY_TRASH]
            ),
            "the [X-Antibody] TRAIT is not a NAME — a trait-only trash Digimon is not a candidate"
        );
    }

    // Inherited [When Attacking][OPT]: a [Garurumon]-named carrier attacking may trash 1 hand card to
    // unsuspend itself (it suspended to attack). Revert-proof: a non-matching top doesn't offer it.
    #[test]
    fn inherited_unsuspends_when_garurumon_named() {
        let reg = Registry::new(vec![&CARD, &GARU_TOP, &PLAIN_TOP, &FILL]);
        for (top, expect_unsuspended) in [("T-GTOP", true), ("T-PTOP", false)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 3;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["EX5-023", top], false)); // carrier, WereGarurumon(X) buried
            g.players[0].hand = vec!["T-FILL".into()];
            g.players[1].security = vec![SecCard::down("T-FILL".into())];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min, .. } => {
                        e.answer_choice(Answer::Indices((0..min as usize).collect()))
                    }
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
                .expect("carrier");
            assert_eq!(
                !me.suspended, expect_unsuspended,
                "[Garurumon]-named carrier unsuspends after attacking (paid); plain top does not"
            );
        }
    }
}
