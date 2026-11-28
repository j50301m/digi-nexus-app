//! EX13-038 Salamon / プロットモン — digimon; green; Lv.3; DP 2000; play cost 3.
//! Form: Rookie; Attribute: Vaccine; Traits: 哺乳類型.
//! Digivolve: [{"colors": ["green"], "cost": 0, "level": 2}].
//! effect (en): [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Leopardmon] in its text and 1 Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits among them to the hand. Return the rest to the bottom of the deck.(Rule) Trait: Has [Beast] Type.
//! inherited_effect (en): [All Turns] All of your suspended Digimon get +1000 DP.
//! security_effect (en): none
//! effect (ja): 【登場時】自分のデッキの上から3枚オープンする。その中の「ドゥフトモン」の記述があるカード1枚と特徴に「獣」を含むデジモンカード1枚を手札に加える。残りはデッキの下に戻す。〈ルール〉特徴:タイプ「獣型」を持つ。
//! inherited_effect (ja): 【お互いのターン】レスト状態の自分のデジモン全てをDP+1000。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「芳香獸」的卡片和1張含有「獸」特徵的數碼寶貝卡加入手牌。其餘卡片放回卡組下面。〈規則〉特徵:擁有「獸型」類型。
//! inherited_effect (zh-Hant): 【雙方回合】我方休息狀態的數碼寶貝全體DP值+1000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“芳香兽”的卡牌和1张特征中包含“兽”的数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! <规则>特征：拥有类型“兽型”。
//! inherited_effect (zh-Hans): 【双方的回合】我方所有休息状态的数码宝贝DP+1000。
//! security_effect (zh-Hans): none
//! Q&A: Q7331.
use crate::card_query::catalog::ex13_038 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_038::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |c| query::LEOPARDMON.matches(c));
            let second =
                revealed_offsets_where(&cards, |c| c.is_digimon_card() && query::BEAST.matches(c));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &cards,
                vec![
                    RevealRoleSpec {
                        label: LEOPARDMON.clone(),
                        groups: vec![RevealGroup::selection(
                            &TEXT_CARD,
                            joint_first_role_cands(&first, &second),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: BEAST.clone(),
                        groups: vec![RevealGroup::selection(&BEAST_CARD, second, (1, 1))],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut chosen = sets.into_iter().flatten().collect::<Vec<_>>();
            chosen.sort_unstable();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-038",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MAMMAL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Leopardmon] in its text and 1 Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ドゥフトモン」の記述があるカード1枚と特徴に「獣」を含むデジモンカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「芳香獸」的卡片和1張含有「獸」特徵的數碼寶貝卡加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“芳香兽”的卡牌和1张特征中包含“兽”的数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] All of your suspended Digimon get +1000 DP.",
                "【お互いのターン】レスト状態の自分のデジモン全てをDP+1000。",
                "【雙方回合】我方休息狀態的數碼寶貝全體DP值+1000。",
                "【双方的回合】我方所有休息状态的数码宝贝DP+1000。",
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
            run: |ctx| reveal(ctx),
        },
    )],
    rule_traits: &["獣型"],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourInstanceMatching(|_, i| i.suspended()),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseCardsSumCapped {
                values,
                cap,
                max_count,
                ..
            } = decision.kind.selection_kind()
            {
                let mut ids = vec![];
                let mut total = 0;
                if accept {
                    for (i, v) in values.iter().enumerate() {
                        if ids.len() >= max_count.unwrap_or(values.len()) {
                            break;
                        }
                        if total + v <= *cap {
                            ids.push(i);
                            total += v;
                        }
                    }
                }
                Answer::Indices(ids)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static TEXT: CardDef = CardDef {
        number: "T540-038-TEXT",
        name: "ドゥフトモン",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static BEAST: CardDef = CardDef {
        traits: &[TypeTrait::BEAST],
        ..body("T540-038-BEAST", "Beast", 3)
    };
    static WATER: CardDef = CardDef {
        traits: &[TypeTrait::SEA_ANIMAL],
        ..body("T540-038-WATER", "Water", 3)
    };
    static TAMER_BEAST: CardDef = CardDef {
        number: "T540-038-TAMER-BEAST",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = body("T540-038-HOST", "Host", 6);
    static OTHER: CardDef = body("T540-038-OTHER", "Other", 4);
    static ACTIVE_ATTACKER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::your_digimon())
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        dp: CardNumber::new(3500),
        ..body("T540-038-ACTIVE-ATTACKER", "Active attacker", 5)
    };
    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(3500),
        ..body("T540-038-ATTACKER", "Attacker", 5)
    };
    #[test]
    fn real_reveal_matches_the_japanese_beast_fragment_and_reserves_an_overlap_to_take_two_cards() {
        let registry = Registry::new(vec![
            &CARD,
            &TEXT,
            &BEAST,
            &WATER,
            &TAMER_BEAST,
            &FILL,
            &SEC,
        ]);
        let cases: [([&CardDef; 3], usize); 7] = [
            ([&FILL, &TEXT, &BEAST], 2),
            ([&FILL, &CARD, &TEXT], 2),
            ([&FILL, &CARD, &FILL], 1),
            ([&FILL, &WATER, &FILL], 0),
            ([&FILL, &TAMER_BEAST, &FILL], 0),
            ([&FILL, &BEAST, &FILL], 1),
            ([&FILL, &TEXT, &FILL], 1),
        ];
        for seat in 0..2 {
            for (cards, count) in cases {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[seat].deck = vec![FILL.number.into(); 8];
                game.players[seat]
                    .deck
                    .extend(cards.iter().rev().map(|c| c.number.into()));
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert_eq!(engine.committed().players[seat].hand.len(), count);
                assert_eq!(engine.committed().players[seat].deck.len(), 11 - count);
            }
        }
    }
    #[test]
    fn the_inherited_aura_changes_real_battles_for_the_suspended_host_and_other_suspended_allies() {
        let registry = Registry::new(vec![&CARD, &HOST, &OTHER, &ATTACKER, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for self_target in [false, true] {
                    let mut game = setup(1 - seat);
                    game.players[seat].battle = vec![
                        Instance::new(
                            1,
                            if inherited {
                                vec![CARD.number.into(), HOST.number.into()]
                            } else {
                                vec![HOST.number.into()]
                            },
                        )
                        .with_suspended(self_target),
                        Instance::new(2, vec![OTHER.number.into()]).with_suspended(true),
                    ];
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![ATTACKER.number.into()])];
                    let target = if self_target { 1 } else { 2 };
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: 20,
                            target: crate::AttackTargetData::Digimon(target),
                        }),
                    );
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == target),
                        inherited
                    );
                    assert_eq!(
                        engine.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20),
                        !inherited
                    );
                }
            }
        }
    }
    #[test]
    fn an_active_ally_receives_no_inherited_dp_aura_in_a_real_security_battle() {
        let registry = Registry::new(vec![&CARD, &HOST, &ACTIVE_ATTACKER, &ATTACKER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                Instance::new(2, vec![ACTIVE_ATTACKER.number.into()]),
            ];
            game.players[1 - seat].security[4] = SecCard::down(ATTACKER.number.into());
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(
                !engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2)
            );
        }
    }
}
