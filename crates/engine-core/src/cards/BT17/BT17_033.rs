//! BT17-033 GeoGreymon（ジオグレイモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / digivolve Yellow 2 from Lv.3
//!   / Champion / Vaccine / [Dinosaur].
//! Effect: [When Attacking] By suspending 1 of your yellow Tamers, this Digimon gets +3000 DP for
//!   the turn.
//! Inherited: [Your Turn] All of your opponent's security Digimon get -3000 DP.
//! Security: (none)
//!
//! - inherited W4 `[Your Turn]`: a `SecuritySide::Opponents` `SecurityMod` (ST19-03 shape) —
//!   identical to BT17-029's, owned here per whole-card ownership.
//!
//! References: §15-7.

use crate::cards::card_bt17_029::unsuspended_yellow_tamers;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_033::COST_GATE;

use crate::decision::prompt::catalog::bt17_033::SUSPEND_TAMER;

// [When Attacking]: by suspending 1 of your yellow Tamers, this Digimon gets +3000 DP this turn.
const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let cands = unsuspended_yellow_tamers(ctx);
            if cands.is_empty() {
                return Vec::new(); // §15-7-2 cost unpayable ⇒ no benefit
            }
            cands
        },
        prompt: &SUSPEND_TAMER,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-033",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] By suspending 1 of your yellow Tamers, this Digimon gets +3000 DP for the turn.",
            "【アタック時】黄の自分のテイマー1体をレストさせることで、ターン終了まで、このデジモンをDP+3000。",
            "【攻擊時】使我方1隻黃色馴獸師休息，在回合結束前，此數碼寶貝的DP值+3000。",
            "【攻击时】可将我方的1张黄色驯兽师转换为休息状态，直到回合结束为止，此数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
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

    static YT: CardDef = CardDef {
        number: "T-YT",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: suspends a yellow Tamer and gains +3000 DP (5000 → 8000) for the turn.
    #[test]
    fn when_attacking_suspends_yellow_tamer_for_plus_3000() {
        let reg = Registry::new(vec![&CARD, &YT, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-033"], false));
        g.players[0].battle.push(inst(2, &["T-YT"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], true)); // a suspended 6000 to attack
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9),
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } | DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The +3000 made the 5000 attacker an 8000, beating the 6000 → opponent Digimon trashed.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .suspended,
            "yellow Tamer suspended as cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the 6000 lost to the buffed 8000"
        );
    }

    // No yellow Tamer → no buff; the unbuffed 5000 loses to the 6000 (both trashed in battle is
    // not the point — we assert the cost was never paid and no +3000 landed).
    #[test]
    fn no_yellow_tamer_no_buff() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-033"], false));
        let dp_before = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // No Tamer to suspend → no decision, attack resolves directly (hits the player).
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            dp_before,
            "no +3000 without a yellow Tamer"
        );
    }
    #[test]
    fn declined_suspend_cost_keeps_tamer_active_and_loses_the_battle() {
        let reg = Registry::new(vec![&CARD, &YT, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &["BT17-033"], false), inst(2, &["T-YT"], false)];
        g.players[1].battle.push(inst(9, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9)
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("cost gate").kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 1);
        assert_eq!(c.players[0].battle[0].iid, 2);
        assert!(!c.players[0].battle[0].suspended);
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT17-033".to_string())
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 9));
    }
}
