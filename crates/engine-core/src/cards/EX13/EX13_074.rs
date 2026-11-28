//! EX13-074 Rie Kishibe / 岸部リエ — tamer; purple / black; Lv.None; DP None; play cost 4.
//! Form: None; Attribute: None; Traits: CS.
//! Digivolve: [].
//! effect (en): [Start of Your Turn] If you have 2 or less memory, set it to 3.[All Turns] [Once Per Turn] When any of your [Knightmon] text Digimon are played or deleted, by placing 1 such card from your hand or trash under this Tamer, ＜Draw 1＞.[Main] [Once Per Turn] If this Tamer has 3 or more [Knightmon] text cards under it, it may digivolve into [LordKnightmon] in the hand or trash for a digivolution cost of 3, ignoring digivolution requirements.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のターン開始時】メモリーが2以下なら、3にする。【お互いのターン】[ターン1回]「ナイトモン」の記述がある自分のデジモンが登場/消滅したとき、自分の手札/トラッシュから、「ナイトモン」の記述があるカード1枚をこのテイマーの下に置くことで、≪1ドロー≫。【メイン】[ターン1回]このテイマーの下に「ナイトモン」の記述があるカードが3枚以上あるなら、このテイマーを手札/トラッシュの「ロードナイトモン」に進化条件を無視して進化コスト3で進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方回合開始時】若記憶體在2以下，增加至3。【雙方回合】［每回合1次］我方有記載「騎士獸」的數碼寶貝登場/消滅時，從我方手牌/廢卡區中，將1張有記載「騎士獸」的卡片放置在此馴獸師下面，《1抽》。【主要】［每回合1次］若此馴獸師下面有記載「騎士獸」的卡片在3張以上，此馴獸師可以無視進化條件耗費進化消耗值3進化成手牌/廢卡區中的「劍皇獸」。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的回合开始时】若内存值不多于2，则将内存值变为3。
//! 【双方的回合】[每回合1次]当我方记述有“骑士兽”的数码宝贝登场/被消灭时，可从我方的手牌/废弃区中，将1张记述有“骑士兽”的卡牌置于此驯兽师最下方，并《抽1张卡》。
//! 【主要】[每回合1次]若此驯兽师下方有3张或更多记述有“骑士兽”的卡牌，则可以将此驯兽师无视进化条件且支付3费用进化成手牌/废弃区中的“领主骑士兽”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7453, Q7454, Q7455.
use crate::card_query::catalog::ex13_074 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_074::*;

static STORE_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|c| query::EVENT.matches(&c)),
        card_prompt: &PLACE_CARD,
        host: CostPlacementHost::This,
        cards: CostTamerCards::FaceUp(CostCardSources::HandOrTrash),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
