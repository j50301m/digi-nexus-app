//! BT26-008 Kotemon / コテモン — digimon; red; Lv.3; DP 1000; play cost 3.
//! Form: 成長期; Attribute: データ種; Traits: 爬虫類型 / シャンバラ / TB / TS.
//! Digivolve: [{"colors": ["red"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala]/[TS] trait: Cost 0
//! [When Moving] [On Play] 1 of your [Shambala] or [TS] trait Digimon gains ＜Piercing＞ and +3000 DP for the turn.
//! inherited_effect (en): [Your Turn] This Digimon gets +2000 DP.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「シャンバラ」/「TS」を持つLv.2:コスト0
//! 【移動時】【登場時】ターン終了まで、特徴「シャンバラ」/「TS」を持つ自分のデジモン1体は≪貫通≫を得て、DP+3000。
//! inherited_effect (ja): 【自分のターン】このデジモンをDP+2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「香巴拉」/「TS」特徵Lv.2:消耗值0【移動時】【登場時】在回合結束前，我方1隻擁有「香巴拉」/「TS」特徵的數碼寶貝獲得《貫通》、DP值+3000。
//! inherited_effect (zh-Hant): 【我方回合】此數碼寶貝的DP值+2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“香巴拉”/“TS”特征的Lv.2：费用0
//! 【移动时】【登场时】直到回合结束为止，我方1只拥有“香巴拉”/“TS”特征的数码宝贝获得《贯通》效果，且DP+3000。
//! inherited_effect (zh-Hans): 【我方的回合】此数码宝贝的DP+2000。
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_008::{SHAMBALA, TS};
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_008::TARGET;
static MAIN: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| {
        let candidates = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i)
                    .is_some_and(|d| SHAMBALA.matches(&d) || TS.matches(&d))
            })
            .collect();
        Ok(ctx
            .pick_from_iids_prompt(candidates, 1, 1, &TARGET)?
            .first()
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![
                    Op::GrantKeyword {
                        targets: vec![iid.clone()],
                        keyword: Kw::Piercing,
                        duration: Duration::ThisTurn,
                    },
                    Op::ModifyDp {
                        iid: iid.clone(),
                        delta: 3000,
                        duration: Duration::ThisTurn,
                    },
                ])
            }))
    },
};
pub static CARD: CardDef = CardDef {
    number: "BT26-008",
    name: "コテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[
        TypeTrait::REPTILE,
        TypeTrait::SHAMBALA,
        TypeTrait::TB,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ", "TS"],
            level: Some(2),
            cost: 0,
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
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] 1 of your [Shambala] or [TS] trait Digimon gains ＜Piercing＞ and +3000 DP for the turn.",
                "【移動時】【登場時】ターン終了まで、特徴「シャンバラ」/「TS」を持つ自分のデジモン1体は≪貫通≫を得て、DP+3000。",
                "【移動時】【登場時】在回合結束前，我方1隻擁有「香巴拉」/「TS」特徵的數碼寶貝獲得《貫通》、DP值+3000。",
                "【移动时】【登场时】直到回合结束为止，我方1只拥有“香巴拉”/“TS”特征的数码宝贝获得《贯通》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(When::WhenMoving, MAIN),
        Effect::new(When::OnPlay, MAIN),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-008-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-008-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static MOVER: CardDef = CardDef {
        number: "T538-008-MOVE",
        name: "Mover",
        card_type: CardType::Digimon,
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
                    Ok(Outcome::Sequence(vec![Op::MoveBreedingToBattle {
                        player: ctx.controller,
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
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let a = crate::card_test_choices::first_complete_selection(
                &e.decision().expect("actual pause").kind,
            );
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }
    #[test]
    fn on_play_and_actual_moving_grant_piercing_and_dp_until_turn_end() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &MOVER]);
        for seat in 0..2 {
            for moving in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                if moving {
                    g.players[seat].breeding = vec![Instance::new(2, vec![CARD.number.into()])];
                    g.players[seat]
                        .battle
                        .push(Instance::new(3, vec![MOVER.number.into()]));
                } else {
                    g.players[seat].hand = vec![CARD.number.into()];
                }
                let mut e = Engine::new(g, &r);
                let action = if moving {
                    Action::ActivateMain { iid: 3 }
                } else {
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }
                };
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 8000);
                assert!(crate::has_keyword(e.game(), &r, 1, Property::Piercing));
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 5000);
                assert!(!crate::has_keyword(e.game(), &r, 1, Property::Piercing));
            }
        }
    }
    #[test]
    fn inherited_dp_is_live_only_on_own_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &MOVER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            let mut e = Engine::new(g, &r);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 5000);
        }
    }
    static FIELD_BLOCKER: CardDef = CardDef {
        number: "T538-008-FIELD-BLOCKER",
        name: "Field blocker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    #[test]
    fn granted_piercing_checks_security_after_real_blocked_win_and_expires() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &FIELD_BLOCKER]);
        for seat in 0..2 {
            for expired in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![FIELD_BLOCKER.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step);
                if expired {
                    for _ in 0..2 {
                        let step = input(&mut e, &r, Ok(Action::Pass));
                        finish(&mut e, &r, step);
                    }
                }
                assert_eq!(
                    input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player
                        })
                    ),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    e.decision().expect("real block").prompt.intent,
                    PickIntent::Block
                );
                let step = answer(&mut e, &r, Answer::Iids(vec![20]));
                finish(&mut e, &r, step);
                assert!(e.committed().players[1 - seat].battle.is_empty());
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if expired { 5 } else { 4 },
                    "only the current grant checks security after winning the blocked battle"
                );
            }
        }
    }
}
