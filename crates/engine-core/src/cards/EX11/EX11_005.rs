//! EX11-005 Yaamon（ヤーモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Lesser]/[LIBERATOR].
//! Number: EX11-005 · Name: Yaamon · Card Type: Digi-Egg · Colour: Purple · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Lesser]/[LIBERATOR].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Start of Your Main Phase] This Digimon may digivolve into a [Dark Dragon] or [Evil Dragon]
//!     trait Digimon card in the trash with the digivolution cost reduced by 1. If this effect
//!     digivolved, trash 2 cards in your hand.
//! [Security] (none)
//! Q&A:
//!   Q5791 — the digivolution BONUS DRAW happens FIRST, THEN you trash 2 cards in your hand.
//!   Q5792 — you can activate even with 0 cards in hand; but if you have just 1 card in hand after
//!           digivolving with this effect, you must trash it (trash as many as possible, up to 2).
//!
//! References: §8-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_005::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_005::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex11_005::TRASH_TWO_PICK;

/// A trash digivolve TARGET: a Digimon card with the [Dark Dragon] or [Evil Dragon] trait.
fn dark_or_evil_dragon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex11_005::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex11_005::TRAIT_EXACT_2.matches(&d))
}

fn start_of_main(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Candidate trash targets: [Dark Dragon]/[Evil Dragon] cards the host may normally digivolve into.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &host,
            CardZone::Trash,
            &crate::effect_evolution::catalog::ex11_005::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &dark_or_evil_dragon,
        )
        .into_iter()
        .filter_map(|i| ctx.game.trash(p).get(i).map(|c| (i, c.clone())))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((trash_index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // "If this effect digivolved, trash 2 cards in your hand." Q5791: the §8-1-3 bonus draw resolves
        // FIRST, so the pick runs on the hand the digivolve produced. Q5792: trash min(2, hand) — as
        // many as possible.
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromTrash {
                controller: p,
                target: host,
                trash_index,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::ex11_005::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            |ctx, applied| {
                // "If this effect digivolved": read what the op did, not what was asked — a
                // digivolution the King Drasil lock (BT13-007) refused leaves the hand alone.
                if !applied.took_effect(0) {
                    return Ok(Outcome::Nothing);
                }
                let p = ctx.controller;
                let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
                if hand.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                let want = hand.len().min(2) as u8;
                // Forced when fewer than 2 available (auto-resolves), else the player picks `want`.
                let picks = ctx.pick_from_cards_prompt(hand, want, want, &TRASH_TWO_PICK)?;
                if picks.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                    player: p,
                    indices: picks,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-005",
    name: "ヤーモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] This Digimon may digivolve into a [Dark Dragon] or [Evil Dragon] trait Digimon card in the trash with the digivolution cost reduced by 1. If this effect digivolved, trash 2 cards in your hand.",
            "【自分のメインフェイズ開始時】このデジモンをトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードに支払う進化コスト-1で進化できる。この効果で進化したなら、自分の手札2枚を破棄する。",
            "【我方主要階段開始時】此數碼寶貝可以耗費進化消耗值-1進化成廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡。若以此效果進化，廢除我方手牌2張。",
            "【我方的主要阶段开始时】可以将此数码宝贝以需支付的进化费用-1进化成废弃区中拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌。若通过此效果进化，则丢弃我方的2张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| start_of_main(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Purple host (over Yaamon) with a Purple Lv.3 → the trash target's printed line.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Dark Dragon] Lv.4 trash target with a printed Purple Lv.3 line (cost 2).
    static TARGET: CardDef = CardDef {
        number: "T-DD",
        name: "DarkDragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX11-005");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "レッサー型"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.effects[0].when, When::StartOf(Phase::Main)));
    }

    // [Start of Your Main]: host over Yaamon digivolves into a [Dark Dragon] trash card at cost
    // 2-1=1; then (Q5791) trashes 2 cards in hand (after the bonus draw). Driven through the engine.
    #[test]
    fn start_main_digivolves_from_trash_then_trashes_two() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 5; // enough for the cost-1 digivolve
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-005", "T-HOST"])); // Yaamon buried under a Lv.3 host
        g.players[0].trash = vec!["T-DD".into()]; // the [Dark Dragon] digivolve target
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()]; // 2 in hand to trash
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // bonus draw + spare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The digivolve TARGET pick has exactly 1 option (min/max 1); the trash-2 pick has
                // the 3 post-draw hand candidates (pick exactly 2).
                DecisionKind::ChooseCards { min: 1, .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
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
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-DD"),
            "the host digivolved into the [Dark Dragon] trash card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DD"),
            "the target left the trash"
        );
        // Bonus draw = 1 card, +2 hand → 3 hand before trashing 2 → 1 left.
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "trashed 2 of the 3 post-draw hand cards"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 1,
            "digivolve cost 2 - 1 = 1 paid"
        );
    }

    // Declining the gate → no digivolve and no trash ("may"). Revert-proof for the optional gate.
    #[test]
    fn declined_gate_no_digivolve_no_trash() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-005", "T-HOST"]));
        g.players[0].trash = vec!["T-DD".into()];
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-HOST"),
            "did not digivolve"
        );
        assert_eq!(c.players[0].hand.len(), 2, "no trash when declined");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DD"),
            "the target stays in trash"
        );
    }

    // Q5792: with 0 cards in hand, still activatable; after the bonus draw (1 card) that 1 card must
    // be trashed (trash as many as possible, up to 2).
    #[test]
    fn q5792_zero_hand_trashes_the_single_drawn_card() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-005", "T-HOST"]));
        g.players[0].trash = vec!["T-DD".into()];
        g.players[0].hand = vec![]; // 0 cards in hand
        g.players[0].deck = vec!["T-FILL".into()]; // exactly the bonus-draw card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-DD"),
            "digivolved even with 0 hand"
        );
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "Q5792: the single drawn card was trashed"
        );
    }

    // BT13-007 King Drasil_7D6 in the breeding area: "[Breeding][Your Turn] All of your Digimon
    // can't digivolve." The candidate filter reads the printed line only, so the digivolution is
    // still offered; the op is refused by the lock, and "if this effect digivolved" is then false —
    // the two hand cards stay. Both cards are the real ones.
    #[test]
    fn king_drasil_lock_refuses_the_digivolution_and_keeps_the_hand() {
        let reg = crate::card_registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(9, &["BT13-007"])); // the lock, live on p0's turn
        g.players[0].battle.push(inst(1, &["EX11-005", "ST1-03"])); // Yaamon under a red Lv.3
        g.players[0].trash = vec!["BT12-010".into()]; // Growlmon [Dark Dragon]: Red Lv.3 line
        g.players[0].hand = vec!["ST1-02".into(), "ST1-02".into()];
        g.players[0].deck = vec!["ST1-02".into(), "ST1-02".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min: 1, .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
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
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("ST1-03"),
            "the lock refused the digivolution"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT12-010"),
            "the target stays in the trash"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "no digivolution ⇒ nothing is trashed from the hand"
        );
        assert_eq!(crate::memory_from(c, 0), 5, "and no cost was paid");
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the digivolve (with its §8-1-3 bonus draw, Q5791) is step 1; the
    // "trash 2 cards in your hand" pick reads the hand that produced, never the deck top.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-005", "T-HOST"]));
        g.players[0].trash = vec!["T-DD".into()];
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-005".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::ThenSequence { ops, then } = start_of_main(&ctx).expect("no pause")
        else {
            panic!("expected the two-step digivolve-then-trash shape");
        };
        assert!(
            matches!(&(ops.as_slice()), [crate::OpData::EffectDigivolveFromTrash { target: expected_instance_0, .. }] if expected_instance_0.eq(&ctx.game.test_reference(1)))
        );
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the bonus-draw card is not a candidate early"
        );
    }

    // "If this effect digivolved" is read off the op's report: a refused digivolution (`Failed`)
    // trashes nothing even with cards in hand, and a taken one asks for the trash pick.
    #[test]
    fn the_trash_follows_only_a_digivolution_that_happened() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-005", "T-HOST"]));
        g.players[0].trash = vec!["T-DD".into()];
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        // The answer cursor advances as the run consumes the gate and the pick, so each run of
        // the box gets a fresh context.
        let ctx = || {
            Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("EX11-005".into()),
                0,
                crate::LiveEvent::PhaseStarted(Phase::Main),
                When::StartOf(Phase::Main),
                None,
                None,
                None,
                &answers,
                0,
            )
        };
        let refused = (ctx()).test_activation();
        let crate::OutcomeData::ThenSequence { then, .. } =
            start_of_main(&refused).expect("no pause")
        else {
            panic!("expected the two-step digivolve-then-trash shape");
        };
        assert!(
            matches!(
                then(
                    &refused,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a refused digivolution trashes nothing"
        );
        let taken = (ctx()).test_activation();
        let crate::OutcomeData::ThenSequence { then, .. } =
            start_of_main(&taken).expect("no pause")
        else {
            panic!("expected the two-step digivolve-then-trash shape");
        };
        assert!(
            then(
                &taken,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
            )
            .is_err(),
            "a taken digivolution asks which 2 cards to trash"
        );
    }
}
