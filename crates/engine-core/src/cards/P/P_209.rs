//! P-209 タイタモン — digimon; colors purple,green; play/use cost 11.
//! Level 6; DP 11000; Mega; Virus; traits 神人型/タイタン族/TS.
//! Normal digivolution: [{"colors": ["purple", "green"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Demon]/[TS] trait: Cost 3
//! effect (en): ＜Alliance＞[On Play] [When Digivolving] By trashing 1 card in your hand, suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.[All Turns] [Once Per Turn] When your hand is trashed from, you may play 1 level 4 or lower [Demon] or [Titan] trait card from your trash without paying the cost.(Rule) Trait: Has [Demon] Type.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「鬼人型」/「TS」を持つLv.5:コスト3
//! effect (ja): ≪連携≫【登場時】【進化時】自分の手札1枚を破棄することで、相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。【お互いのターン】[ターンに1回]自分の手札が破棄されたとき、自分のトラッシュから、特徴に「鬼人型」/「タイタン族」を持つLv.4以下のカード1枚をコストを支払わずに登場できる。〈ルール〉特徴:タイプ「鬼人型」を持つ。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「鬼人型」/「TS」特徵Lv.5:消耗值3《聯手》【登場時】【進化時】廢除我方手牌1張，並使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。【雙方回合】［每回合1次］我方手牌被廢除時，從我方廢卡區中，1張擁有「鬼人型」/「泰坦族」特徵Lv.4以下的卡片不需耗費消耗值即可登場。〈規則〉特徵:擁有「鬼人型」類型。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“鬼人型”/“TS”特征的Lv.5：费用3
//! effect (zh-Hans): 《联协》
//! effect (zh-Hans): 【登场时】【进化时】可丢弃我方的1张手牌，并将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。
//! effect (zh-Hans): 【双方的回合】[每回合1次]当我方的手牌被丢弃时，可以从我方的废弃区中，不支付费用登场1张拥有“鬼人型”/“泰坦族”特征且等级不高于Lv.4的卡牌。
//! effect (zh-Hans): <规则>特征：拥有类型“鬼人型”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q5401: いいえ、できません。 「ことで」の条件は、そこで指定されている処理を行わなかった場合、「ことで」以降の効果は一切発揮しません。

use crate::card_query::catalog::p_209 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_209::*;

