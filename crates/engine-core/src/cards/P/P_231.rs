//! P-231 ユニークエンブレム：不可視の不可侵 — option; black; play 2; Lv None; DP None.
//! Form: None; Attribute: None; Traits: リベレイター.
//! Digivolve: [].
//! effect: 【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「サイボーグ型」/「マシーン型」を持つデジモンカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。【自分のターン】自分の「アルテア」が登場したとき、≪ディレイ≫。・自分のデジモン1体を手札の特徴に「リベレイター」を持つLv.6以下のカードに支払う進化コスト-3で進化できる。
//! security_effect: 【セキュリティ】このカードの【メイン】効果を発揮する。
use crate::card_query::catalog::p_231 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_231::*;

fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |d| {
                d.is_digimon_card() && (query::FIRST_0.matches(d) || query::FIRST_1.matches(d))
            });
            let second = revealed_offsets_where(&cards, |d| query::LIBERATOR.matches(d));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &cards,
                vec![
                    RevealRoleSpec {
                        label: FIRST.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_FIRST.clone()),
                            eligible: joint_first_role_cands(&first, &second),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: SECOND.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SECOND.clone()),
                            eligible: second,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &WINDOW,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(sets.into_iter().flatten().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}
fn trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|m| {
        m.receipt().player == ctx.controller
            && m.receipt()
                .facts
                .as_ref()
                .is_some_and(|facts| facts.matches_name(&query::TAMER))
    })
}
fn evolve(ctx: &Ctx) -> RunResult {
    let mode = crate::effect_evolution::catalog::p_231::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 3 };
    let mut pairs = Vec::new();
    for host in ctx.all_digimons(Filter::your_digimon()) {
        for &zone in &[CardZone::Hand] {
            for index in ctx.effect_digivolve_candidates(
                &host,
                zone,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| d.is_level_at_most(6) && query::EVOLUTION.matches(&d),
            ) {
                let allowed = match zone {
                    CardZone::Hand => {
                        ctx.printed_hand_digivolution_payment_allows(&host, index, &payment)
                    }
                    CardZone::Trash => {
                        ctx.trash_digivolution_payment_allows(&host, index, &payment)
                    }
                    _ => false,
                };
                if allowed {
                    pairs.push((host.clone(), zone, index));
                }
            }
        }
    }
    let hosts = pairs
        .iter()
        .map(|(h, _, _)| h.clone())
        .fold(Vec::new(), |mut v, h| {
            if !v.contains(&h) {
                v.push(h);
            }
            v
        });
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 0, 1, &HOST)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let pairs: Vec<_> = pairs.into_iter().filter(|(h, _, _)| h == &host).collect();
    let options = pairs
        .iter()
        .filter_map(|(_, zone, index)| match zone {
            CardZone::Hand => ctx.game.own_hand().get(*index).cloned(),
            CardZone::Trash => ctx.game.trash(ctx.controller).get(*index).cloned(),
            _ => None,
        })
        .collect();
    let Some((_, zone, index)) = ctx
        .pick_from_cards_prompt(options, 1, 1, &EVOLVE)?
        .first()
        .and_then(|i| pairs.get(*i))
    else {
        return Ok(Outcome::Nothing);
    };
    let op = match zone {
        CardZone::Hand => Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index: *index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        _ => Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: host,
            trash_index: *index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
    };
    Ok(Outcome::Sequence(vec![op]))
}
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| evolve(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "P-231",
    name: "ユニークエンブレム：不可視の不可侵",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    traits: &[TypeTrait::LIBERATOR],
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 [Cyborg] or [Machine] trait Digimon card and 1 [LIBERATOR] trait card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「サイボーグ型」/「マシーン型」を持つデジモンカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「生化型」/「機械型」特徵的數碼寶貝卡和1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“改造型”/“机械型”特征的数码宝贝卡牌和1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。\n",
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
                "[Your Turn] When any of your [Altea]s are played, ＜Delay＞.・1 of your Digimon may digivolve into a level 6 or lower [LIBERATOR] trait card in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】自分の「アルテア」が登場したとき、≪ディレイ≫。・自分のデジモン1体を手札の特徴に「リベレイター」を持つLv.6以下のカードに支払う進化コスト-3で進化できる。",
                "【我方回合】我方的「阿爾提亞」登場時，《延遲》。・我方1隻數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「界放者」特徵Lv.6以下的卡片。",
                "【我方的回合】当我方的“阿尔迪亚”登场时，《延迟》。\n·可以将我方1只数码宝贝以需支付的进化费用-3进化成手牌中拥有“界放者”特征且等级不高于Lv.6的卡牌。",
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
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
            When::WhenTamerPlayed,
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
                match kind.selection_kind() {
                    DecisionKind::ChooseRevealedRoles { roles, .. } => {
                        let mut taken = Vec::new();
                        let sets = roles
                            .iter()
                            .map(|role| {
                                assert_eq!(
                                    role.groups.len(),
                                    1,
                                    "owned reveal has one requirement per role"
                                );
                                let group = &role.groups[0];
                                let remaining = group
                                    .eligible
                                    .iter()
                                    .copied()
                                    .filter(|i| !taken.contains(i))
                                    .collect::<Vec<_>>();
                                let picks = remaining
                                    .into_iter()
                                    .take(usize::from(group.min.min(group.max)))
                                    .collect::<Vec<_>>();
                                taken.extend(picks.iter().copied());
                                picks
                            })
                            .collect();
                        Answer::RoleIndices(sets)
                    }
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(
                        constraints
                            .complete_order(selected, selected)
                            .expect("explicit complete displayed order"),
                    ),
                    _ => crate::card_test_choices::first_complete_selection(kind),
                }
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static BOTH: CardDef = CardDef {
        number: "T537-L-BOTH",
        name: "Both",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::CYBORG, TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-L-TAMER",
        name: "アルテア",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T537-L-EVO",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::LIBERATOR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &BOTH, &TAMER, &EVOLUTION])
    }
    #[test]
    fn reveal_selects_distinct_copies_and_places_option() {
        let r = registry();
        let mut g = setup();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![BOTH.number.into()]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            BOTH.number.into(),
            BOTH.number.into(),
            BOTH.number.into(),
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
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .all(|c| c == BOTH.number)
        );
        assert_eq!(e.committed().players[0].deck.len(), 2);
        assert_eq!(e.committed().players[0].battle.len(), 2);
    }
    #[test]
    fn reveal_never_reuses_one_physical_card_for_both_groups() {
        let r = registry();
        let mut g = setup();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![BOTH.number.into()]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            FILL.number.into(),
            FILL.number.into(),
            BOTH.number.into(),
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
        assert_eq!(e.committed().players[0].hand, vec![BOTH.number.to_string()]);
        assert_eq!(e.committed().players[0].battle.len(), 2);
    }
    #[test]
    fn named_tamer_play_triggers_delay_then_normal_cost_discount() {
        for accept in [false, true] {
            let r = registry();
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![BOTH.number.into()]),
                Instance::new(2, vec![CARD.number.into()]).with_effect_placement(),
            ];
            g.players[0].hand = vec![TAMER.number.into(), EVOLUTION.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number),
                accept
            );
            assert_eq!(e.committed().memory, if accept { 8 } else { 9 });
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(if accept {
                    EVOLUTION.number
                } else {
                    BOTH.number
                })
            );
        }
    }
    #[test]
    fn newly_placed_option_does_not_offer_delay_on_the_same_turn() {
        let r = registry();
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![BOTH.number.into()]),
            Instance::new(2, vec![CARD.number.into()])
                .with_effect_placement()
                .with_entered_turn(5),
        ];
        g.players[0].hand = vec![TAMER.number.into(), EVOLUTION.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        finish(&mut e, &r, step, true);
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(BOTH.number)
        );
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = registry();
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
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
    }

    static LONG_FIRST_0: CardDef = CardDef {
        number: "T537-L-LONG-FIRST-0",
        name: "Long first trait 0",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        rule_traits: &["サイボーグ型追加"],
        ..CardDef::EMPTY
    };
    static LONG_FIRST_1: CardDef = CardDef {
        number: "T537-L-LONG-FIRST-1",
        name: "Long first trait 1",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        rule_traits: &["マシーン型追加"],
        ..CardDef::EMPTY
    };
    #[test]
    fn reveal_rejects_longer_trait_words_while_exact_cards_remain_selectable() {
        for wrong in [&LONG_FIRST_0, &LONG_FIRST_1] {
            let r = Registry::new(vec![&CARD, &FILL, &BOTH, &TAMER, &EVOLUTION, wrong]);
            let mut g = setup();
            g.players[0].battle = vec![Instance::new(1, vec![BOTH.number.into()])];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![
                FILL.number.into(),
                BOTH.number.into(),
                BOTH.number.into(),
                wrong.number.into(),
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
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[0].hand,
                vec![BOTH.number.to_string(), BOTH.number.to_string()]
            );
            assert!(
                e.committed().players[0]
                    .deck
                    .iter()
                    .any(|c| c == wrong.number)
            );
        }
    }
    static LONG_EVOLUTION: CardDef = CardDef {
        number: "T537-L-LONG-EVO",
        name: "Long evolution trait",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        rule_traits: &["リベレイター追加"],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn paid_delay_rejects_a_longer_liberator_word_without_skipping_its_cost() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &BOTH,
            &TAMER,
            &EVOLUTION,
            &LONG_EVOLUTION,
        ]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![BOTH.number.into()]),
            Instance::new(2, vec![CARD.number.into()]).with_effect_placement(),
        ];
        g.players[0].hand = vec![TAMER.number.into(), LONG_EVOLUTION.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step, true);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(BOTH.number)
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec![LONG_EVOLUTION.number.to_string()]
        );
        assert_eq!(e.committed().memory, 9);
    }
}
