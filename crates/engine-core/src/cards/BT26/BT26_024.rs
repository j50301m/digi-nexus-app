//! BT26-024 Tinkermon / ティンカーモン — digimon; yellow; Lv.3; DP 2000; play cost 3.
//! Form: 成長期; Attribute: ウィルス種; Traits: 妖精型 / WG.
//! Digivolve: [{"colors": ["yellow", "green"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[WG] trait: Cost 0
//! [Your Turn] When any of your other Digimon with the [Vegetation], [Fairy] or [WG] trait are played, this Digimon may digivolve into a Digimon card with the [Vegetation], [Fairy] or [WG] trait in the hand without paying the cost.
//! inherited_effect (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「WG」を持つLv.2:コスト0
//! 【自分のターン】特徴「植物型」/「妖精型」/「WG」を持つ他の自分のデジモンが登場したとき、このデジモンを手札の特徴「植物型」/「妖精型」/「WG」を持つデジモンカードにコストを支払わず進化できる。
//! inherited_effect (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「WG」特徵Lv.2:消耗值0【我方回合】我方其他擁有「植物型」/「妖精型」/「WG」特徵的數碼寶貝登場時，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「植物型」/「妖精型」/「WG」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“WG”特征的Lv.2：费用0
//! 【我方的回合】当我方拥有“植物型”/“妖精型”/“WG”特征的其它数码宝贝登场时，可以不支付费用将此数码宝贝进化成手牌中拥有“植物型”/“妖精型”/“WG”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_024 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_024::*;
fn matches(d: &impl CardTraits) -> bool {
    query::VEGETATION.matches(d) || query::FAIRY.matches(d) || query::WG.matches(d)
}
fn trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let receipt = play.receipt();
        receipt.player == ctx.controller
            && Some(receipt.iid.clone()) != ctx.self_iid
            && top_card_def(ctx.game, ctx.registry, &receipt.iid).is_some_and(|d| matches(&d))
    })
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::bt26_024::RESPECT.mode();
    let candidates = ctx.effect_digivolve_candidates(
        &target,
        CardZone::Hand,
        &mode,
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && matches(&d),
    );
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let cards = candidates
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        Ok(ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| candidates.get(*i))
            .map_or(Outcome::Nothing, |index| {
                Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target,
                    hand_index: *index,
                    payment: Payment::WithoutPaying,
                    requirements: mode,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }])
            }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-024",
    name: "ティンカーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::FAIRY, TypeTrait::WG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["WG"],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your other Digimon with the [Vegetation], [Fairy] or [WG] trait are played, this Digimon may digivolve into a Digimon card with the [Vegetation], [Fairy] or [WG] trait in the hand without paying the cost.",
                "【自分のターン】特徴「植物型」/「妖精型」/「WG」を持つ他の自分のデジモンが登場したとき、このデジモンを手札の特徴「植物型」/「妖精型」/「WG」を持つデジモンカードにコストを支払わず進化できる。",
                "【我方回合】我方其他擁有「植物型」/「妖精型」/「WG」特徵的數碼寶貝登場時，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「植物型」/「妖精型」/「WG」特徵的數碼寶貝卡。",
                "【我方的回合】当我方拥有“植物型”/“妖精型”/“WG”特征的其它数码宝贝登场时，可以不支付费用将此数码宝贝进化成手牌中拥有“植物型”/“妖精型”/“WG”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)",
                "≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）",
                "《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）",
                "《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(trigger)),
            run: evolve,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-024-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-024-HOST",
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
        number: "T538-024-DELETE",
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

    static FAIRY: CardDef = CardDef {
        number: "T538-024-FAIRY",
        name: "Fairy",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    static INTO: CardDef = CardDef {
        number: "T538-024-INTO",
        name: "Into",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::FAIRY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BOSS: CardDef = CardDef {
        number: "T538-024-BOSS",
        name: "Boss",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        ..CardDef::EMPTY
    };
    #[test]
    fn another_matching_own_play_offers_free_evolution_and_opponent_play_does_not() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &FAIRY, &INTO, &BOSS]);
        for seat in 0..2 {
            for own in [false, true] {
                for matching in [false, true] {
                    for accept in [false, true] {
                        let actor = if own { seat } else { 1 - seat };
                        let mut g = setup(actor);
                        g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                        g.players[seat].hand = vec![INTO.number.into()];
                        let played = if matching { FAIRY.number } else { FILL.number };
                        g.players[actor].hand.insert(0, played.into());
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::PlayFromHand {
                                player: actor,
                                idx: 0,
                            }),
                        );
                        finish(&mut e, &r, step, accept);
                        let evolved = own && matching && accept;
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .expect("observer")
                                .stack_top()
                                .map(String::as_str),
                            Some(if evolved { INTO.number } else { CARD.number })
                        );
                        assert_eq!(e.committed().memory, if actor == 0 { 7 } else { -7 });
                        assert_eq!(
                            e.committed().players[seat].deck.len(),
                            12 - usize::from(evolved)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn playing_itself_never_counts_as_another_digimon() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &FAIRY, &INTO, &BOSS]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into(), INTO.number.into()];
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
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(e.committed().players[seat].hand[0], INTO.number);
            assert_eq!(e.committed().players[seat].deck.len(), 12);
        }
    }
    #[test]
    fn inherited_barrier_survives_a_battle_for_one_security_card() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &FAIRY, &INTO, &BOSS]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![BOSS.number.into()]).with_suspended(true)];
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
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert_eq!(e.committed().players[seat].security.len(), 4);
        }
    }
}
