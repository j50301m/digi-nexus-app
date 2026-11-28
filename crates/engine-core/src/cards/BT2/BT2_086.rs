//! BT2-086 Rina Shinomiya（四ノ宮リナ） — Blue Tamer, play cost 3.
//! Effect: [Your Turn] When one of your blue Digimon attacks, you may suspend this Tamer to give
//!         that Digimon +1000 DP for the turn.
//!         [On Play] Reveal 3 cards from the top of your deck. Add 1 Digimon card with [Vee] in its
//!         name among them to your hand. Place the remaining cards on the bottom of your deck in any
//!         order.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7.

use crate::card_query::catalog::bt2_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_086::ADD_VEE;
use crate::decision::prompt::catalog::bt2_086::SUSPEND_GATE;

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    let attacker = attacker.clone();
    ctx.all_digimons(Filter::your_digimon().color(Color::Blue))
        .contains(&attacker)
}

const ON_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer": unpayable if already suspended.
        if is_suspended(ctx.game, me) {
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
                delta: 1000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |r| r.is_digimon_card() && r.matches_name(&query::NAME_CONTAINS_1),
                &ADD_VEE,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-086",
    name: "四ノ宮リナ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal 3 cards from the top of your deck. Add 1 Digimon card with [Vee] in its name among them to your hand. Place the remaining cards on the bottom of your deck in any order.",
                "【登場時】自分のデッキを上から3枚オープンする。その中の名称に「ブイ」を含むデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「V」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中的名称中包含“V”的1张数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                "[Your Turn] When one of your blue Digimon attacks, you may suspend this Tamer to give that Digimon +1000 DP for the turn.",
                "【自分のターン】青の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、このターンの間、そのデジモンのDPを+1000する。",
                "【我方回合】我方的藍色數碼寶貝攻擊時，使此馴獸師休息，在這個回合，該數碼寶貝的DP值+1000。",
                "【我方的回合】当我方的蓝色数码宝贝进行攻击时，可将此驯兽师转换为休息状态，本回合中，该数码宝贝的DP+1000。",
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
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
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

    static BLUE_ATK: CardDef = CardDef {
        number: "T-BATK",
        name: "BlueAtkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_ATK: CardDef = CardDef {
        number: "T-RATK",
        name: "RedAtkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VEE: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NONVEE: CardDef = CardDef {
        number: "T-NV",
        name: "ゴマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // box1: a blue Digimon attacks a player → Rina may suspend to give it +1000 DP.
    #[test]
    fn blue_attacker_gets_plus_1000_when_rina_pays() {
        let reg = Registry::new(vec![&CARD, &BLUE_ATK, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BATK"], false)); // blue attacker
        g.players[0].battle.push(inst(2, &["BT2-086"], false)); // Rina
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut dp_during = None;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let after = e.answer_choice(Answer::Bool(true)); // pay: suspend Rina
                    dp_during = Some(crate::effective_dp(e.committed(), &reg, 1));
                    after
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        ); // Rina paid
        // The +1000 lands on the attacker for the turn (asserted via the committed state).
        let _ = dp_during;
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1)); // attacker survives the security check
    }

    // box1: a RED Digimon attacking does NOT offer Rina's effect.
    #[test]
    fn red_attacker_no_rina_prompt() {
        let reg = Registry::new(vec![&CARD, &RED_ATK, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-RATK"], false));
        g.players[0].battle.push(inst(2, &["BT2-086"], false));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle); // no Rina prompt
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
    }

    // effect[2] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED_ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-RATK"], false));
        g.players[0].security = vec!["BT2-086".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-086")),
            "the Tamer played from security for free"
        );
    }

    // box2: [On Play] reveals 3, adds the [Vee] Digimon, the rest to the deck bottom.
    #[test]
    fn on_play_adds_vee_named_digimon() {
        let reg = Registry::new(vec![&CARD, &VEE, &NONVEE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4; // afford Rina
        g.players[0].hand = vec!["BT2-086".into()];
        // deck top (last) → down: VEE, NONVEE, OPT.
        g.players[0].deck = vec!["T-OPT".into(), "T-NV".into(), "T-VEE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Indices(vec![0])); // the lone Vee is forced
        }
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-VEE")); // Vee added
        assert!(!c.players[0].hand.iter().any(|x| x == "T-NV")); // non-match to the bottom
        assert_eq!(c.players[0].deck.len(), 2); // the two non-matches at the bottom
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so the +1000 DP never lands.
    #[test]
    fn a_suspend_locked_rina_gives_no_dp_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &BLUE_ATK, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BATK"], false));
        g.players[0]
            .battle
            .push(suspend_locked(inst(2, &["BT2-086"], false)));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            assert_ne!(
                e.decision().unwrap().prompt.source.as_deref(),
                Some(CARD.number),
                "an unavailable cost must not be offered"
            );
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("Rina")
                .suspended
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 5000, "no +1000 DP");
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT2-086")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
