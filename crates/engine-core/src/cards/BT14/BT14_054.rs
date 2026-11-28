//! BT14-054 SaberLeomon（サーベルレオモン） — Digimon / Green / Lv.6 / DP 12000 / play 12 / digivolve Green 4 from Lv.5
//! Traits: Ancient Animal · Form Mega · Attribute Data
//! [Effect]
//!   ＜Piercing＞
//!   [When Digivolving] By unsuspending this Digimon, suspend 1 of your opponent's Digimon.
//!   [End of Your Turn] This Digimon may attack an opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2422 — with no opponent Digimon to suspend, the cost may still be paid (§15-7-5: a
//!   benefit with no target does not block it). It does NOT say an already-active Digimon can pay:
//!   BT2-028 / BT2-032 rule that one does not "become active", so the cost is unexecutable and
//!   §15-7-2 stops the box (ruling 98). Q2423 — two copies'
//!   [End of Your Turn] boxes don't both attack (the 2nd activation fails while the 1st still attacks;
//!   pending §11 nuance, OK). Q2424 — the [End of Your Turn] attack can't attack while this Digimon is
//!   suspended or otherwise can't attack.
//!
//! - printed ＜Piercing＞ (`properties`).
//!
//! - effect[1] uses the shared optional Digimon-only attack, with normal source/target restrictions
//!   and effect-attack memory permission. Its one target question retains the right to decline.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_054::COST_GATE;
use crate::decision::prompt::catalog::bt14_054::SUSPEND_PICK;

/// `[When Digivolving]`: by unsuspending this Digimon, suspend 1 opponent Digimon.
const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // An already-active Digimon cannot "become active" (BT2-028 / BT2-032), so the cost cannot be
        // executed and §15-7-2 stops the box there. Q2422 answers a different question — that a
        // benefit with no target does not block the cost (§15-7-5).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::UnsuspendSelf),
        benefit: &EffectStage::Process(|ctx, _input| suspend_one_opponent(ctx)),
    }),
};

/// The §15-7 benefit: suspend 1 opponent Digimon (skipped when there is no target).
fn suspend_one_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

/// `[End of Your Turn]`: this Digimon may attack an opponent's Digimon (turn-end gate waived).
fn end_of_turn_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.can_effect_attack(&me, OptionalAttackScope::Digimon) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Digimon,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-054",
    name: "サーベルレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::ANCIENT_ANIMAL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    properties: &[Property::Piercing],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By unsuspending this Digimon, suspend 1 of your opponent's Digimon.",
                "【進化時】このデジモンをアクティブにすることで、相手のデジモン1体をレストさせる。",
                "【進化時】將此數碼寶貝置為活動狀態，並使對方1隻數碼寶貝休息。",
                "【进化时】可将此数码宝贝转换为活跃状态，并将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon may attack an opponent's Digimon.",
                "【自分のターン終了時】このデジモンで相手のデジモンにアタックできる。",
                "【我方回合結束時】可使用此數碼寶貝攻擊對方的數碼寶貝。",
                "【我方的回合结束时】可以用此数码宝贝攻击对方的数码宝贝。",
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
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn piercing_and_digivolve_line() {
        assert!(CARD.properties.contains(&Property::Piercing));
        assert_eq!(CARD.digivolve[0].cost, 4);
    }

    // [When Digivolving]: unsuspend self (cost, here it was already suspended) then suspend 1 opp.
    #[test]
    fn when_digivolving_unsuspends_self_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        // A suspended Lv.5 source to digivolve onto.
        g.players[0].battle.push(inst(1, &["T-S5"], true));
        g.players[0].hand = vec!["BT14-054".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "SaberLeomon unsuspended (cost)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp Digimon suspended"
        );
    }

    // [End of Your Turn]: SaberLeomon attacks an opponent's suspended Digimon (turn-end gate waived).
    // Ruling 98 (BT2-028 / BT2-032): an already-active Digimon does not "become active", so the
    // 「アクティブにすることで」 cost cannot be executed and §15-7-2 stops the box — the opponent
    // is not suspended, and the log says why.
    #[test]
    fn an_already_active_digimon_cannot_pay_the_unsuspend_cost() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        // The source is ALREADY unsuspended, so the digivolved Digimon is too.
        g.players[0].battle.push(inst(1, &["T-S5"], false));
        g.players[0].hand = vec!["BT14-054".into()];
        g.players[0].deck = vec!["T-S5".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert_ne!(
                e.decision().expect("d").prompt.label.as_ref(),
                Some(COST_GATE.text())
            );
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("the opponent")
                .suspended,
            "the benefit does not happen when the cost could not be executed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "an unavailable payment is not offered or attempted (§15-7-4): {:?}",
            e.events()
        );
    }

    #[test]
    fn end_of_turn_attacks_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-S5", "BT14-054"], false)); // 12000 attacker
        let mut def = inst(10, &["T-OPP"], true); // a suspended 5000 Digimon (legal §11-2-7-1 target)
        def.suspended = true;
        g.players[1].battle.push(def);
        g.players[1].security = vec!["T-OPP".into()];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon {
                    options,
                    min: 0,
                    max: 1,
                    ..
                } => {
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "12000 SaberLeomon deleted the 5000 opponent Digimon in the end-of-turn battle"
        );
    }

    #[test]
    fn end_of_turn_never_offers_player_and_can_decline_a_digimon() {
        for resting in [false, true] {
            let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 5;
            g.players[0]
                .battle
                .push(inst(1, &[SRC5.number, CARD.number], false));
            g.players[1].battle.push(inst(10, &[OPP.number], resting));
            g.players[1].security = vec![OPP.number.into(); 2];
            g.players[1].deck = vec![OPP.number.into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Pass);
            let mut saw_attack = false;
            for _ in 0..15 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon {
                        options,
                        min: 0,
                        max: 1,
                        ..
                    } => {
                        assert!(resting);
                        assert_eq!(options, vec![10], "only the Digimon target");
                        saw_attack = true;
                        e.answer_choice(Answer::Iids(vec![]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(saw_attack, resting);
            assert_eq!(e.game().players[1].security.len(), 2);
            assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
        }
    }
}
