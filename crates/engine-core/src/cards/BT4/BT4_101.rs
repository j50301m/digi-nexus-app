//! BT4-101 I'll Drag You Into the Depths!（水底に引きずり込め！！） — Blue Option, play cost 1.
//! Effect: [Main] All of your Digimon gain "[Your Turn] When attacking an opponent's Digimon with
//!         no digivolution cards, delete that Digimon" for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.

use crate::cards::prelude::*;

fn granted_attack_eligible(ctx: &Ctx) -> bool {
    let Event::Attacking {
        target: AttackTarget::Digimon(target),
        ..
    } = ctx.event.clone()
    else {
        return false;
    };
    ctx.game.turn() == ctx.controller
        && crate::find_instance(ctx.game, &target).is_some_and(|(owner, _)| owner != ctx.controller)
        && digivolution_card_count(ctx.game, target) == 0
}

fn granted_attack_delete(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Digimon(target),
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-101",
    name: "水底に引きずり込め！！",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] All of your Digimon gain \"[Your Turn] When attacking an opponent's Digimon with no digivolution cards, delete that Digimon\" for the turn.",
                "【メイン】このターンの間、自分のデジモン全ては、「【自分のターン】進化元を持たない相手のデジモンにアタックしたとき、そのデジモンを消滅させる。」の効果を得る。",
                "【主要】此回合內，我方全體數碼寶貝獲得「【我方回合】攻擊對方未持有進化元的數碼寶貝時，消滅該數碼寶貝。」的效果。",
                "【主要】本回合中，我方的所有数码宝贝获得“【我方的回合】当攻击对方没有进化源的数码宝贝时，消灭此数码宝贝。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When attacking an opponent's Digimon with no digivolution cards, delete that Digimon",
                "【自分のターン】進化元を持たない相手のデジモンにアタックしたとき、そのデジモンを消滅させる。",
                "【我方回合】攻擊對方未持有進化元的數碼寶貝時，消滅該數碼寶貝。",
                "【我方的回合】当攻击对方没有进化源的数码宝贝时，消灭此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::AddTimedAura {
                    suspended: None,
                    recipient: None,
                    controller: ctx.controller,
                    dp: 0,
                    keyword: None,
                    requires_keyword: None,
                    attack_unsuspended_scope: None,
                    restriction: None,
                    immunity: None,
                    max_digivolution_cards: None,
                    min_level: None,
                    max_level: None,
                    required_trait: None,
                    effect: Some(("BT4-101".into(), 2)),
                    side: AuraSide::Own,
                    duration: Duration::ThisTurn,
                }]))
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(granted_attack_eligible)),
                run: |ctx| granted_attack_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BSRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Blue Source",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000), // higher DP — would beat the attacker in battle (Q1261)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] grants the effect; attacking an opponent Digimon with NO digivolution cards deletes it
    // BEFORE the battle (so the lower-DP attacker is never deleted — Q1261).
    #[test]
    fn deletes_no_digivolution_target_before_battle() {
        let reg = Registry::new(vec![&CARD, &BSRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT4-101".into()];
        g.players[0].battle.push(inst(1, &["T-BSRC"], false)); // unsuspended attacker
        // §11-2-7-1: a Digimon attack target must be SUSPENDED.
        g.players[1].battle.push(inst(20, &["T-FOE"], true)); // 9000, no digivolution cards
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        // Attack the lone opponent Digimon — the granted [When Attacking] deletes it pre-battle.
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the no-digivolution-card target was deleted by the effect"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 5000 attacker survived (deleted by effect, not battle — Q1261)"
        );
    }

    // effect[1] [Security]: adds this card to its owner's hand off a security check.
    #[test]
    fn security_returns_this_card_to_hand() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec!["BT4-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT4-101"),
            "the card was added to its owner's hand"
        );
        assert!(!c.players[0].security.iter().any(|x| x == "BT4-101"));
    }

    // A target WITH a digivolution card is NOT deleted by the effect (Q1264) — the battle resolves.
    #[test]
    fn target_with_digivolution_card_not_deleted() {
        let reg = Registry::new(vec![&CARD, &BSRC, &EGG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT4-101".into()];
        g.players[0].battle.push(inst(1, &["T-BSRC"], false));
        // Opponent Digimon WITH a digivolution card (EGG under FOE), suspended so it can be attacked.
        g.players[1]
            .battle
            .push(inst(20, &["T-EGG", "T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "a target with a digivolution card is not deleted by this effect (Q1264)"
        );
    }
    #[test]
    fn patamon_cannot_create_a_depths_trigger_after_declaration() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_st2_06::CARD,
            &crate::cards::card_bt1_042::CARD,
            &crate::cards::card_bt16_016::CARD,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0]
            .battle
            .push(inst(1, &["BT16-016", "ST2-06"], false));
        g.players[1]
            .battle
            .push(inst(20, &["ST2-06", "BT1-042"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let mut step = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let wire = serde_json::to_string(&e.snapshot()).unwrap();
            e = Engine::restore(serde_json::from_str(&wire).unwrap(), &reg);
            let answer = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![20]),
                other => panic!("unexpected decision {other:?}"),
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        let foe = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .unwrap();
        assert_eq!(
            foe.stack().len(),
            1,
            "Patamon discarded the last digivolution card"
        );
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker loses the battle to the surviving 10000 target"
        );
    }
}
