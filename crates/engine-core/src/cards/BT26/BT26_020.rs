//! BT26-020 ShellNumemon / カラツキヌメモン — digimon; blue; Lv.4; DP 4000; play cost 4.
//! Form: 成熟期; Attribute: ウィルス種; Traits: 甲殻類型 / DS.
//! Digivolve: [{"colors": ["blue"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DS] trait: Cost 2
//! [On Play] ＜Draw 1＞. Then, 1 of your opponent's Digimon can't attack or block until their turn ends.
//! inherited_effect (en): ＜Evade＞ (When this Digimon would be deleted, by suspending it, it isn't deleted.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DS」を持つLv.3:コスト2
//! 【登場時】≪1ドロー≫。その後、相手のターン終了まで、相手のデジモン1体はアタック/ブロックできない。
//! inherited_effect (ja): ≪回避≫（このデジモンが消滅するとき、このデジモンをレストさせることで、消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DS」特徵Lv.3:消耗值2【登場時】《1抽》。之後，在對方回合結束前，對方1隻數碼寶貝無法攻擊/格擋。
//! inherited_effect (zh-Hant): 《回避》（此數碼寶貝將消滅時，使此數碼寶貝休息，即不會消滅)
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DS”特征的Lv.3：费用2
//! 【登场时】《抽1张卡》。此后，直到对方的回合结束为止，对方的1只数码宝贝无法进行攻击/阻挡。
//! inherited_effect (zh-Hans): 《回避》（当此数码宝贝将要被消灭时，可将此数码宝贝转换为休息状态，并使其不会被消灭）
//! security_effect (zh-Hans): none
//! Q&A: Q7206.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_020::*;
fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            Ok(ctx
                .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
                .map_or(Outcome::Nothing, |iid| {
                    Outcome::Sequence(vec![
                        Op::Restrict {
                            iid: iid.clone(),
                            restriction: Restriction::Attack,
                            duration: until_their_turn_end(ctx),
                        },
                        Op::Restrict {
                            iid,
                            restriction: Restriction::Block,
                            duration: until_their_turn_end(ctx),
                        },
                    ])
                }))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-020",
    name: "カラツキヌメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::CRUSTACEAN, TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["DS"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 1＞. Then, 1 of your opponent's Digimon can't attack or block until their turn ends.",
                "【登場時】≪1ドロー≫。その後、相手のターン終了まで、相手のデジモン1体はアタック/ブロックできない。",
                "【登場時】《1抽》。之後，在對方回合結束前，對方1隻數碼寶貝無法攻擊/格擋。",
                "【登场时】《抽1张卡》。此后，直到对方的回合结束为止，对方的1只数码宝贝无法进行攻击/阻挡。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Evade＞ (When this Digimon would be deleted, by suspending it, it isn't deleted.)",
                "≪回避≫（このデジモンが消滅するとき、このデジモンをレストさせることで、消滅しない）",
                "《回避》（此數碼寶貝將消滅時，使此數碼寶貝休息，即不會消滅)",
                "《回避》（当此数码宝贝将要被消灭时，可将此数码宝贝转换为休息状态，并使其不会被消灭）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Evade)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-020-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-020-HOST",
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
        number: "T538-020-DELETE",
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
        assert!(
            e.refusals()
                .iter()
                .all(|r| r.iid == Some(1) && r.reason == FailReason::Prevented),
            "{:?}",
            e.refusals()
        );
    }

    static BLOCKER: CardDef = CardDef {
        number: "T538-020-BLOCK",
        name: "Blocker",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_draws_and_locks_attack_and_block_until_opponent_turn_end() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &BLOCKER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![BLOCKER.number.into()])];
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
            assert_eq!(e.committed().players[seat].hand.len(), 1);
            assert_eq!(e.committed().players[seat].deck.len(), 11);
            let view = CardBoard::test_full(e.game(), seat);
            let target = view.test_reference(20);
            assert!(view.restricted(&r, &target, Restriction::Attack));
            assert!(view.restricted(&r, &target, Restriction::Block));
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert!(
                !crate::legal_actions(e.game(), &r)
                    .expect("legal actions")
                    .iter()
                    .any(|a| matches!(a, Action::Attack { attacker: 20, .. }))
            );
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let view = CardBoard::test_full(e.game(), seat);
            let target = view.test_reference(20);
            assert!(!view.restricted(&r, &target, Restriction::Attack));
            assert!(!view.restricted(&r, &target, Restriction::Block));
        }
    }
    #[test]
    fn inherited_evade_suspends_to_prevent_a_deletion_then_cannot_pay_twice() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &BLOCKER]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETE.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].battle[0].suspended);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].battle.is_empty());
        }
    }
    static REAL_BLOCKER: CardDef = CardDef {
        number: "T538-020-REAL-BLOCKER",
        name: "Real blocker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_block_window_excludes_the_locked_blocker_then_returns_after_expiry() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &REAL_BLOCKER]);
        for seat in 0..2 {
            for expired in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![REAL_BLOCKER.number.into()])];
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
                if expired {
                    for _ in 0..2 {
                        let step = input(&mut e, &r, Ok(Action::Pass));
                        finish(&mut e, &r, step, false);
                    }
                }
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                if expired {
                    assert_eq!(step, StepResult::AwaitDecision);
                    assert_eq!(
                        e.decision().expect("real block after expiry").prompt.intent,
                        PickIntent::Block
                    );
                    let step = answer(&mut e, &r, Answer::Iids(vec![20]));
                    finish(&mut e, &r, step, true);
                } else {
                    assert_eq!(step, StepResult::Idle);
                }
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if expired { 5 } else { 4 }
                );
            }
        }
    }
}
