//! BT26-076 Crowmon / ヤタガラモン — digimon; purple; Lv.5; DP 7000; play cost 7.
//! Form: 完全体; Attribute: ワクチン種; Traits: 妖鳥型 / セイバーズ.
//! Digivolve: [{"colors": ["purple"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[DATA SQUAD] trait: Cost 3
//! [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. Then, by trashing the bottom face-down card from under any of your Tamers, they trash 1 card in their hand.[Your Turn] [Once Per Turn] When your opponent's hand is trashed from or effects trash cards from under your Tamers, this Digimon may digivolve into [Ravemon] or a [DATA SQUAD] trait Digimon card in the trash with the cost reduced by 1.
//! inherited_effect (en): [On Deletion] You may play 1 play cost 5 or lower card with [Avian] or [Bird] in any of its traits or the [DATA SQUAD] trait from your trash without paying the cost.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.4:コスト3
//! 【進化時】Lv.4以下の相手のデジモン1体を消滅させる。その後、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、相手は自身の手札1枚を破棄する。【自分のターン】[ターン1回]相手の手札が破棄されたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンをトラッシュの「レイヴモン」か特徴「セイバーズ」を持つデジモンカードに支払うコスト-1で進化できる。
//! inherited_effect (ja): 【消滅時】自分のトラッシュから、登場コスト5以下の、特徴に「鳥」を含むか特徴「セイバーズ」を持つカード1枚をコストを支払わず登場できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.4:消耗值3【進化時】消滅對方1隻Lv.4以下的數碼寶貝。之後，從最下面廢除1張我方馴獸師下面背面朝上的卡片，對方廢除自身手牌1張。【我方回合】［每回合1次］對方手牌被廢除時、或我方馴獸師下面的卡片因效果被廢除時，此數碼寶貝可以耗費消耗值-1進化成廢卡區中的「鴉神獸」或擁有「拯救隊」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【消滅時】從我方廢卡區中，1張登場消耗值5以下、含有「鳥」特徵或擁有「拯救隊」特徵的卡片不需耗費消耗值即可登場。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.4：费用3
//! 【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，且对方丢弃其1张手牌。
//! 【我方的回合】[每回合1次]当对方的手牌被丢弃时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以将此数码宝贝以需支付的费用-1进化成废弃区中的“渡鸦兽”或拥有“拯救队”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【消灭时】可以从我方的废弃区中，不支付费用登场1张登场费用不高于5，且特征中包含“鸟”或拥有“拯救队”特征的卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7104.
use crate::card_query::catalog::bt26_076 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_076::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let opp = 1 - ctx.controller;
        if ctx.game.hand_len(opp) == 0 {
            return Ok(Outcome::Nothing);
        }
        let indices = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPPONENT)?;
        Ok(Outcome::Sequence(vec![Op::TrashFromHand {
            player: opp,
            indices,
        }]))
    }),
});
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE)?
            .into_iter()
            .map(|iid| Op::Delete { iid })
            .collect())
    },
    next: &PAY,
};
fn evolve(ctx: &ActivationCtx) -> RunResult {
    if !matches!(&ctx.event,Event::HandTrashedByEffect{player,..} if *player!=ctx.controller)
        && !ctx
            .event
            .tamer_stored_trashes()
            .any(|(_, owner)| owner == ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::bt26_076::RESPECT.mode();
    let eligible = |d: LiveCard<'_>| {
        d.is_digimon_card() && (query::RAVEMON.matches(&d) || query::DS.matches(&d))
    };
    let slots = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Trash,
        &mode,
        LineScope::PrintedRequirements,
        None,
        &eligible,
    );
    if slots.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVOLVE, |ctx| {
        let cards = slots
            .iter()
            .filter_map(|i| ctx.game.trash(ctx.controller).get(*i).cloned())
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
            payment: Payment::PrintedCost { discount: 1 },
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static REACT: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| evolve(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-076",
    name: "ヤタガラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MYSTERIOUS_BIRD, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(4),
            cost: 3,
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. Then, by trashing the bottom face-down card from under any of your Tamers, they trash 1 card in their hand.",
                "【進化時】Lv.4以下の相手のデジモン1体を消滅させる。その後、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、相手は自身の手札1枚を破棄する。",
                "【進化時】消滅對方1隻Lv.4以下的數碼寶貝。之後，從最下面廢除1張我方馴獸師下面背面朝上的卡片，對方廢除自身手牌1張。",
                "【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，且对方丢弃其1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's hand is trashed from or effects trash cards from under your Tamers, this Digimon may digivolve into [Ravemon] or a [DATA SQUAD] trait Digimon card in the trash with the cost reduced by 1.",
                "【自分のターン】[ターン1回]相手の手札が破棄されたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンをトラッシュの「レイヴモン」か特徴「セイバーズ」を持つデジモンカードに支払うコスト-1で進化できる。",
                "【我方回合】［每回合1次］對方手牌被廢除時、或我方馴獸師下面的卡片因效果被廢除時，此數碼寶貝可以耗費消耗值-1進化成廢卡區中的「鴉神獸」或擁有「拯救隊」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当对方的手牌被丢弃时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以将此数码宝贝以需支付的费用-1进化成废弃区中的“渡鸦兽”或拥有“拯救队”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 play cost 5 or lower card with [Avian] or [Bird] in any of its traits or the [DATA SQUAD] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、登場コスト5以下の、特徴に「鳥」を含むか特徴「セイバーズ」を持つカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，1張登場消耗值5以下、含有「鳥」特徵或擁有「拯救隊」特徵的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张登场费用不高于5，且特征中包含“鸟”或拥有“拯救队”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        REACT.at(When::OpponentHandTrashedByEffect),
        REACT.at(When::AnyUnderTamerTrashed),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Trash],
                        |d| {
                            d.printed_play_cost().at_most(5)
                                && (query::BIRD.matches(&d) || query::PLAY_DS.matches(&d))
                        },
                        &PLAY,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-076-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-076-BLUE", 5, 7000)
    };
    static STORE: CardDef = CardDef {
        number: "T539-076-STORE",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-076-HOST", 4, 4000)
    };
    static TARGET: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::DATA_SQUAD],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..body("T539-076-TARGET", 6, 9000)
    };
    static LOW: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-076-LOW", 4, 4000)
    };
    static RECRUIT: CardDef = CardDef {
        number: "T539-076-RECRUIT",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::DATA_SQUAD],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TOO_COSTLY: CardDef = CardDef {
        number: "T539-076-COSTLY",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::DATA_SQUAD],
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T539-076-TRASHER",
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
    static SEC: CardDef = CardDef {
        number: "T539-076-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-076-ENEMY", 5, 10000)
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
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
    fn actual_evolution_deletes_before_stored_payment_then_opponent_chooses_and_reactor_evolves_once()
     {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TARGET, &LOW, &STORE, &SEC]);
        for seat in 0..2 {
            for stored in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![HOST.number.into()]),
                        Instance::new(2, vec![STORE.number.into()])
                            .with_stored_facedown(vec![FILL.number.into(); usize::from(stored)]),
                    ];
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[seat].trash = vec![TARGET.number.into()];
                    g.players[1 - seat].hand = vec![LOW.number.into(), FILL.number.into()];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![LOW.number.into()])];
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
                    let mut opponent_choice = false;
                    for _ in 0..64 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().unwrap();
                        let a = if d.prompt.label.as_ref() == Some(OPPONENT.text()) {
                            assert_eq!(d.chooser, 1 - seat);
                            opponent_choice = true;
                            Answer::Indices(vec![1])
                        } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                            Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
                        } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut e, &r, a);
                    }
                    assert_eq!(step, StepResult::Idle);
                    assert!(e.committed().players[1 - seat].battle.is_empty());
                    let paid = stored && accept;
                    assert_eq!(opponent_choice, paid);
                    assert_eq!(
                        e.committed().players[1 - seat].hand.len(),
                        2 - usize::from(paid)
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap()
                            .stored_facedown()
                            .len(),
                        usize::from(stored && !accept)
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack_top()
                            .map(String::as_str),
                        Some(if paid { TARGET.number } else { CARD.number })
                    );
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            7 - 3 * i32::from(paid)
                        } else {
                            -7 + 3 * i32::from(paid)
                        }
                    );
                }
            }
        }
    }
    #[test]
    fn actual_tamer_storage_payment_evolves_with_no_opponent_hand_to_trash() {
        let r = Registry::new(
            [
                "BT26-076", "BT26-072", "BT26-094", "BT26-082", "BT26-036", "BT26-034", "BT26-061",
            ]
            .map(|n| crate::cards::card(n).expect("formal card"))
            .to_vec(),
        );
        for owner in 0..2 {
            for stored in [false, true] {
                let mut g = Game::new();
                g.turn = owner;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = if owner == 0 { 10 } else { -10 };
                g.next_iid = 100;
                for p in &mut g.players {
                    p.deck = vec!["BT26-036".into(); 12];
                    p.security = vec![SecCard::down("BT26-034".into()); 5];
                }
                g.players[owner].battle =
                    vec![
                        Instance::new(1, vec!["BT26-072".into()]),
                        Instance::new(2, vec!["BT26-094".into()])
                            .with_stored_facedown(vec!["BT26-036".into(); usize::from(stored)]),
                    ];
                g.players[owner].hand = vec![CARD.number.into()];
                g.players[owner].trash = vec!["BT26-082".into()];
                g.players[1 - owner].battle = vec![Instance::new(20, vec!["BT26-061".into()])];
                assert!(g.players[1 - owner].hand.is_empty());
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Digivolve {
                        player: owner,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if d.prompt.source.as_deref() == Some("BT26-082")
                        && matches!(
                            d.kind.selection_kind(),
                            DecisionKind::ChooseGrouped { min_total: 0, .. }
                        ) {
                        if matches!(d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else {
                            Answer::Indices(vec![])
                        }
                    } else if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else if let DecisionKind::OrderCards { selected, .. } = &d.kind {
                        Answer::Indices(selected.clone())
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
                assert!(e.committed().players[1 - owner].hand.is_empty());
                assert!(e.committed().players[1 - owner].battle.is_empty());
                assert_eq!(
                    e.committed().players[owner]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .stored_facedown()
                        .len(),
                    0
                );
                assert_eq!(
                    e.committed().players[owner]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .stack_top()
                        .map(String::as_str),
                    Some(if stored { "BT26-082" } else { CARD.number }),
                    "a real under-Tamer payment is an independent trigger when the opponent has no hand"
                );
                assert_eq!(
                    e.committed().players[owner]
                        .trash
                        .iter()
                        .any(|n| n == "BT26-082"),
                    !stored
                );
                assert_eq!(
                    e.committed()
                        .used_counts()
                        .iter()
                        .filter(|((_, card, _), _)| card == CARD.number)
                        .map(|(_, n)| usize::from(*n))
                        .sum::<usize>(),
                    usize::from(stored)
                );
            }
        }
    }
    #[test]
    fn opponent_hand_trash_reactor_is_own_turn_only_and_respects_evolution_lines() {
        let r = Registry::new(vec![&CARD, &FILL, &TARGET, &LOW, &TRASHER, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for valid in [false, true] {
                    let mut g = setup(if own_turn { seat } else { 1 - seat });
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()]),
                        Instance::new(2, vec![TRASHER.number.into()]),
                    ];
                    g.players[1 - seat].hand = vec![FILL.number.into()];
                    g.players[seat].trash =
                        vec![if valid { TARGET.number } else { LOW.number }.into()];
                    let mut e = Engine::new(g, &r);
                    if !own_turn {
                        e = Engine::new(
                            {
                                let mut g = e.committed().clone();
                                g.players[1 - seat].battle =
                                    vec![Instance::new(3, vec![TRASHER.number.into()])];
                                g.players[seat].hand = vec![FILL.number.into()];
                                g
                            },
                            &r,
                        )
                    }
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::ActivateMain {
                            iid: if own_turn { 2 } else { 3 },
                        }),
                    );
                    finish(&mut e, &r, step, true);
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack_top()
                            .map(String::as_str),
                        Some(if own_turn && valid {
                            TARGET.number
                        } else {
                            CARD.number
                        })
                    );
                }
            }
        }
    }
    #[test]
    fn inherited_deletion_can_play_a_qualified_tamer_but_cost_cap_applies_to_every_trait_route() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &BLUE,
            &ENEMY,
            &RECRUIT,
            &TOO_COSTLY,
            &SEC,
        ]);
        for seat in 0..2 {
            for valid in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), BLUE.number.into()],
                )];
                g.players[seat].trash = vec![
                    if valid {
                        RECRUIT.number
                    } else {
                        TOO_COSTLY.number
                    }
                    .into(),
                ];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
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
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number)),
                    valid
                );
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TOO_COSTLY.number))
                );
            }
        }
    }
}
