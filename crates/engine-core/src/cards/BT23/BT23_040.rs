//! BT23-040 Wormmon（ワームモン） — Digimon / Green / Lv.3 / DP 3000 / play 4 / Rookie / Free / [Larva]/[Hudie]/[CS].
//! Digivolve: Green Lv.2: Cost 1. [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait:
//!   Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By placing 1 of your [Erika Mishima] as this Digimon's bottom
//!     digivolution card, this Digimon may digivolve into [Hudiemon] in the hand or trash with the
//!     digivolution cost reduced by 2.
//! [Inherited]
//!   [All Turns] All of your Digimon with the [Hudie] trait get +1000 DP.
//! [Security] (none)
//! Q&A: Q5302 — the placed [Erika Mishima] must come from the BATTLE AREA (not hand/trash).

use crate::card_query::catalog::bt23_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_040::ERIKA_GATE;
use crate::decision::prompt::catalog::bt23_040::ERIKA_PICK;
use crate::decision::prompt::catalog::bt23_040::HUDIEMON_PICK;

/// "All of your Digimon with the [Hudie] trait" — the inherited grant recipients (§4-3-1 top).
fn hudie_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt23_040::TRAIT_EXACT_1.matches(&d)
}

/// A [Hudiemon] Digimon card (the digivolve-into target).
fn hudiemon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_HUDIEMON.matches(&d)
}

/// `(zone, index, card)` for each [Hudiemon] `me` may digivolve into. "With the digivolution cost
/// reduced by 2" reduces a REAL line, it never waives the requirements (Q1740) — the trash slots
/// come from the engine's own enumeration on the axes the op declares, and the hand ones from the
/// query named for `Op::BlastDigivolve`, which runs the axes that op validates with.
fn hudiemon_targets(ctx: &Ctx, me: Iid) -> Vec<(Zone, usize, CardId)> {
    let p = ctx.controller;
    let mut out: Vec<(Zone, usize, CardId)> = Vec::new();
    for i in ctx.blast_digivolve_candidates(&me, CardZone::Hand, &hudiemon_card) {
        if let Some(c) = ctx.game.own_hand().get(i) {
            out.push((Zone::Hand, i, c.clone()));
        }
    }
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_040::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &hudiemon_card,
    ) {
        if let Some(c) = ctx.game.trash(p).get(i) {
            out.push((Zone::Trash, i, c.clone()));
        }
    }
    out
}

