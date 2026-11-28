//! BT26-040 Drimogemon / ドリモゲモン — digimon; green; Lv.4; DP 5000; play cost 5.
//! Form: 成熟期; Attribute: データ種; Traits: 獣型 / DM / Ver.3.
//! Digivolve: [{"colors": ["green"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2
//! ＜Training＞ ＜Piercing＞[When Moving] [On Play] Suspend 1 of your opponent's Digimon. Then, by placing 1 card in your hand face down as this Digimon's bottom digivolution card, this Digimon gets +1000 DP until your opponent's turn ends for each of its face-down digivolution cards.
//! inherited_effect (en): ＜Piercing＞ (When this Digimon deletes your opponent's Digimon in battle while attacking, it checks security before the attack ends.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DM」を持つLv.3:コスト2
//! ≪トレーニング≫≪貫通≫【移動時】【登場時】相手のデジモン1体をレストさせる。その後、自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、このデジモンの裏向きの進化元1枚ごとに、このデジモンをDP+1000。
//! inherited_effect (ja): ≪貫通≫（アタック中のこのデジモンがバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DM」特徵Lv.3:消耗值2《鍛鍊》《貫通》【移動時】【登場時】使對方1隻數碼寶貝休息。之後，將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝每有1張背面朝上的進化元卡，此數碼寶貝的DP值+1000。
//! inherited_effect (zh-Hant): 《貫通》（進行攻擊的此數碼寶貝在對戰中消滅對方的數碼寶貝時，在攻擊結束前將進行確認）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DM”特征的Lv.3：费用2
//! 《训练》《贯通》
//! 【移动时】【登场时】将对方的1只数码宝贝转换为休息状态。此后，可将我方1张手牌正面朝下置于此数码宝贝进化源最下方，直到对方的回合结束为止，此数码宝贝每持有1张正面朝下的进化源，此数码宝贝的DP+1000。
//! inherited_effect (zh-Hans): 《贯通》（当攻击中的此数码宝贝通过战斗消灭对方数码宝贝时，在攻击结束前进行判定）
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_040::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
        host: CostPlacementHost::This,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let count = facedown_digivolution_count(ctx.game, &host).min(i32::MAX as usize) as i32;
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: host,
            delta: 1000_i32.saturating_mul(count),
            duration: until_their_turn_end(ctx),
        }]))
    }),
});
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND)?
            .into_iter()
            .map(|iid| Op::Suspend { iid })
            .collect())
    },
    next: &PAY,
};

pub static CARD: CardDef = CardDef {
    number: "BT26-040",
    name: "ドリモゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::BEAST, TypeTrait::DM, TypeTrait::VER_3],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["DM"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "training",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Training＞", "≪トレーニング≫", "《鍛鍊》", "《训练》"),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Piercing＞", "≪貫通≫", "《貫通》", "《贯通》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] Suspend 1 of your opponent's Digimon. Then, by placing 1 card in your hand face down as this Digimon's bottom digivolution card, this Digimon gets +1000 DP until your opponent's turn ends for each of its face-down digivolution cards.",
                "【移動時】【登場時】相手のデジモン1体をレストさせる。その後、自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、このデジモンの裏向きの進化元1枚ごとに、このデジモンをDP+1000。",
                "【移動時】【登場時】使對方1隻數碼寶貝休息。之後，將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝每有1張背面朝上的進化元卡，此數碼寶貝的DP值+1000。",
                "【移动时】【登场时】将对方的1只数码宝贝转换为休息状态。此后，可将我方1张手牌正面朝下置于此数码宝贝进化源最下方，直到对方的回合结束为止，此数码宝贝每持有1张正面朝下的进化源，此数码宝贝的DP+1000。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ (When this Digimon deletes your opponent's Digimon in battle while attacking, it checks security before the attack ends.)",
                "≪貫通≫（アタック中のこのデジモンがバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）",
                "《貫通》（進行攻擊的此數碼寶貝在對戰中消滅對方的數碼寶貝時，在攻擊結束前將進行確認）",
                "《贯通》（当攻击中的此数码宝贝通过战斗消灭对方数码宝贝时，在攻击结束前进行判定）",
            ),
        },
    ],
    effects: &[
        Effect::staged(When::Main, TRAINING_BOX),
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
    ],
    properties: &[Property::Piercing],
    main_in_breeding: true,
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-040-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-040-HOST",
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
        number: "T538-040-DELETE",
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
            let choice = if d.prompt.intent == PickIntent::Block {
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
        number: "T538-040-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    #[test]
    fn paid_hand_placement_counts_the_post_payment_facedown_sources_and_expires() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, accept);
                let host = e.committed().players[seat].battle[0].iid;
                assert!(e.committed().players[1 - seat].battle[0].suspended);
                assert_eq!(
                    e.committed().players[seat].battle[0].face_down_ids().len(),
                    usize::from(accept)
                );
                assert_eq!(
                    crate::effective_dp(e.game(), &r, host),
                    5000 + 1000 * i32::from(accept)
                );
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
                assert_eq!(crate::effective_dp(e.game(), &r, host), 5000);
            }
        }
    }
    #[test]
    fn training_works_in_breeding_and_inherited_piercing_checks_security() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].breeding = vec![Instance::new(1, vec![CARD.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[seat].breeding[0]
                    .face_down_ids()
                    .len(),
                1
            );
            assert!(e.committed().players[seat].breeding[0].suspended);
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            let mut target = Instance::new(20, vec![FILL.number.into()]);
            target.suspended = true;
            g.players[1 - seat].battle = vec![target];
            g.players[1 - seat].security = vec![SecCard::down(TAMER.number.into()); 5];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
        }
    }
    #[test]
    fn printed_top_piercing_checks_security_after_its_actual_field_battle() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![FILL.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
        }
    }

    #[test]
    fn actual_breeding_move_suspends_before_optional_payment_and_uses_post_payment_count() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.phase = Phase::Breeding;
                let host = Instance::new(1, vec![CARD.number.into()])
                    .with_facedown_digivolution(vec![FILL.number.into()]);
                g.players[seat].breeding = vec![host];
                g.players[seat].hand = vec![FILL.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                assert_eq!(step, StepResult::AwaitDecision);
                let step = answer(&mut e, &r, Answer::Number(1));
                finish(&mut e, &r, step, accept);
                assert!(e.committed().players[seat].breeding.is_empty());
                assert!(e.committed().players[1 - seat].battle[0].suspended);
                assert_eq!(
                    e.committed().players[seat].battle[0].face_down_ids().len(),
                    1 + usize::from(accept)
                );
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(!accept));
                assert_eq!(
                    crate::effective_dp(e.game(), &r, 1),
                    5000 + 2000 * i32::from(accept)
                );
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 5000);
            }
        }
    }
}
