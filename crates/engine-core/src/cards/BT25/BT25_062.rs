//! BT25-062 Kokuwamon（コクワモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Machine]/[Iliad]/[TS].
//! Digivolve: Black Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a
//!     [Machine], [Cyborg] or [TS] trait Digimon card in the hand without paying the cost.
//! [Inherited Effect]
//!   [All Turns] This Digimon gets +1000 DP.
//! (ja) 【自分のメインフェイズ開始時】メモリーが4以下なら、このデジモンを手札の特徴「マシーン型」/
//!   「サイボーグ型」/「TS」を持つデジモンカードにコストを支払わず進化できる。
//!   [進化元効果]【お互いのターン】このデジモンをDP+1000。
//! Security: (none)
//! Q&A: Q6364 — "4 or less memory" = the gauge at 4 or further toward the OPPONENT's side from
//!   the controller's point of view (negative values included).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_062::DIGI_GATE;
use crate::decision::prompt::catalog::bt25_062::DIGI_PICK;

/// effect[0] `[Start of Your Main Phase]`: while at 4 or less memory (Q6364), this Digimon may
/// digivolve into a [Machine]/[Cyborg]/[TS] Digimon card in the hand for free. Q1740: free is not
/// "requirements waived" — that card's printed line still has to accept this Digimon.
fn start_of_main_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt25_062::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            crate::card_query::catalog::bt25_062::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt25_062::TRAIT_EXACT_2.matches(&d)
                || crate::card_query::catalog::bt25_062::TRAIT_EXACT_3.matches(&d)
        },
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGI_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().filter_map(|&i| hand.get(i).cloned()).collect();
        let Some(&hand_index) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGI_PICK)?
            .first()
            .and_then(|&j| cands.get(j))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt25_062::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-062",
    name: "コクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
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
            "[Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a [Machine], [Cyborg] or [TS] trait Digimon card in the hand without paying the cost.",
            "【自分のメインフェイズ開始時】メモリーが4以下なら、このデジモンを手札の特徴「マシーン型」/「サイボーグ型」/「TS」を持つデジモンカードにコストを支払わず進化できる。",
            "【我方主要階段開始時】若記憶體在4以下，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「機械型」/「生化型」/「TS」特徵的數碼寶貝卡。",
            "【我方的主要阶段开始时】若内存值不多于4，则可以不支付费用将此数码宝贝进化成手牌中拥有“机械型”/“改造型”/“TS”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| start_of_main_digivolve(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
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

    static MACHINE4: CardDef = CardDef {
        number: "T-MAC4",
        name: "Machine4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    /// Same trait gate, but its only line wants a RED Lv.3 — black Kokuwamon never meets it.
    static MACHINE_OFF: CardDef = CardDef {
        number: "T-MACX",
        name: "MachineXmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &MACHINE4, &PLAIN4, &FILL])
    }

    fn handover_game(memory_p0_view: i32) -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = memory_p0_view; // P0-VIEW axis: player 1 is acting, so negative = p1 side
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-062"]));
        g.players[0].hand = vec!["T-MAC4".into(), "T-PLN4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g
    }

    // Turn handover snaps memory to 3 (≤4, Q6364) → the trigger fires: the [Machine] hand card
    // is the only candidate, the digivolve is free and draws 1 (§8-1-3).
    #[test]
    fn start_of_main_free_digivolve_when_memory_low() {
        let reg = registry();
        let mut e = Engine::new(handover_game(-1), &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-MAC4".to_string()],
                        "only the [Machine] Digimon card is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "the digivolve was free");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["BT25-062".to_string(), "T-MAC4".to_string()],
            "digivolved into the hand card"
        );
        // hand: 2 start − 1 digivolved + 1 turn draw + 1 §8-1-3 draw = 3.
        assert_eq!(c.players[0].hand.len(), 3);
    }

    // Q1740: "without paying the cost" waives the payment, not the requirements. With both
    // [Machine] cards in hand only the one whose printed line takes a black Lv.3 is offered.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &MACHINE4, &MACHINE_OFF, &PLAIN4, &FILL]);
        let mut g = handover_game(-1);
        g.players[0].hand = vec!["T-MACX".into(), "T-MAC4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-MAC4".to_string()],
                        "the red-line [Machine] is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT25-062".to_string(), "T-MAC4".to_string()]),
            "the accepted [Machine] is the one that landed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MACX"),
            "the rejected [Machine] stayed in hand"
        );
    }

    // No hand card whose printed line accepts this Digimon → the gate is never offered.
    #[test]
    fn no_accepting_hand_card_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &MACHINE_OFF, &PLAIN4, &FILL]);
        let mut g = handover_game(-1);
        g.players[0].hand = vec!["T-MACX".into(), "T-PLN4".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Pass);
        assert_eq!(r, StepResult::Idle, "nothing to digivolve into → no gate");
        let c = e.committed();
        assert_eq!(c.memory, 3, "nothing was spent");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT25-062".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MACX"),
            "the card stayed in hand"
        );
    }

    // With more than 4 memory at Main start the box never fires (Q6364 gate).
    // `Action::Pass` always snaps memory to 3 (<=4, would fire), so the >4 start is built the
    // real-game way: p1 plays a cost-9 card from +1, crossing to p0's side at 8 (auto handover).
    #[test]
    fn no_trigger_above_4_memory() {
        static BIG9: CardDef = CardDef {
            number: "T-BIG9",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MACHINE4, &PLAIN4, &FILL, &BIG9]);
        let mut g = handover_game(-1); // p1-view +1
        g.players[1].hand = vec!["T-BIG9".into()];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle,
            "no gate pause"
        );
        let c = e.committed();
        assert_eq!(c.memory, 8, "memory ≥3 at turn start is kept (§6-1)");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "no digivolve happened"
        );
    }

    // The inherited [All Turns] +1000 DP feeds the stack it sits under.
    #[test]
    fn inherited_grants_1000_dp() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-062", "T-MAC4"]));
        let e = Engine::new(g, &reg);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            5000 + 1000,
            "the inherited box adds +1000 to the host's DP"
        );
    }
}