/// `[Start of Your Main Phase]`: by placing a battle-area [Erika Mishima] (Q5302) under this
/// Digimon, digivolve into a hand/trash [Hudiemon] with the digivolution cost reduced by 2.
static START_OF_MAIN_ERIKA_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ERIKA_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| {
            ctx.game
                .battle(ctx.controller)
                .map(|i| i.iid())
                .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_ERIKA_MISHIMA))
                .collect()
        },
        prompt: &ERIKA_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        // §15-7-2 / §15-8-3-7: the [Hudiemon] pool, its slots and its line costs are read, and
        // chosen, on the board the placement left.
        let cands = hudiemon_targets(ctx, me.clone());
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        // Zone tags only when the pick actually spans hand AND trash (the common.rs convention).
        let zones: Vec<CardZone> = if cands.windows(2).all(|w| w[0].0 == w[1].0) {
            Vec::new()
        } else {
            cands
                .iter()
                .map(|(z, _, _)| match z {
                    Zone::Trash => CardZone::Trash,
                    _ => CardZone::Hand,
                })
                .collect()
        };
        let Some((zone, index, _)) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &HUDIEMON_PICK)?
            .first()
            .and_then(|&pos| cands.get(pos).cloned())
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![match zone {
            Zone::Hand => Op::BlastDigivolve {
                target: me,
                hand_index: index,
                payment: Payment::PrintedCost { discount: 2 },
            },
            _ => Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: me,
                trash_index: index,
                payment: Payment::PrintedCost { discount: 2 },
                requirements: crate::effect_evolution::catalog::bt23_040::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT23-040",
    name: "ワームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::LARVA,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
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
            "[Start of Your Main Phase] By placing 1 of your [Erika Mishima] as this Digimon's bottom digivolution card, this Digimon may digivolve into [Hudiemon] in the hand or trash with the digivolution cost reduced by 2.",
            "【自分のメインフェイズ開始時】自分の「御島エリカ」1体をこのデジモンの進化元の下に置くことで、このデジモンを手札/トラッシュの「フーディエモン」に支払う進化コスト-2で進化できる。",
            "【我方主要階段開始時】將我方1隻「御島艾莉卡」放置在此數碼寶貝的進化元最下面，此數碼寶貝可以耗費進化消耗值-2進化成手牌/廢卡區中的「羽蝶獸」。",
            "【我方的主要阶段开始时】可将我方场上的1张“御岛艾莉卡”置于此数码宝贝的进化源最下方，并可以将此数码宝贝以需支付的进化费用-2进化成手牌/废弃区中的“胡蝶兽”。",
        ),
    }],
    effects: &[Effect::staged(
        When::StartOf(Phase::Main),
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &START_OF_MAIN_ERIKA_DIGIVOLVE_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(hudie_field_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ERIKA: CardDef = CardDef {
        number: "T-ERIKA",
        name: "御島エリカ",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Hudiemon] whose printed line accepts a green Lv.3 for cost 3.
    static HUDIEMON: CardDef = CardDef {
        number: "T-HUDIE",
        name: "フーディエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    /// A [Hudiemon] whose only line wants a BLUE Lv.3 — the green Wormmon never meets it.
    static HUDIEMON_BLUE_LINE: CardDef = CardDef {
        number: "T-HUDIEB",
        name: "フーディエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires the trigger
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    /// Runs to idle, recording every card list the run offered.
    fn run_to_idle(e: &mut Engine<'_>, mut r: StepResult) -> Vec<Vec<CardId>> {
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        offered
    }

    // Hand path: place the battle Erika under, digivolve into the hand [Hudiemon] for 3 − 2 = 1.
    #[test]
    fn start_of_main_places_erika_and_digivolves_from_hand() {
        let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIEMON, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-040"]));
        g.players[0].battle.push(inst(2, &["T-ERIKA"]));
        g.players[0].hand = vec!["T-HUDIE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let worm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            worm.stack(),
            vec![
                "T-ERIKA".to_string(),
                "BT23-040".to_string(),
                "T-HUDIE".to_string()
            ],
            "Erika at the bottom, Hudiemon digivolved on top"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Erika instance left the field"
        );
        assert_eq!(c.memory, 4, "line cost 3 − 2 = 1 paid (5 → 4)");
    }

    // §15-7-5: with no [Hudiemon] anywhere the digivolve cannot happen, but the placement is still
    // offered and still paid — burying your own [Erika Mishima] is worth doing on its own.
    #[test]
    fn the_erika_gate_is_offered_with_no_hudiemon() {
        let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIEMON, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-040"]));
        g.players[0].battle.push(inst(2, &["T-ERIKA"]));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&ERIKA_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ERIKA_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with no [Hudiemon] to reach");
        let c = e.committed();
        let worm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            worm.stack(),
            vec!["T-ERIKA".to_string(), "BT23-040".to_string()],
            "the cost was really paid — the Erika is the bottom digivolution card"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Trash path: the same reduction applies to a trash [Hudiemon].
    #[test]
    fn start_of_main_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIEMON, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-040"]));
        g.players[0].battle.push(inst(2, &["T-ERIKA"]));
        g.players[0].trash = vec!["T-HUDIE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let worm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            worm.stack_top().map(String::as_str),
            Some("T-HUDIE"),
            "digivolved from trash"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-HUDIE"),
            "it left the trash"
        );
        assert_eq!(c.memory, 4, "line cost 3 − 2 = 1 paid (5 → 4)");
    }

    // A cost reduction is not a requirement waiver — a blue Lv.3 line refuses this green Lv.3
    // Wormmon, so the trash [Hudiemon] is never offered and the placement cost is all that happens.
    #[test]
    fn a_card_the_source_cannot_reach_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIEMON_BLUE_LINE, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-040"]));
        g.players[0].battle.push(inst(2, &["T-ERIKA"]));
        g.players[0].trash = vec!["T-HUDIEB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        let offered = run_to_idle(&mut e, r);
        assert!(
            offered.is_empty(),
            "no printed line accepts the source → nothing offered"
        );
        let c = e.committed();
        let worm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            worm.stack(),
            vec!["T-ERIKA".to_string(), "BT23-040".to_string()],
            "the cost was paid but nothing digivolved"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HUDIEB"),
            "the card stayed in the trash"
        );
        assert_eq!(c.memory, 5, "nothing was paid for a digivolution");
    }

    // Beside a [Hudiemon] whose line does accept the source, only that one is offered.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIEMON, &HUDIEMON_BLUE_LINE, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-040"]));
        g.players[0].battle.push(inst(2, &["T-ERIKA"]));
        g.players[0].trash = vec!["T-HUDIEB".into(), "T-HUDIE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        let offered = run_to_idle(&mut e, r);
        assert_eq!(
            offered,
            vec![vec!["T-HUDIE".to_string()]],
            "the blue-line [Hudiemon] is not a candidate"
        );
        let c = e.committed();
        let worm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(worm.stack_top().map(String::as_str), Some("T-HUDIE"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-HUDIEB"));
    }

    // Q5302: an [Erika Mishima] in the HAND can't pay the cost — the box is not offered at all.
    #[test]
    fn hand_erika_does_not_qualify() {
        let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIEMON, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-040"]));
        g.players[0].hand = vec!["T-ERIKA".into(), "T-HUDIE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(
            r,
            StepResult::Idle,
            "no battle-area Erika → no offer (Q5302)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "Wormmon unchanged"
        );
    }

    // Inherited [All Turns]: ALL your [Hudie] Digimon get +1000 while BT23-040 is a digivolution card.
    #[test]
    fn inherited_boosts_all_hudie() {
        let reg = Registry::new(vec![&CARD, &HUDIEMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // Carrier: Hudiemon over the buried Wormmon (itself [Hudie] → boosted too).
        g.players[0].battle.push(inst(1, &["BT23-040", "T-HUDIE"]));
        g.players[0].battle.push(inst(2, &["T-FILL"])); // another [Hudie]
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 1000,
            "the carrier [Hudie] +1000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            2000 + 1000,
            "the other [Hudie] +1000"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIEMON, &FILL]);
            let mut g = base();
            g.players[0].battle.push(inst(1, &["BT23-040"]));
            g.players[0].battle.push(inst(2, &["T-ERIKA"]));
            g.players[0].hand = vec!["T-HUDIE".into()];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first =
                crate::cards::common::act_with_placement_order(&mut e, Action::AdvancePhase);
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, HUDIEMON_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].battle.iter().all(|i| i.iid != 2));
            assert_eq!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("Wormmon")
                    .stack(),
                vec!["T-ERIKA".to_string(), "BT23-040".to_string()]
            );
            assert!(c.players[seat].hand.iter().any(|v| v == "T-HUDIE"));
        }
    }
}
