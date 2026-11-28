//! P-238 デストロイキャノン — option; purple; play 5; Lv None; DP None.
//! Form: None; Attribute: None; Traits: CS.
//! Digivolve: [].
//! effect: ≪使用条件《特徴「CS」》≫（指定のカードで色条件を無視できる）【メイン】Lv.6以下の相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。【自分のターン】特徴「CS」を持つ自分のデジモンがアタックしたとき、≪ディレイ≫。・Lv.6以下の相手のデジモン1体を消滅させる。
//! security_effect: 【セキュリティ】Lv.6以下の相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。
use crate::card_query::catalog::p_238 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_238::*;

fn delete(ctx: &Ctx) -> RunResult {
    let selected =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(6), false, &DELETE)?;
    Ok(ops_or_nothing(
        selected.into_iter().map(|iid| Op::Delete { iid }).collect(),
    ))
}
fn main(ctx: &Ctx) -> RunResult {
    let selected =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(6), false, &DELETE)?;
    if selected.is_none() {
        return Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]));
    }
    Ok(Outcome::then_sequence(
        selected.into_iter().map(|iid| Op::Delete { iid }).collect(),
        |_, _| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
    ))
}
fn trigger(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::Attacking{iid,..} if ctx.game.battle(ctx.controller).any(|i|i.iid()==*iid) && top_card_def(ctx.game,ctx.registry,iid).is_some_and(|d|query::CS.matches(&d)))
}
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| delete(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "P-238",
    name: "デストロイキャノン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::CS],
    use_requirement: Some(|d| query::WAIVER.matches(d)),
    effect_texts: &[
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
                "[Main] Delete 1 of your opponent's level 6 or lower Digimon. Then, place this card in the battle area.",
                "【メイン】Lv.6以下の相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。",
                "【主要】消滅對方1隻Lv.6以下的數碼寶貝。之後，將這張卡片放置在戰鬥區。",
                "【主要】消灭对方1只等级不高于Lv.6的数码宝贝。此后，将此卡牌置于战斗区。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.・Delete 1 of your opponent's level 6 or lower Digimon.",
                "【自分のターン】特徴「CS」を持つ自分のデジモンがアタックしたとき、≪ディレイ≫。・Lv.6以下の相手のデジモン1体を消滅させる。",
                "【我方回合】我方擁有「CS」特徵的數碼寶貝攻擊時，《延遲》。・消滅對方1隻Lv.6以下的數碼寶貝。",
                "【我方的回合】当我方的拥有“CS”特征的数码宝贝进行攻击时，≪延迟≫。\n・消灭对方1只等级不高于Lv.6的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's level 6 or lower Digimon. Then, place this card in the battle area.",
                "【セキュリティ】Lv.6以下の相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。",
                "【安全區】消滅對方1隻Lv.6以下的數碼寶貝。之後，將這張卡片放置在戰鬥區。",
                "【安防】消灭对方1只等级不高于Lv.6的数码宝贝。此后，将此卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trigger)),
                stages: &DELAY_STAGE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static CS: CardDef = CardDef {
        number: "T537-L-CS",
        name: "CS",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T537-L-HIGH",
        name: "High",
        card_type: CardType::Digimon,
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        ..CardDef::EMPTY
    };
    #[test]
    fn main_deletes_only_level_six_or_less_and_places_afterward() {
        let r = Registry::new(vec![&CARD, &FILL, &CS, &HIGH]);
        let mut g = setup();
        g.players[0].battle = vec![Instance::new(1, vec![CS.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![
            Instance::new(20, vec![FILL.number.into()]),
            Instance::new(21, vec![HIGH.number.into()]),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(
            e.committed().players[1].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(HIGH.number)
        );
        assert_eq!(e.committed().players[0].battle.len(), 2);
    }
    #[test]
    fn cs_attack_delay_can_be_declined_or_paid() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &CS, &HIGH]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![CS.number.into()]),
                Instance::new(2, vec![CARD.number.into()]).with_effect_placement(),
            ];
            g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(e.committed().players[1].battle.is_empty(), accept);
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number),
                accept
            );
        }
    }
    #[test]
    fn security_with_no_enemy_digimon_still_places_option() {
        let r = Registry::new(vec![&CARD, &FILL, &CS, &HIGH]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        g.players[1].battle = vec![Instance::new(20, vec![HIGH.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().players[1].battle.len(), 1);
    }

    #[test]
    fn main_without_a_level_six_or_lower_target_still_places_option() {
        let r = Registry::new(vec![&CARD, &FILL, &CS, &HIGH]);
        let mut g = setup();
        g.players[0].battle = vec![Instance::new(1, vec![CS.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![Instance::new(20, vec![HIGH.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(
            e.committed().players[0].battle[1]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert_eq!(e.committed().memory, 4);
    }

    #[test]
    fn security_deletes_eligible_enemy_and_places_option_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &CS, &HIGH]);
        for player in [0, 1] {
            let mut g = setup();
            g.turn = 1 - player;
            g.memory = if player == 0 { -9 } else { 9 };
            g.players[player].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - player].battle = vec![
                Instance::new(20, vec![HIGH.number.into()]),
                Instance::new(21, vec![FILL.number.into()]),
            ];
            let memory = g.memory;
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().memory, memory);
            assert_eq!(e.committed().players[1 - player].battle.len(), 1);
            assert_eq!(e.committed().players[1 - player].battle[0].iid, 20);
            assert_eq!(
                e.committed().players[1 - player].trash,
                vec![FILL.number.to_string()]
            );
            assert!(e.committed().players[player].security.is_empty());
            assert_eq!(
                e.committed().players[player].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
        }
    }

    static CS_TAMER: CardDef = CardDef {
        number: "T537-L-CS-TAMER",
        name: "CS Tamer",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::CS],
        ..CardDef::EMPTY
    };
    #[test]
    fn waiver_uses_own_breeding_cs_tamer_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &CS_TAMER]);
        for player in [0, 1] {
            for (owner, source, allowed) in [
                (player, &CS_TAMER, true),
                (player, &FILL, false),
                (1 - player, &CS_TAMER, false),
            ] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[owner].breeding = vec![Instance::new(1, vec![source.number.into()])];
                g.players[player].hand = vec![CARD.number.into()];
                let mut e = Engine::new(g, &r);
                let action = Action::UseOption {
                    player,
                    hand_idx: 0,
                };
                assert_eq!(
                    legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&action),
                    allowed
                );
                if allowed {
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().memory, if player == 0 { 4 } else { -4 });
                    assert_eq!(
                        e.committed().players[player].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
}
