//! BT16-031 Gatomon（テイルモン） — Digimon / Yellow,Purple / Lv.4 / DP 4000 / play 4 /
//!   digivolve Purple,Red 3 from Lv.3 (cost 3) / Champion / Vaccine / [Holy Beast].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Salamon]: Cost 2
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, return 1 level 6 or lower 2-color
//!     Digimon card that's red or purple from your trash to the hand.
//! [Inherited]
//!   [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! [Security] (none)
//!
//! - digivolve: the printed Purple,Red cost-3 line is a 2-COLOUR requirement = TWO single-colour OR
//!   lines (§4-22 "from a Lv.3 [Purple] OR [Red]"). PLUS the [Special Digivolution Condition]
//!   [Salamon] name line, cost 2 (exact-name §2-3-1-2).
//! - ＜Barrier＞ = printed `Property::Barrier` icon (§16-25).
//! - effect[0]/[1] the SAME body on `[On Play]` + `[When Digivolving]` (§15-7 cost-then-benefit):
//!   the cost = "trash 1 card in your hand" (an OPTIONAL §15-7-4 cost — labeled yes/no gate first,
//!   skipped only on an empty hand; §15-7-5: a trash with no eligible card still gets the offer,
//!   the return half simply finds nothing); the benefit = return 1 Digimon card
//!   from the trash to the hand that is LEVEL ≤6, has EXACTLY 2 printed colours, AND includes Red or
//!   Purple, chosen from the trash the cost left behind (§15-8-3-7 / Q3663: the hand card trashed as
//!   the cost is itself a candidate). The trash card's colours/level are read off its printed
//!   `&CardDef` (off-field, no live instance).
//! - inherited W4 `[Your Turn]`: a `SecuritySide::Opponents` `SecurityMod` — on YOUR turn the
//!   opponent's Security Digimon get -3000 DP.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_031::COST_GATE;
use crate::decision::prompt::catalog::bt16_031::COST_TRASH;
use crate::decision::prompt::catalog::bt16_031::RETURN_PICK;

/// "level 6 or lower 2-color Digimon card that's red or purple": a Digimon card with level ≤6,
/// EXACTLY 2 printed colours, AND at least one of those is Red or Purple. Read off the printed
/// `&CardDef` (the trash card has no live instance).
fn qualifies(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && d.printed_colors().len() == 2
        && (d.printed_colors().contains(&Color::Red) || d.printed_colors().contains(&Color::Purple))
}

static COST_THEN_RETURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_TRASH,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7 / Q3663: the return is chosen from the trash the cost left behind, so the
            // card just trashed as the cost is itself a candidate.
            let matching: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(qualifies))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if matching.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(return_idx, _)) = ctx
                .pick_from_cards_prompt(options, 1, 1, &RETURN_PICK)?
                .first()
                .and_then(|&pos| matching.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![return_idx],
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-031",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Salamon]: Cost 2 (exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("プロットモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::Barrier],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] By trashing 1 card in your hand, return 1 level 6 or lower 2-color Digimon card that's red or purple from your trash to the hand.",
            "【登場時】【進化時】自分の手札を1枚破棄することで、自分のトラッシュから、赤/紫を含む2色のLv.6以下のデジモンカード1枚を手札に戻す。",
            "【登場時】【進化時】廢除我方手牌1張，並從我方廢卡區中，將其中1張含有紅色/紫色Lv.6以下2色的數碼寶貝卡放回手牌。",
            "【登场时】【进化时】可丢弃我方的1张手牌，并从我方的废弃区中，将1张包含红色/紫色的2色且等级不高于Lv.6的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &COST_THEN_RETURN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &COST_THEN_RETURN_STAGES,
            },
        ),
    ],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A valid return target: Lv.6, 2-colour (red+purple).
    static RP_2COLOR: CardDef = CardDef {
        number: "T-RP",
        name: "RedPurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Not eligible: a single-colour red Digimon (only 1 colour).
    static R_1COLOR: CardDef = CardDef {
        number: "T-R1",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Not eligible: 2-colour but neither red nor purple (blue+green).
    static BG_2COLOR: CardDef = CardDef {
        number: "T-BG",
        name: "BlueGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PITCH: CardDef = CardDef {
        number: "T-PITCH",
        name: "Pitchmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC6000: CardDef = CardDef {
        number: "T-S6",
        name: "Sec6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: pay the trash cost → return the eligible red/purple 2-colour Digimon; the 1-colour
    // and the non-red/purple 2-colour are NOT candidates.
    #[test]
    fn on_play_returns_red_purple_2color() {
        let reg = Registry::new(vec![&CARD, &RP_2COLOR, &R_1COLOR, &BG_2COLOR, &PITCH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-031".into(), "T-PITCH".into()];
        g.players[0].trash = vec!["T-RP".into(), "T-R1".into(), "T-BG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the optional cost
                DecisionKind::ChooseCards { options, .. } if options.len() == 1 => {
                    // The trash-cost pick (hand has only the pitch left after playing Gatomon).
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-RP".to_string()],
                        "only the red/purple 2-colour offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RP"),
            "returned the red/purple 2-colour Digimon"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PITCH"),
            "the pitch card was trashed as cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-R1"),
            "the 1-colour red stays (not eligible)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BG"),
            "the blue/green 2-colour stays (not eligible)"
        );
    }

    // §15-7-4: decline the optional trash cost → nothing happens (revert-proof for the gate).
    #[test]
    fn may_decline_the_trash_cost() {
        let reg = Registry::new(vec![&CARD, &RP_2COLOR, &PITCH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-031".into(), "T-PITCH".into()];
        g.players[0].trash = vec!["T-RP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional cost
                // Only reachable if the gate is gone (revert): the forced trash would fire.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PITCH"),
            "declined → the pitch card stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-RP"),
            "declined → no return from trash"
        );
    }

    // §15-7-5: the hand can pay, so the gate is offered even though nothing in the trash (or hand)
    // qualifies for the return — the cost really is trashed and the return half finds nothing.
    #[test]
    fn the_trash_gate_is_offered_with_no_eligible_return() {
        let reg = Registry::new(vec![&CARD, &R_1COLOR, &BG_2COLOR, &PITCH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-031".into(), "T-PITCH".into()];
        g.players[0].trash = vec!["T-R1".into(), "T-BG".into()]; // neither qualifies
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — a hand card can pay");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PITCH"),
            "the cost card really was trashed"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "nothing was returned to the hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // inherited W4: on your turn the opponent's Security Digimon get -3000 DP — the 4000 attacker
    // beats the debuffed (6000 → 3000) Security Digimon.
    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["BT16-031", "T-HOST"])]; // Gatomon buried, 4000 top
        g.players[1].security = vec!["T-S6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker survives — W4 debuffed the 6000 Security Digimon to 3000"
        );
    }

    // box1 [When Digivolving]: digivolving into Gatomon also offers the trash-cost return.
    #[test]
    fn when_digivolving_returns_red_purple_2color() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &RP_2COLOR, &PITCH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3; // digivolve cost 3
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // digivolve target
        g.players[0].hand = vec!["BT16-031".into(), "T-PITCH".into()];
        g.players[0].trash = vec!["T-RP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RP"),
            "returned the red/purple 2-colour Digimon"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PITCH"),
            "the pitch card was trashed as cost"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("プロットモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 2);
    }
}
