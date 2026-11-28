//! BT14-007 Agumon（アグモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / digivolve Red 0 from Lv.2 / Rookie /
//!   Vaccine / [Reptile].
//! Effect: [Special Digivolution Condition] [Digivolve][Koromon]: Cost 0
//!         [Start of Your Main Phase] If you have a Tamer with [Tai Kamiya] in its name, this Digimon
//!           may digivolve into [Greymon] in your hand without paying the cost.
//! Inherited: [Your Turn] While this Digimon has [Greymon] or [Omnimon] in its name, it gets +2000 DP.
//! Security: (none)
//! Q&A: Q2373 — the effect does NOT ignore digivolution requirements (only a hand [Greymon] whose
//!      printed line accepts this Agumon is a valid target; the cost is waived).

use crate::card_query::catalog::bt14_007 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_007::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt14_007::DIGIVOLVE_PICK;

/// §2-3-1-2 "into [Greymon]" — the card named exactly [Greymon]; the inherited box below is the
/// §2-3-1-3 containment read.
fn greymon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_GREYMON.matches(&d)
}

/// "a Tamer with [Tai Kamiya] in its name in play" (controller's field).
fn has_tai_kamiya(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
            && ctx.matches_name(&inst.iid(), &query::NAME_CONTAINS_2)
    })
}

fn start_main_free_digivolve(ctx: &ActivationCtx) -> RunResult {
    if !has_tai_kamiya(ctx) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The hand slots this Agumon may reach — the engine's own enumeration, narrowed to the
    // [Greymon] name this effect prints.
    let hand_cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt14_007::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| greymon(d),
    );
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        // Q2373/Q1740: the cost is waived, the digivolution requirements are not.
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt14_007::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve][Koromon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] If you have a Tamer with [Tai Kamiya] in its name, this Digimon may digivolve into [Greymon] in your hand without paying the cost.",
            "【自分のメインフェイズ開始時】名称に「八神太一」を含む自分のテイマーがいるなら、このデジモンを手札の「グレイモン」にコストを支払わずに進化できる。",
            "【我方主要階段開始時】若場上存在我方名稱包含「八神太一」的馴獸師，此數碼寶貝不需耗費消耗值即可進化成手牌中的「暴龍獸」。",
            "【我方的主要阶段开始时】若我方场上存在名称中包含“八神太一”的驯兽师，则可以不支付费用将此数码宝贝进化成手牌中的“暴龙兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| start_main_free_digivolve(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card().is_some_and(|d| {
                    d.matches_name(&query::NAME_CONTAINS_GREYMON)
                        || d.matches_name(&query::PRINTED_1)
                })
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OTHER4: CardDef = CardDef {
        number: "T-OT4",
        name: "Otherドラモン", // NOT a [Greymon] — line accepts but name fails
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Main] with Tai Kamiya → digivolve into hand [Greymon] free (cost 0).
    #[test]
    fn start_main_free_digivolves_into_greymon_with_tai() {
        let reg = Registry::new(vec![&CARD, &TAI, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, where StartOf(Main) fires
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-007"]));
        g.players[0].battle.push(inst(2, &["T-TAI"]));
        g.players[0].hand = vec!["T-GREY".into()];
        g.players[0].deck = vec!["T-GREY".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // Advance into Main → [Start of Your Main Phase] fires.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let agu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("agu");
        assert_eq!(
            agu.stack_top().map(String::as_str),
            Some("T-GREY"),
            "digivolved into Greymon"
        );
        assert_eq!(c.memory, 3, "free digivolve (no cost paid)");
    }

    // Without Tai Kamiya, the [Start of Main] does nothing.
    #[test]
    fn no_free_digivolve_without_tai() {
        let reg = Registry::new(vec![&CARD, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-007"]));
        g.players[0].hand = vec!["T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let agu = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .cloned()
            .expect("agu");
        assert_eq!(
            agu.stack_top().map(String::as_str),
            Some("BT14-007"),
            "no Tai → no digivolve"
        );
    }

    /// A [Greymon] printing whose only line wants a BLUE Lv.3 — this red Agumon never meets it.
    static GREYMON_BLUE: CardDef = CardDef {
        number: "T-GREYB",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q2373/Q1740: "without paying the cost" is not "ignoring the digivolution requirements". With
    // only the blue printing in hand there is nothing to ask about — no gate.
    #[test]
    fn no_greymon_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &TAI, &GREYMON_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-007"]));
        g.players[0].battle.push(inst(2, &["T-TAI"]));
        g.players[0].hand = vec!["T-GREYB".into()];
        g.players[0].deck = vec!["T-GREYB".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_gate, "no [Greymon] it can reach → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the blue line refuses the red Agumon"
        );
        assert_eq!(c.players[0].hand, ["T-GREYB"]);
        assert_eq!(c.memory, 3);
    }

    // With BOTH printings in hand only the one whose line accepts this Agumon is offered.
    #[test]
    fn the_target_pick_offers_only_the_greymon_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &TAI, &GREYMON, &GREYMON_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-007"]));
        g.players[0].battle.push(inst(2, &["T-TAI"]));
        g.players[0].hand = vec!["T-GREYB".into(), "T-GREY".into()];
        g.players[0].deck = vec!["T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = Some(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            offered,
            Some(vec!["T-GREY".to_string()]),
            "the blue printing is not a legal destination"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GREY"),
        );
    }

    // inherited +2000: the carrier's name contains [Greymon] → +2000 on your turn.
    #[test]
    fn inherited_plus_2000_for_greymon_name() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &OTHER4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // Agumon buried under a [Greymon] top → carrier name contains Greymon.
        g.players[0].battle.push(inst(1, &["BT14-007", "T-GREY"]));
        // Agumon buried under a non-Greymon top → no buff.
        g.players[0].battle.push(inst(2, &["BT14-007", "T-OT4"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "[Greymon] name → +2000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "non-Greymon name → no buff"
        );
    }
}
