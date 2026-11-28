//! BT25-084 Titamon（タイタモン） — Digimon / Purple·Red·Green / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Shaman]/[Titan]/[TS].
//! Digivolve: Purple·Red·Green Lv.5: Cost 5 (§4-24 tri-colour = THREE single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Titamon] w/o 3 colors: Cost 2.
//!   [Digivolve] Lv.5 w/[TS] trait: Cost 4.
//! [Effect]
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 card in your
//!     hand, delete all of your opponent's highest DP Digimon. After, if played or digivolved by
//!     an effect, trash their top security card.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 2
//!     cards in your hand, it doesn't leave.
//!   [All Turns] When your hand is trashed from, delete 1 of your opponent's lowest DP Digimon.
//! (ja) 【登場時】【進化時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、最もDPの高い
//!   相手のデジモン全てを消滅させる。さらに、効果で登場/進化していたなら、相手のセキュリティを
//!   上から1枚破棄する。【お互いのターン】[ターン1回]このデジモンがバトルエリアを離れるとき、
//!   自分の手札2枚を破棄することで、離れない。【お互いのターン】自分の手札が破棄されたとき、
//!   最もDPの低い相手のデジモン1体を消滅させる。
//!
//! References: Q1728, Q1729, Q6397, Q6398, Q6399, Q6400, Q6401, §15-14-1, §15-7-4, §15-7-5, §4-27.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_084::COST_GATE;
use crate::decision::prompt::catalog::bt25_084::LOW_DELETE_PICK;
use crate::decision::prompt::catalog::bt25_084::STAY_GATE;
use crate::decision::prompt::catalog::bt25_084::STAY_PICK;
use crate::decision::prompt::catalog::bt25_084::TRASH_PICK;