fn enemies(ctx: &Ctx) -> Vec<Iid> {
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
    Ok(ctx
        .pick_from_iids_prompt(enemies(ctx), 1, 1, &LOCK)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            }])
        }))
}
fn suspend(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx
        .pick_from_iids_prompt(enemies(ctx), 1, 1, &SUSPEND)?
        .first()
        .cloned()
    {
        Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| lock(ctx),
        ))
    } else {
        lock(ctx)
    }
}
fn play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        |d| d.printed_level().at_most(4) && (query::OGRE.matches(&d) || query::TITAN.matches(&d)),
        &GATE,
    )
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST,
    }),
    benefit: &EffectStage::Process(|ctx, _| suspend(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "P-209",
    name: "タイタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    play_cost: CardNumber::new(11),
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::SHAMAN, TypeTrait::TITAN, TypeTrait::TS],
    rule_traits: &["鬼人型"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["鬼人型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Alliance],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(ctx.event,Event::HandTrashedByEffect{player,..}if player==ctx.controller),
                )),
                run: |ctx| play(ctx),
            },
        ),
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
                "[On Play] [When Digivolving] By trashing 1 card in your hand, suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】廢除我方手牌1張，並使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your hand is trashed from, you may play 1 level 4 or lower [Demon] or [Titan] trait card from your trash without paying the cost.",
                "【お互いのターン】[ターンに1回]自分の手札が破棄されたとき、自分のトラッシュから、特徴に「鬼人型」/「タイタン族」を持つLv.4以下のカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］我方手牌被廢除時，從我方廢卡區中，1張擁有「鬼人型」/「泰坦族」特徵Lv.4以下的卡片不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方的手牌被丢弃时，可以从我方的废弃区中，不支付费用登场1张拥有“鬼人型”/“泰坦族”特征且等级不高于Lv.4的卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Alliance＞", "≪連携≫", "《聯手》", "《联协》\n"),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-SOURCE",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::XROS_HEART,
            TypeTrait::CS,
            TypeTrait::CHRONICLE,
            TypeTrait::TS,
            TypeTrait::MINERAL,
            TypeTrait::DM,
            TypeTrait::COMPOSITE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-MIDDLE-MATCH",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        attribute: Attribute::Social,
        traits: &[
            TypeTrait::TS,
            TypeTrait::TITAN,
            TypeTrait::DARK_MASTERS,
            TypeTrait::X_ANTIBODY,
            TypeTrait::CHRONICLE,
            TypeTrait::DM,
            TypeTrait::CS,
            TypeTrait::MINERAL,
            TypeTrait::THREE_MUSKETEERS,
            TypeTrait::XROS_HEART,
            TypeTrait::COMPOSITE,
            TypeTrait::LIBERATOR,
            TypeTrait::NAVI,
        ],
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        number: "T537-MIDDLE-ENEMY",
        name: "Enemy",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T537-MIDDLE-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-MIDDLE-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER]);
        let r = Registry::new(cards);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.turn = seat;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.ensure_next_iid(100);
        for p in &mut g.players {
            p.deck = vec![MATCH.number.into(); 20];
            p.security = vec![SecCard::down(OTHER.number.into()); 5];
        }
        g.players[seat].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![MATCH.number.into()]),
        ];
        g.players[1 - seat].battle = vec![
            Instance::new(10, vec![ENEMY.number.into()]),
            Instance::new(11, vec![OTHER.number.into()]),
        ];
        g.players[seat].hand = vec![CARD.number.into(), MATCH.number.into()];
        g.players[seat].trash = vec![
            MATCH.number.into(),
            SOURCE.number.into(),
            OTHER.number.into(),
        ];
        (g, r)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => common::greedy_role_answer(roles),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped {
                groups,
                combos,
                allow_none,
                ..
            } => Answer::Indices(if decline && *allow_none {
                vec![]
            } else if let Some(c) = combos.first() {
                c.clone()
            } else {
                groups
                    .iter()
                    .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                    .copied()
                    .collect()
            }),
            other => panic!("unhandled actual decision {other:?}"),
        }
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                return;
            };
            assert!(!matches!(
                answer(e, r, pick(&d.kind, decline)),
                StepResult::Failed(_)
            ));
        }
        panic!("actual choices did not finish")
    }
    fn play<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        let p = e.game().turn;
        let a = if CARD.card_type == CardType::Option {
            Action::UseOption {
                player: p,
                hand_idx: 0,
            }
        } else {
            Action::PlayFromHand { player: p, idx: 0 }
        };
        assert!(!matches!(input(e, r, Ok(a)), StepResult::Failed(_)));
        finish(e, r, decline);
    }
    fn owned<'a>(e: &'a Engine<'_>, seat: Pid) -> &'a crate::Player {
        &e.game().players[seat]
    }
    fn top_count(e: &Engine<'_>, seat: Pid, number: &str) -> usize {
        owned(e, seat)
            .battle
            .iter()
            .filter(|i| i.stack_top().is_some_and(|c| c == number))
            .count()
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert!(e.game().players[1 - seat].battle[0].suspended);
            assert!(owned(&e, seat).hand.is_empty());
            assert_eq!(top_count(&e, seat, MATCH.number), 2);
        }
    }
    #[test]
    fn declining_the_optional_fee_or_play_preserves_cards_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(owned(&e, seat).hand.len(), 1);
        }
    }

    #[test]
    fn fee_decline_prevents_both_suspend_and_independent_lock() {
        let (g, r) = setup(0);
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, true);
        assert!(!e.game().players[1].battle[0].suspended);
        assert!(!crate::restriction_active(
            e.game(),
            &r,
            10,
            Restriction::Unsuspend
        ));
    }
    #[test]
    fn paid_fee_can_lock_an_already_suspended_different_target() {
        let (mut g, r) = setup(0);
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, false);
        assert!(crate::restriction_active(
            e.game(),
            &r,
            10,
            Restriction::Unsuspend
        ));
    }

    static NORMAL_SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-NORMAL-SOURCE",
        name: "Normal Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T537-MIDDLE-WRONG-LEVEL",
        name: "Wrong Level",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(6),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_normal_evolution_uses_the_actual_player_action_at_both_seats() {
        for seat in 0..2 {
            let (mut g, _) = setup(seat);
            let mut cards = crate::cards::all_cards();
            cards.extend([
                &SOURCE,
                &MATCH,
                &ENEMY,
                &OTHER,
                &TAMER,
                &DRIVER,
                &NORMAL_SOURCE,
                &WRONG_LEVEL,
            ]);
            let r = Registry::new(cards);
            g.players[seat].battle = vec![Instance::new(1, vec![NORMAL_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            let a = Action::Digivolve {
                player: seat,
                hand_idx: 0,
                target: 1,
            };
            assert!(crate::legal_actions(&g, &r).unwrap().contains(&a));
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(a));
            finish(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
        }
    }
    #[test]
    fn a_wrong_level_without_special_requirements_has_no_evolution_action() {
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &NORMAL_SOURCE,
            &WRONG_LEVEL,
        ]);
        let r = Registry::new(cards);
        g.players[0].battle = vec![Instance::new(1, vec![WRONG_LEVEL.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }

    #[test]
    fn demon_and_ts_special_sources_pay_three_and_the_demon_rule_is_live() {
        static DEMON: CardDef = CardDef {
            number: "T537-P209-DEMON-SOURCE",
            name: "Demon Source",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            traits: &[TypeTrait::DEMON],
            ..CardDef::EMPTY
        };
        for seat in 0..2 {
            for (source, accepted) in [
                (DEMON.number, true),
                ("BT24-029", true),
                ("BT1-039", false),
                ("BT24-022", false),
            ] {
                let (mut g, _) = setup(seat);
                let mut cards = crate::cards::all_cards();
                cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER, &DEMON]);
                let r = Registry::new(cards);
                g.players[seat].battle = vec![Instance::new(1, vec![source.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash.clear();
                let action = crate::legal_actions(&g, &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat));
                assert_eq!(action.is_some(), accepted);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, true);
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 7 } else { -7 });
                    let trait_ = crate::TraitRef::test_exact("鬼人型");
                    assert!(
                        crate::FieldCard::at(e.game(), &r, 1)
                            .unwrap()
                            .matches_trait(&trait_)
                    );
                    assert!(
                        !crate::FieldCard::at(e.game(), &r, 10)
                            .unwrap()
                            .matches_trait(&trait_)
                    );
                    assert!(crate::has_keyword(e.game(), &r, 1, Property::Alliance));
                    assert!(!crate::has_keyword(e.game(), &r, 10, Property::Alliance));
                }
            }
        }
    }

    #[test]
    fn digivolving_pays_the_hand_fee_to_suspend_and_lock_at_both_seats() {
        for seat in 0..2 {
            for can_pay in [false, true] {
                for tamer in [false, true] {
                    let (mut game, registry) = setup(seat);
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                    game.players[seat].hand = vec![CARD.number.into()];
                    if can_pay {
                        game.players[seat].hand.push(OTHER.number.into());
                    }
                    // An empty deck keeps the evolution bonus from supplying the missing fee.
                    game.players[seat].deck.clear();
                    game.players[seat].trash.clear();
                    game.players[1 - seat].battle = vec![Instance::new(
                        10,
                        vec![if tamer { TAMER.number } else { ENEMY.number }.into()],
                    )];
                    let mut engine = Engine::new(game, &registry);
                    assert!(!matches!(
                        input(
                            &mut engine,
                            &registry,
                            Ok(Action::Digivolve {
                                player: seat,
                                hand_idx: 0,
                                target: 1,
                            })
                        ),
                        StepResult::Failed(_)
                    ));
                    finish(&mut engine, &registry, false);
                    assert!(engine.decision().is_none());
                    assert_eq!(top_count(&engine, seat, CARD.number), 1);
                    assert!(owned(&engine, seat).hand.is_empty());
                    assert_eq!(
                        owned(&engine, seat).trash,
                        if can_pay {
                            vec![OTHER.number.to_string()]
                        } else {
                            vec![]
                        }
                    );
                    assert_eq!(owned(&engine, 1 - seat).battle[0].suspended, can_pay);
                    assert_eq!(
                        crate::restriction_active(
                            engine.game(),
                            &registry,
                            10,
                            Restriction::Unsuspend
                        ),
                        can_pay
                    );
                    assert_eq!(engine.game().memory, if seat == 0 { 7 } else { -7 });
                    if can_pay {
                        assert!(engine.completed_steps().iter().flat_map(|step| step.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated {
                            owner, effect_ref: Some(effect), timing: Some(EffectTiming::OnDigivolve), ..
                        } if *owner == seat && effect.card == CARD.number && effect.id == "main-1")));
                    }
                    assert!(!matches!(
                        input(&mut engine, &registry, Ok(Action::Pass)),
                        StepResult::Failed(_)
                    ));
                    finish(&mut engine, &registry, true);
                    assert_eq!(engine.game().turn, 1 - seat);
                    assert_eq!(engine.game().phase, Phase::Main);
                    assert_eq!(owned(&engine, 1 - seat).battle[0].suspended, can_pay);
                    assert_eq!(
                        crate::restriction_active(
                            engine.game(),
                            &registry,
                            10,
                            Restriction::Unsuspend
                        ),
                        can_pay
                    );
                }
            }
        }
    }
}
