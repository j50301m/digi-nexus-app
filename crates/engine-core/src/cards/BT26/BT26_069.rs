//! BT26-069 Dobermon / ドーベルモン — digimon; purple; Lv.4; DP 6000; play cost 5.
//! Form: 成熟期; Attribute: ワクチン種; Traits: 魔獣型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["purple"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! When this card is trashed from the hand, if your hand has 5 or fewer cards, ＜Draw 1＞.[On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 level 4 or lower Digimon.
//! inherited_effect (en): [Your Turn] [Once Per Turn] When your hand is trashed from, this [Titan] trait Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the cost reduced by 1.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.3:コスト2
//! このカードが手札から破棄されたとき、自分の手札が5枚以下なら、≪1ドロー≫。【登場時】【進化時】自分の手札1枚を破棄することで、Lv.4以下のデジモン1体を消滅させる。
//! inherited_effect (ja): 【自分のターン】[ターン1回]自分の手札が破棄されたとき、特徴「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴「タイタン族」を持つデジモンカードに支払うコスト-1で進化できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.3:消耗值2這張卡片從手牌中被廢除時，若我方手牌在5張卡片以下，《1抽》。【登場時】【進化時】廢除我方手牌1張，並消滅1隻Lv.4以下的數碼寶貝。
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］我方手牌被廢除時，擁有「泰坦族」特徵的此數碼寶貝可以耗費消耗值-1進化成廢卡區中的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.3：费用2
//! 当此卡牌从手牌中被丢弃时，若我方持有的手牌不多于5张，则《抽1张卡》。
//! 【登场时】【进化时】可丢弃我方的1张手牌，并消灭1只等级不高于Lv.4的数码宝贝。
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当我方的手牌被丢弃时，可以将拥有“泰坦族”特征的此数码宝贝以需支付的费用-1进化成废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7090, Q7091.
use crate::card_query::catalog::bt26_069 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_069::*;
fn self_trashed_draw(ctx: &Ctx) -> RunResult {
    if !matches!(&ctx.event,Event::HandTrashedByEffect{player,..} if *player==ctx.controller)
        || ctx.game.hand_len(ctx.controller) > 5
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}
static DELETE_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let target = ctx.pick_digimon_prompt(Filter::any_digimon().max_level(4), false, &DELETE)?;
        Ok(ops_or_nothing(
            target.map(|iid| Op::Delete { iid }).into_iter().collect(),
        ))
    }),
});
fn evolve(ctx: &ActivationCtx) -> RunResult {
    if !matches!(&ctx.event,Event::HandTrashedByEffect{player,..} if *player==ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx.self_iid.clone().filter(|host| {
        top_card_def(ctx.game, ctx.registry, host.clone())
            .is_some_and(|d| d.is_digimon() && query::HOST_TITAN.matches(&d))
    }) else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::bt26_069::INHERITED.mode();
    let eligible = |d: LiveCard<'_>| {
        d.is_digimon_card() && (query::TITAMON.matches(&d) || query::INTO_TITAN.matches(&d))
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
    ctx.activate_selection(&INH_GATE, |ctx| {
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
            payment: Payment::PrintedCost { discount: 1 },
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-069",
    name: "ドーベルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::DARK_ANIMAL, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the hand, if your hand has 5 or fewer cards, ＜Draw 1＞.",
                "このカードが手札から破棄されたとき、自分の手札が5枚以下なら、≪1ドロー≫。",
                "這張卡片從手牌中被廢除時，若我方手牌在5張卡片以下，《1抽》。",
                "当此卡牌从手牌中被丢弃时，若我方持有的手牌不多于5张，则《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 level 4 or lower Digimon.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、Lv.4以下のデジモン1体を消滅させる。",
                "【登場時】【進化時】廢除我方手牌1張，並消滅1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并消灭1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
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
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_draw(ctx),
            },
        ),
        Effect::staged(
            When::OnPlayOrDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_STAGE,
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| evolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn plain(number: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = plain("T539-069-FILL", 3, 1000);
    static FOE4: CardDef = plain("T539-069-FOE4", 4, 7000);
    static FOE5: CardDef = plain("T539-069-FOE5", 5, 7000);
    static SOURCE: CardDef = plain("T539-069-SOURCE", 3, 1000);
    static SEC: CardDef = CardDef {
        number: "T539-069-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static TRASH_TWO: CardDef = CardDef {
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
                        indices: vec![0, 1],
                    }]))
                },
            },
        )],
        ..plain("T539-069-TRASH", 5, 7000)
    };
    static ATTACKER: CardDef = CardDef {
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
        ..plain("T539-069-ATTACKER", 5, 7000)
    };
    fn game(seat: Pid) -> Game {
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
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        target: Option<crate::Iid>,
    ) {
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
            } else if let (Some(target), DecisionKind::ChooseDigimon { options, .. }) =
                (target, d.kind.selection_kind())
            {
                if options.contains(&target) {
                    Answer::Iids(vec![target])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                }
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn q7091_two_trashed_copies_recheck_the_hand_cap_when_each_activates() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC, &TRASH_TWO]);
        for seat in 0..2 {
            for remain in [4, 5, 6] {
                let mut g = game(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![TRASH_TWO.number.into()])];
                g.players[seat].hand = vec![CARD.number.into(), CARD.number.into()];
                g.players[seat]
                    .hand
                    .extend(vec![FILL.number.into(); remain]);
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                finish(&mut e, &r, step, true, None);
                let drawn = match remain {
                    4 => 2,
                    5 => 1,
                    _ => 0,
                };
                assert_eq!(e.committed().players[seat].hand.len(), remain + drawn);
                assert_eq!(e.committed().players[seat].deck.len(), 12 - drawn);
                assert_eq!(
                    e.committed().players[seat]
                        .trash
                        .iter()
                        .filter(|c| c.number() == CARD.number)
                        .count(),
                    2
                );
            }
        }
    }
    #[test]
    fn play_and_evolution_pay_before_deleting_either_sides_lv4_and_can_decline() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC, &SOURCE, &FOE4, &FOE5]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for accept in [false, true] {
                    for own in [false, true] {
                        let mut g = game(seat);
                        g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                        if evolve {
                            g.players[seat].battle =
                                vec![Instance::new(1, vec![SOURCE.number.into()])];
                        }
                        let owner = if own { seat } else { 1 - seat };
                        g.players[owner]
                            .battle
                            .push(Instance::new(20, vec![FOE4.number.into()]));
                        g.players[1 - seat]
                            .battle
                            .push(Instance::new(21, vec![FOE5.number.into()]));
                        let mut e = Engine::new(g, &r);
                        let a = if evolve {
                            Action::Digivolve {
                                player: seat,
                                hand_idx: 0,
                                target: 1,
                            }
                        } else {
                            Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }
                        };
                        let step = input(&mut e, &r, Ok(a));
                        finish(&mut e, &r, step, accept, Some(20));
                        assert_eq!(
                            e.committed().players[owner]
                                .battle
                                .iter()
                                .any(|i| i.iid == 20),
                            !accept
                        );
                        assert!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 21)
                        );
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            1 + usize::from(evolve) - usize::from(accept)
                        );
                        let cost = if evolve { 2 } else { 5 };
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 { 10 - cost } else { -10 + cost }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn q7090_inherited_evolution_into_formal_p209_cannot_gain_a_late_alliance() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &SEC,
            &ATTACKER,
            &FOE5,
            &crate::cards::card_p_209::CARD,
        ]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = game(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), ATTACKER.number.into()]),
                    Instance::new(2, vec![FOE5.number.into()]),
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
                finish(&mut e, &r, step, accept, None);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(if accept { "P-209" } else { ATTACKER.number })
                );
                assert!(!e.committed().players[seat].battle[1].suspended);
                assert_eq!(e.committed().players[1 - seat].security.len(), 4);
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        10 - 2 * i32::from(accept)
                    } else {
                        -10 + 2 * i32::from(accept)
                    }
                );
            }
        }
    }
}
