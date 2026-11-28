//! BT26-038 Kuwagamon / クワガーモン — digimon; green; Lv.4; DP 5000; play cost 5.
//! Form: 成熟期; Attribute: ウィルス種; Traits: 昆虫型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["green"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! [When Moving] [On Play] [When Digivolving] You may suspend 1 Digimon. Then, 1 of your Digimon with the [Insectoid] or [Titan] trait gets +3000 DP until your opponent's turn ends.
//! inherited_effect (en): [Your Turn] [Once Per Turn] When this Digimon wins a battle, 1 of your [Insectoid] or [Titan] trait Digimon may digivolve into an [Insectoid] or [Titan] trait Digimon card in the hand with the cost reduced by 1.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.3:コスト2
//! 【移動時】【登場時】【進化時】デジモン1体をレストできる。その後、相手のターン終了まで、特徴「昆虫型」/「タイタン族」を持つ自分のデジモン1体をDP+3000。
//! inherited_effect (ja): 【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、特徴「昆虫型」/「タイタン族」を持つ自分のデジモン1体を手札の特徴「昆虫型」/「タイタン族」を持つデジモンカードに支払うコスト-1で進化できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.3:消耗值2【移動時】【登場時】【進化時】可使1隻數碼寶貝休息。之後，在對方回合結束前，我方1隻擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝的DP值+3000。
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，我方1隻擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝可以耗費消耗值-1進化成手牌中擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝卡。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.3：费用2
//! 【移动时】【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，我方1只拥有“昆虫型”/“泰坦族”特征的数码宝贝DP+3000。
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以将我方1只拥有“昆虫型”/“泰坦族”特征的数码宝贝以需支付的费用-1进化成手牌中拥有“昆虫型”/“泰坦族”特征的数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7018, Q7019, Q7020, Q7021, Q7022, Q7023.
use crate::card_query::catalog::bt26_038 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_038::*;
fn buff(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| query::MAIN_INSECT.matches(&d) || query::MAIN_TITAN.matches(&d))
        })
        .collect();
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(targets, 1, 1, &BUFF)?
            .into_iter()
            .map(|iid| Op::ModifyDp {
                iid,
                delta: 3000,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn main(ctx: &Ctx) -> RunResult {
    let chosen =
        ctx.pick_from_iids_or_none_prompt(ctx.all_digimons(Filter::any_digimon()), 1, &SUSPEND)?;
    let ops = chosen
        .into_iter()
        .map(|iid| Op::Suspend { iid })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        buff(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| buff(ctx)))
    }
}
fn evolution(ctx: &ActivationCtx) -> RunResult {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| query::INSECT.matches(&d) || query::FAMILY.matches(&d))
        })
        .collect::<Vec<_>>();
    let mode = crate::effect_evolution::catalog::bt26_038::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 1 };
    let candidates = targets
        .into_iter()
        .filter(|host| {
            ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| {
                    d.is_digimon_card() && (query::INSECT.matches(&d) || query::FAMILY.matches(&d))
                },
            )
            .into_iter()
            .any(|index| ctx.printed_hand_digivolution_payment_allows(host, index, &payment))
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let slots = ctx
            .effect_digivolve_candidates(
                &host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| {
                    d.is_digimon_card() && (query::INSECT.matches(&d) || query::FAMILY.matches(&d))
                },
            )
            .into_iter()
            .filter(|index| ctx.printed_hand_digivolution_payment_allows(&host, *index, &payment))
            .collect::<Vec<_>>();
        let cards = slots
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| slots.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index: index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT26-038",
    name: "クワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::INSECTOID, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play] [When Digivolving]",
                "【移動時】【登場時】【進化時】",
                "【移動時】【登場時】【進化時】",
                "【移动时】【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] [When Digivolving] You may suspend 1 Digimon. Then, 1 of your Digimon with the [Insectoid] or [Titan] trait gets +3000 DP until your opponent's turn ends.",
                "【移動時】【登場時】【進化時】デジモン1体をレストできる。その後、相手のターン終了まで、特徴「昆虫型」/「タイタン族」を持つ自分のデジモン1体をDP+3000。",
                "【移動時】【登場時】【進化時】可使1隻數碼寶貝休息。之後，在對方回合結束前，我方1隻擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝的DP值+3000。",
                "【移动时】【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，我方1只拥有“昆虫型”/“泰坦族”特征的数码宝贝DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon wins a battle, 1 of your [Insectoid] or [Titan] trait Digimon may digivolve into an [Insectoid] or [Titan] trait Digimon card in the hand with the cost reduced by 1.",
                "【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、特徴「昆虫型」/「タイタン族」を持つ自分のデジモン1体を手札の特徴「昆虫型」/「タイタン族」を持つデジモンカードに支払うコスト-1で進化できる。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，我方1隻擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝可以耗費消耗值-1進化成手牌中擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以将我方1只拥有“昆虫型”/“泰坦族”特征的数码宝贝以需支付的费用-1进化成手牌中拥有“昆虫型”/“泰坦族”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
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
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| evolution(ctx),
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
        number: "T538-038-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-038-HOST",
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
        number: "T538-038-DELETE",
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

    static INSECT: CardDef = CardDef {
        number: "T538-038-INSECT",
        name: "Insect",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T538-038-EVO",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        traits: &[TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn skipped_suspend_still_gives_the_independent_matching_ally_dp() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &INSECT, &EVOLUTION]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![INSECT.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            let mut skip = false;
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if d.prompt.label.as_ref() == Some(SUSPEND.text()) {
                    skip = true;
                    Answer::Iids(vec![])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(skip);
            assert!(!e.committed().players[1 - seat].battle[0].suspended);
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 12000);
        }
    }
    #[test]
    fn inherited_security_win_discount_evolves_a_matching_host() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &INSECT, &EVOLUTION]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), INSECT.number.into()],
            )];
            g.players[seat].hand = vec![EVOLUTION.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(EVOLUTION.number)
            );
            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
        }
    }
    static THIRD_SOURCE: CardDef = CardDef {
        number: "T538-038-THIRD-SOURCE",
        name: "Third level source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_move_and_digivolution_both_execute_the_printed_suspend_and_family_dp_frame() {
        let r = Registry::new(vec![&CARD, &FILL, &THIRD_SOURCE]);
        for seat in 0..2 {
            for moving in [false, true] {
                let mut g = setup(seat);
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                if moving {
                    g.phase = Phase::Breeding;
                    g.players[seat].breeding = vec![Instance::new(1, vec![CARD.number.into()])];
                } else {
                    g.players[seat].battle =
                        vec![Instance::new(1, vec![THIRD_SOURCE.number.into()])];
                    g.players[seat].hand = vec![CARD.number.into()];
                }
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(if moving {
                        Action::AdvancePhase
                    } else {
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    }),
                );
                if moving {
                    assert_eq!(step, StepResult::AwaitDecision);
                    step = answer(&mut e, &r, Answer::Number(1));
                }
                for _ in 0..16 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("actual frame");
                    let a = if d.prompt.label.as_ref() == Some(SUSPEND.text()) {
                        Answer::Iids(vec![20])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(e.committed().players[1 - seat].battle[0].suspended);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 8000);
            }
        }
    }
}
