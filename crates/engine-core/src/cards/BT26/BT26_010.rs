//! BT26-010 Roleplaymon（ロープレモン） — Red Digimon, Lv.3, DP 4000, play cost 4.
//! Stnd./Appmon / Game / Role-playing / Seven Code.
//! Digivolve: Red Lv.2: Cost 0. Special: Lv.2 w/[Appmon] trait: Cost 0.
//! ＜Detach ([Seven Code] trait)＞ (When this Digimon would leave the battle area other than by
//! your effects, by trashing 1 of its specified link cards, it doesn't leave.)
//! [When Attacking] By trashing 1 [Game], [Open] or [Seven Code] trait card from your hand, ＜Draw 2＞.
//! [Link DP] DP+3000. ＜Link＞ [Appmon] trait: Cost 3.
//! [Link Effect] ＜Progress＞ ＜Piercing＞. Inherited / Security: none.
//! Q6964: trashing this link card before battle deletion removes its Piercing before it can activate.

use crate::card_query::catalog::bt26_010 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_010::{ATTACK_COST, ATTACK_PICK};

static ATTACK: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ATTACK_COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, card| {
            query::GAME.matches(&card)
                || query::OPEN.matches(&card)
                || query::SEVEN_CODE.matches(&card)
        },
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &ATTACK_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-010",
    name: "ロープレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::AppStandard,
    attribute: Attribute::Game,
    traits: &[crate::TypeTrait::ROLE_PLAYING, crate::TypeTrait::SEVEN_CODE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["アプモン"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Detach {
        trait_: &query::DETACH_TRAIT,
    }],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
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
            "[When Attacking] By trashing 1 [Game], [Open] or [Seven Code] trait card from your hand, ＜Draw 2＞.",
            "【アタック時】自分の手札から、特徴「ゲーム」/「開放」/「セブンコード」を持つカード1枚を破棄することで、≪2ドロー≫。",
            "【攻擊時】從我方手牌中，廢除1張擁有「遊戲」/「開放」/「七代碼」特徵的卡片，《2抽》。",
            "【攻击时】可从我方的手牌中，丢弃1张拥有“游戏”/“解放”/“七代码”特征的卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ATTACK,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Progress),
                Modifier::Keyword(Property::Piercing),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_pays_one_matching_hand_card_before_drawing_two() {
        let reg = Registry::new(crate::cards::all_cards().to_vec());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        g.players[0].hand = vec!["ST1-03".into(), CARD.number.into()];
        g.players[0].deck = vec!["ST1-03".into(); 5];
        g.players[1].security = vec!["ST1-03".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );

        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => assert_eq!(options, &[CARD.number]),
            other => panic!("expected the hand cost, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand.len(), 3);
        assert_eq!(e.committed().players[0].deck.len(), 3);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c.number() == CARD.number)
        );
    }

    #[test]
    fn printed_link_action_pays_three_and_requires_an_appmon() {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("BT25-007").unwrap(),
            crate::cards::card("ST1-03").unwrap(),
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT25-007".into()]));
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["ST1-03".into()]));
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(legal.contains(&Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1
        }));
        assert!(!legal.contains(&Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2
        }));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2);
        assert_eq!(e.committed().players[0].battle[0].links().len(), 1);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 5000);
    }

    #[test]
    fn link_box_grants_both_keywords_only_while_linked() {
        let reg = Registry::new(crate::cards::all_cards().to_vec());
        let mut g = Game::new();
        let mut host = Instance::new(1, vec!["BT25-007".into()]);
        host.links_mut().push(CARD.number.into());
        g.players[0].battle.push(host);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000);
        for property in [Property::Progress, Property::Piercing] {
            assert!(crate::has_keyword(&g, &reg, 1, property));
        }
        g.players[0].battle[0].links_mut().clear();
        g.players[0].battle[0].stack_mut().push(CARD.number.into());
        for property in [Property::Progress, Property::Piercing] {
            assert!(!crate::has_keyword(&g, &reg, 1, property));
        }
    }
    static SMALL_ENEMY: CardDef = CardDef {
        number: "T538-010-SMALL",
        name: "Small foe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static EQUAL_ENEMY: CardDef = CardDef {
        number: "T538-010-EQUAL",
        name: "Equal foe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static COUNTER_DELETE: CardDef = CardDef {
        number: "T538-010-COUNTER-DELETE",
        name: "Counter deletion partner",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn baseline_link_game(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![SMALL_ENEMY.number.into(); 12];
            p.security = vec![SecCard::down(SMALL_ENEMY.number.into()); 5];
        }
        g
    }
    fn link_settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        pay_detach: bool,
    ) {
        use crate::state_selection_test_support::answer;
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual link combat");
            let a = if matches!(
                d.kind.selection_kind(),
                DecisionKind::ChoosePendingEffect { .. }
            ) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !pay_detach && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn q6964_real_link_then_equal_battle_detaches_before_piercing_but_a_won_battle_pierces() {
        use crate::state_selection_test_support::input;
        let r = Registry::new(vec![&CARD, &SMALL_ENEMY, &EQUAL_ENEMY]);
        for seat in 0..2 {
            for equal in [false, true] {
                let enemy = if equal { &EQUAL_ENEMY } else { &SMALL_ENEMY };
                let mut g = baseline_link_game(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![enemy.number.into()]).with_suspended(true)];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Link {
                        player: seat,
                        source: LinkSource::Hand(0),
                        target: 1,
                    }),
                );
                link_settle(&mut e, &r, step, true);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(20),
                    }),
                );
                link_settle(&mut e, &r, step, true);
                assert!(
                    !e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                let host = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("host survives with actual Detach when tied");
                assert_eq!(host.links().is_empty(), equal);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if equal { 5 } else { 4 },
                    "Q6964 no Piercing survives paying this link to Detach"
                );
            }
        }
    }
    #[test]
    fn actual_link_progress_refuses_opponent_counter_deletion_only_while_attacking() {
        use crate::state_selection_test_support::input;
        let r = Registry::new(vec![&CARD, &SMALL_ENEMY, &COUNTER_DELETE]);
        for seat in 0..2 {
            for linked in [false, true] {
                let mut g = baseline_link_game(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![COUNTER_DELETE.number.into()])];
                if linked {
                    g.players[seat].hand = vec![CARD.number.into()];
                }
                let mut e = Engine::new(g, &r);
                if linked {
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Link {
                            player: seat,
                            source: LinkSource::Hand(0),
                            target: 1,
                        }),
                    );
                    link_settle(&mut e, &r, step, true);
                }
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                link_settle(&mut e, &r, step, false);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    linked
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if linked { 4 } else { 5 }
                );
            }
        }
    }
}