static PLAYED_DELETED: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Always,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        ctx.event.digimon_plays().any(|p| {
            p.player == ctx.controller
                && p.facts
                    .as_ref()
                    .is_some_and(|f| query::EVENT.matches_event(f))
        }) || ctx.event.deletions().iter().any(|d| {
            d.owner == ctx.controller
                && d.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && query::EVENT.matches_event(f))
        })
    })),
    stages: &STORE_STAGE,
};
fn ready(ctx: &Ctx) -> bool {
    ctx.self_iid
        .as_ref()
        .and_then(|host| ctx.game.instance(host))
        .is_some_and(|i| {
            i.under_cards(ctx.registry)
                .filter(|(_, c)| query::STORED.matches(c))
                .count()
                >= 3
        })
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ready(ctx) {
        return Ok(Outcome::Nothing);
    }
    let mode = crate::effect_evolution::catalog::ex13_074::IGNORE_ALL.mode();
    let mut candidates = Vec::new();
    for zone in [CardZone::Hand, CardZone::Trash] {
        for index in ctx.effect_digivolve_candidates(
            &host,
            zone,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|c| c.is_digimon_card() && c.matches_name(&query::LORD),
        ) {
            candidates.push(if zone == CardZone::Hand {
                SelectionSource::Hand(index)
            } else {
                SelectionSource::Trash(index)
            });
        }
    }
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVOLVE, |ctx| {
        let selected = ctx
            .choose_card_sources_prompt(&candidates, (1, 1), &EVOLVE)?
            .into_iter()
            .next();
        let op = match selected {
            Some(SelectedSource::Hand(hand_index)) => Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: host,
                hand_index,
                payment: Payment::Specified(3),
                requirements: mode,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            Some(SelectedSource::Trash(trash_index)) => Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: host,
                trash_index,
                payment: Payment::Specified(3),
                requirements: mode,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-074",
    name: "岸部リエ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Knightmon] text Digimon are played or deleted, by placing 1 such card from your hand or trash under this Tamer, ＜Draw 1＞.",
                "【お互いのターン】[ターン1回]「ナイトモン」の記述がある自分のデジモンが登場/消滅したとき、自分の手札/トラッシュから、「ナイトモン」の記述があるカード1枚をこのテイマーの下に置くことで、≪1ドロー≫。",
                "【雙方回合】［每回合1次］我方有記載「騎士獸」的數碼寶貝登場/消滅時，從我方手牌/廢卡區中，將1張有記載「騎士獸」的卡片放置在此馴獸師下面，《1抽》。",
                "【双方的回合】[每回合1次]当我方记述有“骑士兽”的数码宝贝登场/被消灭时，可从我方的手牌/废弃区中，将1张记述有“骑士兽”的卡牌置于此驯兽师最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] If this Tamer has 3 or more [Knightmon] text cards under it, it may digivolve into [LordKnightmon] in the hand or trash for a digivolution cost of 3, ignoring digivolution requirements.",
                "【メイン】[ターン1回]このテイマーの下に「ナイトモン」の記述があるカードが3枚以上あるなら、このテイマーを手札/トラッシュの「ロードナイトモン」に進化条件を無視して進化コスト3で進化できる。",
                "【主要】［每回合1次］若此馴獸師下面有記載「騎士獸」的卡片在3張以上，此馴獸師可以無視進化條件耗費進化消耗值3進化成手牌/廢卡區中的「劍皇獸」。",
                "【主要】[每回合1次]若此驯兽师下方有3张或更多记述有“骑士兽”的卡牌，则可以将此驯兽师无视进化条件且支付3费用进化成手牌/废弃区中的“领主骑士兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[4],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.memory_for(ctx.controller) <= 2 {
                        Outcome::Sequence(vec![Op::SetMemory {
                            player: ctx.controller,
                            value: 3,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            },
        ),
        PLAYED_DELETED.at(When::WhenPlayed),
        PLAYED_DELETED.at(When::OnAnyDeletion),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(ready)),
                run: evolve,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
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
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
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
            } else if let DecisionKind::ChooseReaction { options } = decision.kind.selection_kind()
            {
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
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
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

    const KNIGHT: CardDef = CardDef {
        play_cost: CardNumber::new(0),
        ..body("T541-074-KNIGHT", "ナイトモン", 3)
    };
    static WRONG: CardDef = CardDef {
        number: "T541-074-WRONG",
        name: "Other",
        ..KNIGHT
    };
    static PLAYED_TAMER: CardDef = CardDef {
        number: "T541-074-PLAYED-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..KNIGHT
    };
    const FEE: CardDef = CardDef {
        number: "T541-074-FEE",
        card_type: CardType::Tamer,
        name: "ナイトモンの記述",
        ..CardDef::EMPTY
    };
    static WRONG_FEE: CardDef = CardDef {
        number: "T541-074-WRONG-FEE",
        name: "Other",
        ..FEE
    };
    static OLD: CardDef = CardDef {
        number: "T541-074-OLD",
        name: "ナイトモンの古い記述",
        ..FEE
    };
    static PLAY_SELF: CardDef = CardDef {
        number: "T541-074-PLAY-SELF",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAY_OTHER: CardDef = CardDef {
        number: "T541-074-PLAY-OTHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: 1 - ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DELETE3: CardDef = CardDef {
        number: "T541-074-DELETE3",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::your_digimon().max_level(3))
                            .into_iter()
                            .map(|iid| Op::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn q7454_actual_play_on_either_turn_places_only_a_matching_loose_card_at_the_bottom_then_draws()
    {
        for played in [&KNIGHT, &WRONG, &PLAYED_TAMER] {
            for fee in [&FEE, &WRONG_FEE] {
                let registry = Registry::new(vec![
                    &CARD,
                    played,
                    fee,
                    &OLD,
                    &PLAY_SELF,
                    &PLAY_OTHER,
                    &FILL,
                    &SEC,
                ]);
                for seat in 0..2 {
                    for opponent_turn in [false, true] {
                        for own in [false, true] {
                            for trash in [false, true] {
                                for accept in [false, true] {
                                    let actor = if opponent_turn { 1 - seat } else { seat };
                                    let player = if own { seat } else { 1 - seat };
                                    let driver = if player == actor {
                                        &PLAY_SELF
                                    } else {
                                        &PLAY_OTHER
                                    };
                                    let mut g = setup(actor);
                                    g.players[seat].battle = vec![Instance::new(
                                        9,
                                        vec![OLD.number.into(), CARD.number.into()],
                                    )];
                                    g.players[actor]
                                        .battle
                                        .push(Instance::new(8, vec![driver.number.into()]));
                                    g.players[player].hand = vec![played.number.into()];
                                    if trash {
                                        g.players[seat].trash = vec![fee.number.into()]
                                    } else {
                                        g.players[seat].hand.push(fee.number.into())
                                    }
                                    let mut e = Engine::new(g, &registry);
                                    let step = input(
                                        &mut e,
                                        &registry,
                                        Ok(Action::ActivateMain { iid: 8 }),
                                    );
                                    finish(&mut e, &registry, step, accept);
                                    let stored = own
                                        && played.number == KNIGHT.number
                                        && fee.number == FEE.number
                                        && accept;
                                    let rie = e.committed().players[seat]
                                        .battle
                                        .iter()
                                        .find(|i| i.iid == 9)
                                        .unwrap();
                                    assert_eq!(
                                        rie.stack().len(),
                                        if stored { 3 } else { 2 },
                                        "seat{seat} opponent{opponent_turn} own{own} trash{trash} accept{accept} {} {}",
                                        played.number,
                                        fee.number
                                    );
                                    if stored {
                                        assert_eq!(
                                            rie.stack().first().map(String::as_str),
                                            Some(FEE.number)
                                        );
                                        assert_eq!(
                                            rie.stack().get(1).map(String::as_str),
                                            Some(OLD.number)
                                        );
                                    }
                                    assert_eq!(
                                        e.committed().players[seat].deck.len(),
                                        24 - usize::from(stored)
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn one_shared_play_deletion_activation_is_spent_only_after_a_real_payment() {
        let registry = Registry::new(vec![&CARD, &KNIGHT, &FEE, &DELETE3, &FILL, &SEC]);
        for seat in 0..2 {
            for first in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(9, vec![CARD.number.into()]),
                    Instance::new(8, vec![DELETE3.number.into()]),
                ];
                g.players[seat].hand =
                    vec![KNIGHT.number.into(), FEE.number.into(), FEE.number.into()];
                let mut e = Engine::new(g, &registry);
                let step = input(
                    &mut e,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &registry, step, first);
                let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
                finish(&mut e, &registry, step, true);
                assert_eq!(e.committed().players[seat].deck.len(), 23);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 9)
                        .unwrap()
                        .stack()
                        .len(),
                    2
                );
            }
        }
    }
    static DELETE4: CardDef = CardDef {
        number: "T541-074-DELETE4",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::your_digimon().min_level(4).max_level(4))
                            .into_iter()
                            .map(|iid| Op::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static U3: CardDef = CardDef {
        ..body("T541-074-U3", "Under", 3)
    };
    static U4: CardDef = CardDef {
        ..body("T541-074-U4", "Middle", 4)
    };
    static U5: CardDef = CardDef {
        ..body("T541-074-U5", "Top", 5)
    };
    #[test]
    fn q7455_storing_the_actual_deleted_gladimon_first_cancels_its_old_pending_on_deletion_effect()
    {
        let gladi = &crate::cards::card_ex13_052::CARD;
        let registry = Registry::new(vec![
            &CARD, gladi, &DELETE4, &OLD, &U3, &U4, &U5, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for rie_first in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(9, vec![OLD.number.into(), CARD.number.into()]),
                    Instance::new(1, vec![gladi.number.into()]),
                    Instance::new(8, vec![DELETE4.number.into()]),
                ];
                g.players[1 - seat].battle = vec![Instance::new(
                    20,
                    vec![U3.number.into(), U4.number.into(), U5.number.into()],
                )];
                let mut e = Engine::new(g, &registry);
                let mut step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
                let mut chose = false;
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let choice = if let DecisionKind::ChoosePendingEffect { options } =
                        d.kind.selection_kind()
                    {
                        let preferred = if rie_first { CARD.number } else { gladi.number };
                        let at = options
                            .iter()
                            .position(|o| o.card == preferred)
                            .unwrap_or(0);
                        if !chose {
                            assert_eq!(options[at].card, preferred);
                            chose = true;
                        }
                        Answer::Number(at as i32)
                    } else if let DecisionKind::ChooseReaction { options } = d.kind.selection_kind()
                    {
                        Answer::Number(options.len() as i32)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &registry, choice);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(chose);
                let rie = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 9)
                    .unwrap();
                assert_eq!(rie.stack(), [gladi.number, OLD.number, CARD.number]);
                assert_eq!(
                    e.committed().players[1 - seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(if rie_first { U5.number } else { U4.number })
                );
                assert_eq!(e.committed().players[seat].deck.len(), 23);
            }
        }
    }
    static WRONG_LORD: CardDef = CardDef {
        ..body("T541-074-WRONG-LORD", "ロードナイトモンX抗体", 6)
    };
    #[test]
    fn actual_main_evolves_only_this_tamer_with_three_matching_under_cards_into_exact_lord_from_hand_or_trash_for_three()
     {
        let lord = &crate::cards::card_ex13_064::CARD;
        for target in [lord, &WRONG_LORD] {
            let registry = Registry::new(vec![&CARD, &FEE, &WRONG_FEE, target, &FILL, &SEC]);
            for seat in 0..2 {
                for trash in [false, true] {
                    for count in [2, 3, 4] {
                        for all_matching in [false, true] {
                            let mut g = setup(seat);
                            let mut stack = vec![FEE.number.into(); count];
                            if !all_matching {
                                stack[0] = WRONG_FEE.number.into()
                            }
                            stack.push(CARD.number.into());
                            g.players[seat].battle = vec![Instance::new(9, stack)];
                            if trash {
                                g.players[seat].trash = vec![target.number.into()]
                            } else {
                                g.players[seat].hand = vec![target.number.into()]
                            }
                            let action = Action::ActivateMain { iid: 9 };
                            let declared = count - usize::from(!all_matching) >= 3;
                            let can = declared && target.number == lord.number;
                            assert_eq!(
                                crate::legal_actions(&g, &registry)
                                    .unwrap()
                                    .contains(&action),
                                declared
                            );
                            if declared {
                                let mut e = Engine::new(g, &registry);
                                let step = input(&mut e, &registry, Ok(action));
                                finish(&mut e, &registry, step, true);
                                let result = &e.committed().players[seat].battle[0];
                                assert_eq!(result.iid, 9);
                                assert_eq!(result.stack().len(), count + 1 + usize::from(can));
                                assert_eq!(
                                    result.stack_top().map(String::as_str),
                                    Some(if can { lord.number } else { CARD.number })
                                );
                                assert_eq!(
                                    crate::memory_from(e.committed(), seat),
                                    if can { 7 } else { 10 }
                                );
                                assert_eq!(
                                    e.committed().players[seat].deck.len(),
                                    24 - usize::from(can)
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn real_turn_opening_sets_low_memory_to_three_only_on_the_owners_turn() {
        let registry = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                for memory in [0, 2, 3, 5] {
                    let actor = if own { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.phase = Phase::Unsuspend;
                    g.memory = if actor == 0 { memory } else { -memory };
                    g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                    finish(&mut e, &registry, step, false);
                    assert_eq!(
                        crate::memory_from(e.committed(), seat),
                        if own { memory.max(3) } else { -memory }
                    );
                }
            }
        }
    }
    #[test]
    fn a_real_security_attack_plays_this_tamer_without_paying() {
        let registry = Registry::new(vec![&CARD, &KNIGHT, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![KNIGHT.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert_eq!(e.committed().players[seat].battle.len(), 1);
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(crate::memory_from(e.committed(), 1 - seat), 10);
        }
    }
    #[test]
    fn the_main_activation_only_appears_after_the_third_public_matching_card_is_stored() {
        let lord = &crate::cards::card_ex13_064::CARD;
        let registry = Registry::new(vec![&CARD, &FEE, &KNIGHT, lord, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                9,
                vec![FEE.number.into(), FEE.number.into(), CARD.number.into()],
            )];
            g.players[seat].hand =
                vec![KNIGHT.number.into(), FEE.number.into(), lord.number.into()];
            let action = Action::ActivateMain { iid: 9 };
            assert!(
                !crate::legal_actions(&g, &registry)
                    .unwrap()
                    .contains(&action)
            );
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert!(
                crate::legal_actions(e.committed(), &registry)
                    .unwrap()
                    .contains(&action)
            );
            let step = input(&mut e, &registry, Ok(action));
            finish(&mut e, &registry, step, true);
            assert_eq!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 9)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(lord.number)
            );
            assert_eq!(crate::memory_from(e.committed(), seat), 7);
            assert_eq!(e.committed().players[seat].deck.len(), 22);
        }
    }
    #[test]
    fn formal_knightmon_can_free_play_rie_as_a_text_card_but_the_digimon_aura_still_excludes_her() {
        let knight = &crate::cards::card_ex13_058::CARD;
        let registry = Registry::new(vec![&CARD, knight, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![knight.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, true);
            let rie = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
                .unwrap()
                .iid;
            assert!(e.committed().players[seat].hand.is_empty());
            assert_eq!(crate::memory_from(e.committed(), seat), 10);
            let step = input(&mut e, &registry, Ok(Action::Pass));
            finish(&mut e, &registry, step, false);
            for kw in [Property::Reboot, Property::Blocker] {
                assert!(crate::has_keyword(e.committed(), &registry, 1, kw));
                assert!(!crate::has_keyword(e.committed(), &registry, rie, kw));
            }
        }
    }
}
