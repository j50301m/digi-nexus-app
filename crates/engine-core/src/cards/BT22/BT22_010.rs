//! BT22-010 Meramon（メラモン） — Digimon / Red·Purple / Lv.4 / DP 5000 / play 5 / Champion / Data / [Flame]/[CS].
//! Digivolve: Red/Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines, NEVER `colors:&[Red,Purple]`).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Flame]/[CS] trait: Cost 2.
//! [Effect]
//!   [Main] [Once Per Turn] By paying 2 cost, this Digimon gains ＜Raid＞ and ＜Piercing＞ for the turn.
//!     Then, this Digimon may attack.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q4866 — you can't pay just 1 cost; the "by" condition needs the full 2 cost.
//!   Q4867 — without paying the 2 cost, the part after "then" won't let this Digimon attack.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_010::MAIN_GATE;

const MAIN_RAID_PIERCING_THEN_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the 2 cost is the player's choice — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 2 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![me.clone()],
                    keyword: Kw::Raid,
                    duration: Duration::ThisTurn,
                },
                Op::GrantKeyword {
                    targets: vec![me.clone()],
                    keyword: Kw::Piercing,
                    duration: Duration::ThisTurn,
                },
                // "Then, this Digimon may attack." (Q4867 — rides the paid cost).
                Op::EndOfTurnAttack {
                    attacker: me,
                    suspend: true,
                },
            ]))
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "BT22-010",
    name: "メラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["火炎型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::CS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】[ターンに1回]",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] By paying 2 cost, this Digimon gains ＜Raid＞ and ＜Piercing＞ for the turn. Then, this Digimon may attack.",
            "【メイン】[ターンに1回]2コスト支払うことで、ターン終了まで、このデジモンは≪突進≫と≪貫通≫を得る。その後、このデジモンでアタックできる。",
            "【主要】［每回合1次］耗費消耗值2，在回合結束前，此數碼寶貝獲得《突進》和《貫通》。之後，可以使用此數碼寶貝進行攻擊。",
            "【主要】[每回合1次]可支付2费用，直到回合结束为止，此数码宝贝获得《突进》和《贯通》效果。此后，可以用此数码宝贝进行攻击。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &MAIN_RAID_PIERCING_THEN_ATTACK_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A no-effect Tamer used as security (Tamers don't battle the attacker) so the attacker survives.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-SECT",
        name: "SecTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_suspended(susp)
            .with_entered_turn(1)
    }

    // [Main]: pay 2 → gain ＜Raid＞ + ＜Piercing＞ for the turn, then attack the player.
    #[test]
    fn pays_two_gains_raid_piercing_then_attacks() {
        let reg = Registry::new(vec![&CARD, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-010"], false));
        g.players[1].security = vec!["T-SECT".into()];
        g.players[1].deck = vec!["T-SECT".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // attack the player
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 3, "paid 2 cost (5 → 3)");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid)
                && crate::has_keyword(c, &reg, 1, Property::Piercing),
            "gained ＜Raid＞ and ＜Piercing＞ for the turn"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Meramon attacked (suspended on declaration)"
        );
    }

    // §15-7-4: declining the gate pays no memory, grants nothing and starts no attack.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-010"], false));
        g.players[1].security = vec!["T-SECT".into()];
        g.players[1].deck = vec!["T-SECT".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 5, "no cost was paid");
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Raid),
            "no ＜Raid＞ was granted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "no attack was declared"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "§15-14-1: declining spent no [Once Per Turn] use"
        );
    }

    // Inherited [Your Turn] +2000 DP while buried under a carrier (on the controller's turn).
    #[test]
    fn inherited_plus_2000_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-010", "T-CAR"], false)); // carrier with Meramon buried
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000 + 2000,
            "inherited +2000 on your turn"
        );
        g.turn = 1; // opponent's turn → [Your Turn] boost off
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "no boost on the opponent's turn"
        );
    }
}
