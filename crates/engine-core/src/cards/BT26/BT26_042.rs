//! BT26-042 Okuwamon / オオクワモン — digimon; green; Lv.5; DP 7000; play cost 7.
//! Form: 完全体; Attribute: ウィルス種; Traits: 昆虫型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["green"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Insectoid]/[TS] trait: Cost 3
//! [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.[On Play] [When Attacking] [Once Per Turn] Until your opponent's turn ends, 1 of your [Insectoid] or [Titan] trait Digimon gains ＜Piercing＞ and +3000 DP.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「昆虫型」/「TS」を持つLv.4:コスト3
//! 【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。【登場時】【アタック時】[ターン1回]相手のターン終了まで、特徴「昆虫型」/「タイタン族」を持つ自分のデジモン1体は≪貫通≫を得て、DP+3000。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「昆蟲型」/「TS」特徵Lv.4:消耗值3【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。【登場時】【攻擊時】［每回合1次］在對方回合結束前，我方1隻擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝獲得《貫通》、DP值+3000。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“昆虫型”/“TS”特征的Lv.4：费用3
//! 【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。
//! 【登场时】【攻击时】[每回合1次]直到对方的回合结束为止，我方1只拥有“昆虫型”/“泰坦族”特征的数码宝贝获得《贯通》效果，且DP+3000。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7031, Q7032, Q7033.
use crate::card_query::catalog::bt26_042 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_042::*;
fn enemy_fields(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn lock(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(enemy_fields(ctx), 1, 1, &LOCK)?
            .into_iter()
            .map(|iid| Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn main(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_from_iids_prompt(enemy_fields(ctx), 1, 1, &SUSPEND)?
        .into_iter()
        .map(|iid| Op::Suspend { iid })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock(ctx)))
    }
}
fn buff(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| query::INSECT.matches(&d) || query::TITAN.matches(&d))
        })
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(targets, 1, 1, &BUFF)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![iid.clone()],
                    keyword: Kw::Piercing,
                    duration: until_their_turn_end(ctx),
                },
                Op::ModifyDp {
                    iid,
                    delta: 3000,
                    duration: until_their_turn_end(ctx),
                },
            ])
        }))
}
fn trash(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-042",
    name: "オオクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::INSECTOID, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["昆虫型"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn]",
                "【登場時】【アタック時】[ターン1回]",
                "【登場時】【攻擊時】［每回合1次］",
                "【登场时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn] Until your opponent's turn ends, 1 of your [Insectoid] or [Titan] trait Digimon gains ＜Piercing＞ and +3000 DP.",
                "【登場時】【アタック時】[ターン1回]相手のターン終了まで、特徴「昆虫型」/「タイタン族」を持つ自分のデジモン1体は≪貫通≫を得て、DP+3000。",
                "【登場時】【攻擊時】［每回合1次］在對方回合結束前，我方1隻擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝獲得《貫通》、DP值+3000。",
                "【登场时】【攻击时】[每回合1次]直到对方的回合结束为止，我方1只拥有“昆虫型”/“泰坦族”特征的数码宝贝获得《贯通》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターン1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| buff(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| trash(ctx),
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
        number: "T538-042-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-042-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-042-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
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
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static TAMER: CardDef = CardDef {
        number: "T538-042-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static INSECT: CardDef = CardDef {
        number: "T538-042-INSECT",
        name: "Insect",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_suspend_and_lock_can_target_different_mixed_cards_and_buff_one_ally() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER, &INSECT]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![Instance::new(1, vec![INSECT.number.into()])];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                Instance::new(21, vec![HOST.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                    Answer::Number(0)
                } else if d.prompt.label.as_ref() == Some(LOCK.text()) {
                    Answer::Iids(vec![21])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[1 - seat].battle[0].suspended);
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(21), Restriction::Unsuspend));
            assert!(!b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend));
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 12000);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Piercing));
        }
    }
    #[test]
    fn inherited_actual_deletion_trashes_security_but_security_battle_does_not() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER, &INSECT]);
        for seat in 0..2 {
            for security in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), INSECT.number.into()],
                )];
                g.players[1 - seat].battle = vec![{
                    let mut i = Instance::new(20, vec![FILL.number.into()]);
                    i.suspended = true;
                    i
                }];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: if security {
                            crate::AttackTargetData::Player
                        } else {
                            crate::AttackTargetData::Digimon(20)
                        },
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            }
        }
    }
    static RUSH_GIVER: CardDef = CardDef {
        number: "T538-042-RUSH-GIVER",
        name: "Rush partner",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: vec![ctx.game.test_reference(100)],
                        keyword: Kw::Rush,
                        duration: Duration::ThisTurn,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_play_then_rush_attack_does_not_regrant_the_shared_dp_and_piercing_frame() {
        let r = Registry::new(vec![&CARD, &FILL, &RUSH_GIVER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![RUSH_GIVER.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, 100), 10000);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
            finish(&mut e, &r, step, true);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 100,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(
                crate::effective_dp(e.game(), &r, 100),
                10000,
                "the play's +3000 is not granted again by its attack"
            );
        }
    }

    static EVOLUTION_SOURCE: CardDef = CardDef {
        number: "T538-042-SOURCE",
        name: "Evolution source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_evolution_suspends_and_locks_different_mixed_targets_without_the_play_buff() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &EVOLUTION_SOURCE,
            &TAMER,
            &HOST,
            &INSECT,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![
                Instance::new(1, vec![EVOLUTION_SOURCE.number.into()]),
                Instance::new(2, vec![INSECT.number.into()]),
            ];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                Instance::new(21, vec![HOST.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            let mut saw_lock = false;
            for _ in 0..16 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("actual evolution frame");
                let a = if d.prompt.label.as_ref() == Some(LOCK.text()) {
                    saw_lock = true;
                    Answer::Iids(vec![21])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(saw_lock);
            assert!(e.committed().players[1 - seat].battle[0].suspended);
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(21), Restriction::Unsuspend));
            assert!(!b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend));
            assert_eq!(crate::effective_dp(e.game(), &r, 2), 9000);
            assert!(!crate::has_keyword(e.game(), &r, 2, Property::Piercing));
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
        }
    }
}