/// Box 1: by trashing 1 hand card, delete ALL of the opponent's highest-DP Digimon; after, if
/// this instance was played or digivolved by an effect (persisted markers), trash their top
/// security card.
static TRASH_DELETE_ALL_HIGHEST_THEN_RIDER_CAPTURE: Capture<(), bool> = Capture::new(
    |ctx, _| {
        if let Event::Attacking { iid, .. } = ctx.event.clone()
            && ctx.self_iid.clone() != Some(iid)
        {
            return Ok(None);
        }

        if ctx.game.own_hand().is_empty() {
            return Ok(None); // §15-7-2 fail-closed
        }
        // "if played or digivolved by an effect" — the A4 persisted markers, read live so the rider
        // also holds when the box fires at [When Attacking] (Q6397 family).
        let by_effect = ctx
            .self_iid
            .clone()
            .and_then(|iid| ctx.game.instance(&iid))
            .is_some_and(|i| i.entered_by_effect() || i.digivolved_by_effect());
        // §15-7-5 (ruling 99): an empty opposing board and an empty security stack are the benefit's
        // own business — the cost is payable, so the offer stands.
        Ok(Some(by_effect))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let by_effect = *input.captured();
            let p = ctx.controller;
            let opp = 1 - p;
            let mut ops: Vec<Op> = Vec::new();
            // "delete ALL of your opponent's highest DP Digimon" — every tied max, no pick.
            // §15-8-3-7: the pool and the DP yardstick are read on the post-cost board.
            let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
            let max = CardNumber::highest(opp_digimon.iter().map(|i| ctx.dp(i)));
            if max.exists() {
                ops.extend(
                    Simultaneous::Delete {
                        targets: opp_digimon
                            .iter()
                            .filter(|&i| ctx.dp(i) == max)
                            .cloned()
                            .collect(),
                    }
                    .into_ops(),
                );
            }
            if by_effect {
                // Mandatory once the cost is paid (Q6397); an empty security stack is a no-op.
                ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
);

/// Box 2 (`[All Turns][OPT]` would-leave self-prevent): by trashing 2 hand cards, this Digimon
/// doesn't leave.
static WOULD_LEAVE_STAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // "when THIS Digimon would leave" — self only
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&STAY_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(2),
            auto_single: false,
            prompt: &STAY_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// Box 3 (`[All Turns]`, no OPT): when YOUR hand is trashed from, delete 1 opp lowest-DP Digimon.
fn hand_trashed_delete_lowest(ctx: &Ctx) -> RunResult {
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "YOUR hand"
    }
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(opp_digimon.iter().map(|i| ctx.dp(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = opp_digimon
        .into_iter()
        .filter(|i| ctx.dp(i) == min)
        .collect();
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &LOW_DELETE_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-084",
    name: "タイタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // §4-24 tri-colour printed line: three single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[TS] trait: Cost 4.
        DigivolveReq {
            level: Some(5),
            traits: &["TS"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] [Titamon] w/o 3 colors: Cost 2 — a non-tri-colour Titamon.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("タイタモン"),
        from_name_contains: None,
        from_pred: Some(|d| d.color_count() != 3),
        cost: 2,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, delete all of your opponent's highest DP Digimon. After, if played or digivolved by an effect, trash their top security card.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、最もDPの高い相手のデジモン全てを消滅させる。さらに、効果で登場/進化していたなら、相手のセキュリティを上から1枚破棄する。",
                "【登場時】【進化時】【攻擊時】［每回合1次］廢除我方手牌1張，並消滅對方全數DP值最高的數碼寶貝。而且，若以此效果登場/進化，從對方安全區最上面廢除1張卡片。",
                "【登场时】【进化时】【攻击时】[每回合1次]可丢弃我方的1张手牌，并消灭对方所有DP最高的数码宝贝。接着，若是通过效果登场/进化，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 2 cards in your hand, it doesn't leave.",
                "【お互いのターン】[ターン1回]このデジモンがバトルエリアを離れるとき、自分の手札2枚を破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，廢除我方手牌2張，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可丢弃我方的2张手牌，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your hand is trashed from, delete 1 of your opponent's lowest DP Digimon.",
                "【お互いのターン】自分の手札が破棄されたとき、最もDPの低い相手のデジモン1体を消滅させる。",
                "【雙方回合】我方手牌被廢除時，消滅對方1隻DP值最低的數碼寶貝。",
                "【双方的回合】当我方的手牌被丢弃时，消灭对方1只DP最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        // [On Play][When Digivolving][When Attacking][Once Per Turn] — the N5 triple (one key).
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_DELETE_ALL_HIGHEST_THEN_RIDER_CAPTURE.stage(),
            },
        ),
        // [All Turns][Once Per Turn] would-leave self-prevent.
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_STAY_STAGES,
            },
        ),
        // [All Turns] hand-trashed reactor — NO once-per-turn.
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_trashed_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_HI_A: CardDef = CardDef {
        number: "T-HI-A",
        name: "HighAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_HI_B: CardDef = CardDef {
        number: "T-HI-B",
        name: "HighBmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A driver: `[Main]` delete instance 1 (opens the would-leave window on Titamon).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &OPP_HI_A, &OPP_HI_B, &OPP_LOW, &OPP_MID, &PLAIN, &DELETER,
        ])
    }

    fn drive(e: &mut Engine, mut r: StepResult, take: usize) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    e.answer_choice(Answer::Indices((0..take).collect()))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().expect("opt")]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // Box 1 on a NORMAL play: every tied-highest opp Digimon dies; box 3 then chains off the
    // cost trash and deletes the (recomputed) lowest; NO security trash (not by effect).
    #[test]
    fn play_deletes_all_tied_highest_and_chains_box3() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-084".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(20, &["T-HI-A"]));
        g.players[1].battle.push(inst(21, &["T-HI-B"])); // tied 8000 — BOTH must die
        g.players[1].battle.push(inst(22, &["T-LOW"]));
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(drive(&mut e, r, 1), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20 || i.iid == 21),
            "both tied-highest deleted (mass max — no pick)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 22),
            "box 3 chained off the cost trash and deleted the lowest"
        );
        assert_eq!(c.players[1].security.len(), 1, "no rider on a normal play");
    }

    // The rider persists to [When Attacking]: a DIGIVOLVED-BY-EFFECT instance trashes the
    // opponent's top security card after the cost (A4 marker, Q6397).
    #[test]
    fn attack_rider_reads_digivolved_by_effect_marker() {
        let reg = registry();
        let mut g = base();
        let mut t = inst(1, &["T-PLAIN", "BT25-084"]);
        t.digivolved_by_effect = true; // digivolved by an effect earlier
        g.players[0].battle.push(t);
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].battle.push(inst(20, &["T-MID"]));
        g.players[1].security = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r, 1), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the highest died"
        );
        // security: 2 − 1 (the rider) − 1 (the attack's own §13 check) = 0.
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the rider trashed the top security card"
        );
    }

    // §15-7-4/-5 (ruling 99): a payable hand card but NOTHING to delete (no opponent Digimon) and
    // no rider (a normal play) — the gate is still offered, and answering yes really pays.
    #[test]
    fn the_cost_gate_is_offered_without_opponent_digimon() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-084".into(), "T-PLAIN".into()];
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to delete");
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string()],
            "the cost really was paid"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no rider on a normal play — the security stack is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Box 2 + Q6401: trashing 2 as ONE batch prevents the leave and fires box 3 exactly ONCE.
    #[test]
    fn would_leave_prevent_fires_box3_once_for_the_batch() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-084"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(20, &["T-LOW"]));
        g.players[1].battle.push(inst(21, &["T-MID"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive(&mut e, r, 2), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Titamon stayed (the leave was prevented)"
        );
        assert_eq!(c.players[0].hand.len(), 1, "paid 2 hand cards");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "box 3 deleted the lowest (T-LOW)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "ONE batch of 2 = ONE box-3 fire (Q6401): the second Digimon survives"
        );
    }

    // Q6398: with fewer than 2 cards in hand the prevent is unavailable — Titamon leaves.
    #[test]
    fn hand_below_two_cannot_prevent_the_leave() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-084"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-PLAIN".into()]; // only 1 — can't part-pay
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(r, StepResult::Idle, "no prevent gate offered");
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Titamon was deleted"
        );
    }

    // Static shape: the "[Titamon] w/o 3 colors" special line.
    #[test]
    fn conditional_line_rejects_the_tri_colour_titamon() {
        let cond = CARD.conditional_digivolve_from.first().expect("line");
        assert_eq!(cond.from_name, Some("タイタモン"));
        assert_eq!(cond.cost, 2);
        let pred = cond.from_pred.expect("pred");
        assert!(
            !pred(&LiveCard::loose(&CARD)),
            "this tri-colour Titamon is NOT a legal source (3色以外)"
        );
        static MONO_TITAMON: CardDef = CardDef {
            number: "T-TITA1",
            name: "タイタモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        assert!(
            pred(&LiveCard::loose(&MONO_TITAMON)),
            "a mono-colour Titamon qualifies"
        );
    }

    // "3色以外" is a question about the source AS IT STANDS. A mono-colour Titamon that
    // two colour grants turned into a three-colour Digimon (Q1728/Q1729 — "the Digimon is NOW
    // treated as having three colors") stops being a legal source for the cost-2 line. The source
    // matches no PRINTED line either (its colours are Blue/White/Yellow, never Purple/Red/Green,
    // and it has no [TS] trait), so the digivolution is refused outright.
    //
    // Revert proof: put the printed read back —
    //   `from_pred: Some(|d| d.printed_colors().len() != 3)` — and this test goes red (the source
    //   prints ONE colour, so the line is offered and the digivolution completes for 2 memory).
    #[test]
    fn conditional_line_refuses_a_source_effects_made_tri_colour() {
        static GRANTED3: CardDef = CardDef {
            number: "T-G3TITA",
            name: "タイタモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static FILL: CardDef = CardDef {
            number: "T-G3FILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GRANTED3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        let mut src = Instance::new(1, vec!["T-G3TITA".to_string()]);
        for c in [Color::White, Color::Yellow] {
            src.buffs_mut().push(Buff::rule(
                BuffKind::AddColor(c),
                crate::DurationData::Permanent,
            ));
        }
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT25-084".into()];
        g.players[0].deck = vec!["T-G3FILL".into(); 6];
        assert_eq!(
            crate::effective_colors(&g, &reg, 1).len(),
            3,
            "the board says three colours"
        );
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let c = e.committed();
        assert_eq!(r, StepResult::Idle, "no decision was ever raised");
        assert_eq!(c.memory, 10, "no line qualified, so nothing was paid");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT25-084".to_string()),
            "the digivolution was refused"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-G3TITA"),
            "the source is untouched"
        );
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source deliberately FAILS every printed
    // requirement, so the line that got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "タイタモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["BT25-084".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // Box 1 asks its cost gate (the §8-1-3 draw left a card to trash) — decline it.
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "the cost-2 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT25-084"),
            "digivolved onto the source"
        );
    }
}
