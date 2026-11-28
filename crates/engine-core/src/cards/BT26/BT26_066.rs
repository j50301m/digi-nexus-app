//! BT26-066 Salamon / プロットモン — digimon; purple; Lv.3; DP 2000; play cost 3.
//! Form: 成長期; Attribute: ワクチン種; Traits: 哺乳類型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["purple"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0
//! [Start of Your Main Phase] If your hand has 5 or fewer cards, 1 of your Digimon with the [Titan] trait may digivolve into a Digimon card with the [Titan] trait in the trash with the cost reduced by 2.
//! inherited_effect (en): [Your Turn] [Once Per Turn] When your hand is trashed from, this [Titan] trait Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the cost reduced by 1.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.2:コスト0
//! 【自分のメインフェイズ開始時】自分の手札が5枚以下なら、特徴「タイタン族」を持つ自分のデジモン1体をトラッシュの特徴「タイタン族」を持つデジモンカードに支払うコスト-2で進化できる。
//! inherited_effect (ja): 【自分のターン】[ターン1回]自分の手札が破棄されたとき、特徴「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴「タイタン族」を持つデジモンカードに支払うコスト-1で進化できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.2:消耗值0【我方主要階段開始時】若我方手牌在5張卡片以下，我方1隻擁有「泰坦族」特徵的數碼寶貝可以耗費消耗值-2進化成廢卡區中擁有「泰坦族」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］我方手牌被廢除時，擁有「泰坦族」特徵的此數碼寶貝可以耗費消耗值-1進化成廢卡區中的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.2：费用0
//! 【我方的主要阶段开始时】若我方持有的手牌不多于5张，则可以将我方1只拥有“泰坦族”特征的数码宝贝以需支付的费用-2进化成废弃区中拥有“泰坦族”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当我方的手牌被丢弃时，可以将拥有“泰坦族”特征的此数码宝贝以需支付的费用-1进化成废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7089.
use crate::card_query::catalog::bt26_066 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_066::*;
fn evolve(ctx: &ActivationCtx, inherited: bool) -> RunResult {
    if inherited {
        if !matches!(&ctx.event,Event::HandTrashedByEffect{player,..} if *player==ctx.controller) {
            return Ok(Outcome::Nothing);
        }
    } else if ctx.game.hand_len(ctx.controller) > 5 {
        return Ok(Outcome::Nothing);
    }
    let mode = if inherited {
        crate::effect_evolution::catalog::bt26_066::INHERITED.mode()
    } else {
        crate::effect_evolution::catalog::bt26_066::MAIN.mode()
    };
    let eligible = |d: LiveCard<'_>| {
        d.is_digimon_card()
            && if inherited {
                query::TITAMON.matches(&d) || query::INH_TITAN.matches(&d)
            } else {
                query::MAIN_TITAN.matches(&d)
            }
    };
    let hosts = if inherited {
        ctx.self_iid
            .clone()
            .filter(|host| {
                top_card_def(ctx.game, ctx.registry, host.clone())
                    .is_some_and(|d| query::INH_TITAN.matches(&d))
            })
            .into_iter()
            .collect::<Vec<_>>()
    } else {
        ctx.all_digimons(Filter::your_digimon().with_trait(&query::MAIN_TITAN))
    };
    let hosts = hosts
        .into_iter()
        .filter(|host| {
            !ctx.effect_digivolve_candidates(
                host,
                CardZone::Trash,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &eligible,
            )
            .is_empty()
        })
        .collect::<Vec<_>>();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(if inherited { &INH_GATE } else { &GATE }, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let slots = ctx.effect_digivolve_candidates(
            &host,
            CardZone::Trash,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &eligible,
        );
        let cards = slots
            .iter()
            .filter_map(|index| ctx.game.trash(ctx.controller).get(*index).cloned())
            .collect();
        let Some(trash_index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| slots.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: host,
            trash_index,
            payment: Payment::PrintedCost {
                discount: if inherited { 1 } else { 2 },
            },
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-066",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MAMMAL, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(2),
            cost: 0,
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your hand has 5 or fewer cards, 1 of your Digimon with the [Titan] trait may digivolve into a Digimon card with the [Titan] trait in the trash with the cost reduced by 2.",
                "【自分のメインフェイズ開始時】自分の手札が5枚以下なら、特徴「タイタン族」を持つ自分のデジモン1体をトラッシュの特徴「タイタン族」を持つデジモンカードに支払うコスト-2で進化できる。",
                "【我方主要階段開始時】若我方手牌在5張卡片以下，我方1隻擁有「泰坦族」特徵的數碼寶貝可以耗費消耗值-2進化成廢卡區中擁有「泰坦族」特徵的數碼寶貝卡。",
                "【我方的主要阶段开始时】若我方持有的手牌不多于5张，则可以将我方1只拥有“泰坦族”特征的数码宝贝以需支付的费用-2进化成废弃区中拥有“泰坦族”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your hand is trashed from, this [Titan] trait Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the cost reduced by 1.",
                "【自分のターン】[ターン1回]自分の手札が破棄されたとき、特徴「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴「タイタン族」を持つデジモンカードに支払うコスト-1で進化できる。",
                "【我方回合】［每回合1次］我方手牌被廢除時，擁有「泰坦族」特徵的此數碼寶貝可以耗費消耗值-1進化成廢卡區中的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当我方的手牌被丢弃时，可以将拥有“泰坦族”特征的此数码宝贝以需支付的费用-1进化成废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| evolve(ctx, false),
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| evolve(ctx, true),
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
        number: "T539-066-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static HOST_TITAN: CardDef = CardDef {
        number: "T539-066-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        traits: &[TypeTrait::TITAN],
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                        player: ctx.controller,
                        indices: vec![0],
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HOST_OTHER: CardDef = CardDef {
        number: "T539-066-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static EVO: CardDef = CardDef {
        number: "T539-066-EVO",
        name: "Titan evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        traits: &[TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static NAMED: CardDef = CardDef {
        number: "T539-066-NAMED",
        name: "タイタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BAD_LINE: CardDef = CardDef {
        number: "T539-066-BAD",
        name: "Bad line",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        traits: &[TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static NEXT: CardDef = CardDef {
        number: "T539-066-NEXT",
        name: "Next Titan",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        traits: &[TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TRASH_OWN: CardDef = CardDef {
        number: "T539-066-TRASH",
        name: "Own trash",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                        player: ctx.controller,
                        indices: vec![0],
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TRASH_OTHER: CardDef = CardDef {
        number: "T539-066-TRASH-OTHER",
        name: "Other trash",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                        player: 1 - ctx.controller,
                        indices: vec![0],
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T539-066-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 5 } else { -5 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(TAMER.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual decision");
            let a = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_main_start_checks_hand_cap_titan_host_real_line_and_discounted_payment() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST_TITAN,
            &HOST_OTHER,
            &EVO,
            &NAMED,
            &BAD_LINE,
            &TAMER,
        ]);
        for seat in 0..2 {
            for hand in [0, 5, 6] {
                for host in [HOST_TITAN.number, HOST_OTHER.number] {
                    for into in [EVO.number, NAMED.number, BAD_LINE.number] {
                        for accept in [false, true] {
                            let mut g = setup(seat);
                            g.phase = Phase::Breeding;
                            g.players[seat].battle = vec![
                                Instance::new(1, vec![host.into()]),
                                Instance::new(2, vec![CARD.number.into()]),
                            ];
                            g.players[seat].hand = vec![FILL.number.into(); hand];
                            g.players[seat].trash = vec![into.into()];
                            let mut e = Engine::new(g, &r);
                            let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                            finish(&mut e, &r, step, accept);
                            let changed = hand <= 5
                                && host == HOST_TITAN.number
                                && into == EVO.number
                                && accept;
                            assert_eq!(
                                e.committed().players[seat].battle[0]
                                    .stack_top()
                                    .map(String::as_str),
                                Some(if changed { into } else { host })
                            );
                            assert_eq!(
                                e.committed().players[seat].deck.len(),
                                12 - usize::from(changed)
                            );
                            assert_eq!(
                                e.committed().players[seat].hand.len(),
                                hand + usize::from(changed)
                            );
                            assert_eq!(
                                e.committed().memory,
                                if seat == 0 {
                                    5 - 2 * i32::from(changed)
                                } else {
                                    -5 + 2 * i32::from(changed)
                                }
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn actual_inherited_own_hand_trash_can_use_named_or_trait_cards_and_does_not_repeat() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST_TITAN,
            &EVO,
            &NAMED,
            &NEXT,
            &TRASH_OWN,
            &TRASH_OTHER,
            &TAMER,
        ]);
        for seat in 0..2 {
            for into in [EVO.number, NAMED.number] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), HOST_TITAN.number.into()]),
                    Instance::new(2, vec![TRASH_OWN.number.into()]),
                    Instance::new(3, vec![TRASH_OTHER.number.into()]),
                ];
                g.players[seat].hand = vec![FILL.number.into(); 2];
                g.players[1 - seat].hand = vec![FILL.number.into()];
                g.players[seat].trash = vec![into.into(), NEXT.number.into()];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(HOST_TITAN.number)
                );
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(into)
                );
                assert_eq!(e.committed().memory, if seat == 0 { 2 } else { -2 });
                assert_eq!(e.committed().players[seat].deck.len(), 11);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(into)
                );
                assert!(
                    e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == NEXT.number)
                );
            }
        }
    }
    #[test]
    fn q7089_evolving_into_formal_p209_after_attack_declaration_does_not_get_a_late_alliance() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST_TITAN,
            &HOST_OTHER,
            &TAMER,
            &crate::cards::card_p_209::CARD,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), HOST_TITAN.number.into()]),
                Instance::new(2, vec![HOST_OTHER.number.into()]),
            ];
            g.players[seat].hand = vec![FILL.number.into()];
            g.players[seat].trash = vec!["P-209".into()];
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
                Some("P-209")
            );
            assert!(!e.committed().players[seat].battle[1].suspended);
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
        }
    }
}
