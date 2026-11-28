//! BT15-015 SkullMeramon（デスメラモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / digivolve Red 2 from Lv.4 /
//!   Ultimate / Data / [Flame].
//! Effect: [Main][Once Per Turn] By paying 2 cost, this Digimon gains ＜Security A. +1＞ for the turn.
//!   Then, this Digimon may attack.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2497 — this effect does NOT let a suspended (or otherwise can't-attack) Digimon attack.
//!   Q2498 — even if paying the 2 cost moved the memory to the opponent's side, this Digimon can
//!   still attack via this effect. Q2499 — the ＜Security A. +1＞ gained for the turn is NOT negated
//!   even if memory crossed (the end-of-turn timing doesn't come while this effect is resolving).
//!
//! References: §11, §15-7, §16-16, §7-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_015::MAIN_GATE;

const MAIN_SECURITY_THEN_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: "by paying 2 cost" is optional — the gate is the run's first question.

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
                    keyword: Kw::SecurityAttack(1),
                    duration: Duration::ThisTurn,
                },
                // "Then, this Digimon may attack." — optional, turn-end-gate-waived (Q2498), keeps
                // unsuspended/sickness legality (Q2497).
                Op::EndOfTurnAttack {
                    attacker: me,
                    suspend: true,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-015",
    name: "デスメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】［ターンに1回］",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] By paying 2 cost, this Digimon gains ＜Security A. +1＞ for the turn. Then, this Digimon may attack.",
            "【メイン】［ターンに1回］2コスト支払うことで、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。その後、このデジモンでアタックできる。",
            "【主要】［每回合1次］耗費2消耗值，在回合結束前，此數碼寶貝獲得《S攻擊+1》。之後，可使用此數碼寶貝進行攻擊。",
            "【主要】[每回合1次]可支付2费用，直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。此后，可以用此数码宝贝进行攻击。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &MAIN_SECURITY_THEN_ATTACK_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A no-effect Tamer used as security: it does NOT battle the attacker (only revealed Digimon do),
    // so the attacker survives and we can observe the declaration suspend + the ＜Security A. +1＞ check.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-SECT",
        name: "SecTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Main] pay 2 → gain ＜Security A. +1＞ for the turn, then attack the player.
    #[test]
    fn pays_two_gains_security_attack_then_attacks() {
        let reg = Registry::new(vec![&CARD, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // SkullMeramon unsuspended, not summoning-sick (entered an earlier turn).
        let mut me = inst(1, &["BT15-015"], false);
        me.entered_turn = 1;
        g.players[0].battle.push(me);
        // Non-Digimon security (Tamers don't battle the attacker), so the attacker survives suspended.
        g.players[1].security = vec!["T-SECT".into(); 2];
        g.players[1].deck = vec!["T-SECT".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // EndOfTurnAttack offers a target mode pick — choose the player.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 3, "paid 2 cost (5 → 3)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "SkullMeramon attacked (suspended on declaration)"
        );
        // ＜Security A. +1＞ was applied: the player attack checked 2 security cards (base 1 + 1).
        assert_eq!(
            c.players[1].security.len(),
            0,
            "Security A. +1 → both security cards checked"
        );
    }

    // Q2497: a SUSPENDED SkullMeramon still gains ＜Security A. +1＞ + pays, but the attack is NOT
    // performed (it can't attack while suspended).
    #[test]
    fn suspended_cannot_attack_but_still_gains_security() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        let mut me = inst(1, &["BT15-015"], true); // suspended
        me.entered_turn = 1;
        g.players[0].battle.push(me);
        g.players[1].security = vec!["BT15-015".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "paid 2 cost even while suspended"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "still gained ＜Security A. +1＞ for the turn (Q2497 — only the attack is barred)"
        );
        // Suspended → no attack happened, so the opponent's security is untouched.
        assert_eq!(c.players[1].security.len(), 1, "no attack while suspended");
    }

    // §15-7-4: declining the gate pays no cost, grants nothing and leaves the [Once Per Turn]
    // unspent — the [Main] is still declarable afterwards.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        let mut me = inst(1, &["BT15-015"], false);
        me.entered_turn = 1;
        g.players[0].battle.push(me);
        g.players[1].security = vec!["T-SECT".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 5, "no cost was paid");
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "no ＜Security A. +1＞ was granted"
        );
        assert_eq!(c.players[1].security.len(), 2, "no attack happened");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Once Per Turn] is unspent"
        );
    }
}
