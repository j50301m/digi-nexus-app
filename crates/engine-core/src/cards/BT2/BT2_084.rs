//! BT2-084 Sora Takenouchi（武之内空） — Red Tamer, play cost 3.
//! Effect: [Your Turn] When one of your red Digimon attacks a player, you may suspend this Tamer
//!         to give that Digimon +2000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_084::SUSPEND_GATE;

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking {
        iid: attacker,
        target: AttackTarget::Player,
        ..
    } = &ctx.event
    else {
        return false;
    };
    let attacker = attacker.clone();
    top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| d.has_color(Color::Red))
}

const ON_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended Tamer (or one that can't suspend) can't pay.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: attacker,
                delta: 2000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT2-084",
    name: "武之内空",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your red Digimon attacks a player, you may suspend this Tamer to give that Digimon +2000 DP for the turn.",
                "【自分のターン】赤の自分のデジモンがプレイヤーにアタックしたとき、このテイマーをレストさせることで、このターンの間、そのデジモンのDPを+2000する。",
                "【我方回合】我方的紅色數碼寶貝攻擊玩家時，使此馴獸師休息，在這個回合，該數碼寶貝的DP值+2000。",
                "【我方的回合】当我方的红色数码宝贝攻击对方玩家时，可将此驯兽师转换为休息状态，本回合中该数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_YOU_ATTACK_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_ATK: CardDef = CardDef {
        number: "T-RATK",
        name: "Redatkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_ATK: CardDef = CardDef {
        number: "T-BATK",
        name: "Blueatkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &RED_ATK, &BLUE_ATK, &FILLER])
    }

    // A red Digimon attacks the player → Sora offers "suspend to give +2000"; yes suspends Sora
    // and buffs the attacker for the turn.
    #[test]
    fn red_attacker_gets_plus_2000_when_attacking_player() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-RATK"], false), inst(9, &["BT2-084"], false)];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .cloned();
            if crate::card_test_choices::has_offered_selection(&e)
                && (label.as_ref() == Some(&SUSPEND_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&SUSPEND_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the labeled suspend gate was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "Sora paid the suspend cost"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000, "4000 + 2000");
    }

    // Regression: "one of your red Digimon" is the attacker's CURRENT colour. A
    // printed-blue attacker an effect made red (§2-2 gained colour, Q1728) IS a red Digimon —
    // Sora offers the gate. (The printed read answered "blue" and stayed silent.)
    #[test]
    fn attacker_that_is_red_only_by_effect_triggers_sora() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        let mut atk = inst(1, &["T-BATK"], false); // printed BLUE
        atk.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![atk, inst(9, &["BT2-084"], false)];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)],
            |d| {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE)
                {
                    saw_gate = true;
                }
            },
        );
        assert!(
            saw_gate,
            "the attacker is red NOW, so Sora's gate was offered"
        );
        let c = e.committed();
        assert!(c_suspended(c), "Sora paid the suspend cost");
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000, "4000 + 2000");
    }

    // A BLUE Digimon attacking the player does NOT trigger Sora (not a red Digimon).
    #[test]
    fn blue_attacker_does_not_trigger() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-BATK"], false), inst(9, &["BT2-084"], false)];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(gates, 0, "a blue attacker never offers Sora's gate");
        assert!(!c_suspended(e.committed()), "Sora untouched");
    }

    // effect[1] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-BATK"], false));
        g.players[0].security = vec!["BT2-084".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-084")),
            "the Tamer played from security for free"
        );
    }

    fn c_suspended(c: &Game) -> bool {
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .is_some_and(|i| i.suspended)
    }
}
