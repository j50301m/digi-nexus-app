//! BT17-029 Agumon（アグモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2
//!   / Rookie / Vaccine / [Dinosaur].
//! Effect: [When Attacking] By suspending 1 of your yellow Tamers, ＜Draw 1＞.
//! Inherited: [Your Turn] All of your opponent's security Digimon get -3000 DP.
//! Security: (none)
//!
//! References: §15-7, §4-13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_029::COST_GATE;

use crate::decision::prompt::catalog::bt17_029::SUSPEND_TAMER;

/// The controller's UNSUSPENDED yellow Tamers in play that can pay "by suspending" (not locked
/// by `Restriction::Suspend`). Shared with BT17-033/037 (same "1 of your yellow Tamers" cost).
pub fn unsuspended_yellow_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| !i.suspended() && !ctx.restricted(&i.iid(), Restriction::Suspend))
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
        })
        .map(|i| i.iid())
        .collect()
}

// [When Attacking]: by suspending 1 of your yellow Tamers, draw 1.
const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let cands = unsuspended_yellow_tamers(ctx);
            if cands.is_empty() {
                return Vec::new(); // §15-7-2 cost unpayable ⇒ no benefit
            }
            cands
        },
        prompt: &SUSPEND_TAMER,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-029",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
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
            "[When Attacking] By suspending 1 of your yellow Tamers, ＜Draw 1＞.",
            "【アタック時】黄の自分のテイマー1体をレストさせることで、≪1ドロー≫。",
            "【攻擊時】使我方1隻黃色馴獸師休息，並《1抽》。",
            "【攻击时】可将我方的1张黄色驯兽师转换为休息状态，并《抽1张卡》。",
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
    static RT: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 3000-DP Digimon used both as the attacker top and the Security Digimon.
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: an unsuspended yellow Tamer pays (suspends) and Agumon draws 1.
    #[test]
    fn when_attacking_suspends_yellow_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &YT, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-029"], false));
        g.players[0].battle.push(inst(2, &["T-YT"], false)); // yellow Tamer to suspend
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into()];
        // The attack target must be suspended (§ glossary: only suspended Digimon can be attacked).
        g.players[1].battle.push(inst(9, &["T-OPP"], true));
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } | DecisionKind::ChooseCards { .. } => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .suspended,
            "the yellow Tamer was suspended as the cost"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "drew 1");
    }

    // No yellow Tamer (only a RED one) → the cost is unpayable, no draw, no question.
    #[test]
    fn no_yellow_tamer_no_draw() {
        let reg = Registry::new(vec![&CARD, &RT, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-029"], false));
        g.players[0].battle.push(inst(2, &["T-RT"], false)); // RED tamer — not eligible
        g.players[0].deck = vec!["T-OPP".into()];
        // The attack target must be suspended so the attack genuinely fires (and the cost is then
        // genuinely unpayable — no yellow Tamer to suspend).
        g.players[1].battle.push(inst(9, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .suspended
        );
        assert!(
            c.players[0].hand.is_empty(),
            "no draw without a yellow Tamer"
        );
    }

    // Regression: "1 of your yellow Tamers" is the Tamer's CURRENT colour. A printed-red
    // Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer — it can pay the
    // cost and Agumon draws. (The printed read answered "red": unpayable, no draw.)
    #[test]
    fn a_tamer_that_is_yellow_only_by_effect_can_pay_the_cost() {
        let reg = Registry::new(vec![&CARD, &RT, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-029"], false));
        let mut tamer = inst(2, &["T-RT"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"], true));
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9),
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .suspended,
            "the Tamer is yellow NOW ⇒ it paid the cost"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "drew 1");
    }

    // inherited W4 [Your Turn]: the opponent's Security Digimon get -3000 DP (3000 → 0), so a
    // 3000-DP attacker that checks security wins the §13-1-8-3 Security-Digimon battle. The
    // attacker's TOP is a Digimon and BT17-029 is its digivolution card (so the W4 box is live).
    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Top = MID (3000 Digimon), under = BT17-029 → its inherited W4 is active on your turn.
        g.players[0]
            .battle
            .push(inst(1, &["BT17-029", "T-MID"], false));
        g.players[1].security = vec!["T-MID".into()]; // a 3000 Security Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // The 3000 attacker beats the debuffed (3000 - 3000 = 0) Security Digimon: it left security.
        assert!(
            !c.players[1].security.iter().any(|s| s.card == "T-MID"),
            "the debuffed Security Digimon lost the battle and left security"
        );
    }
}
