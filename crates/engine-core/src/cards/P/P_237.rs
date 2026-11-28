//! P-237 ユニークエンブレム：偽神の天昇 — option; green/black; play 3; Lv None; DP None.
//! Form: None; Attribute: None; Traits: リベレイター.
//! Digivolve: [].
//! effect: ≪使用条件《「マキナモン」の記述》≫（指定のカードで色条件を無視できる）【メイン】自分の手札/トラッシュから、「マキナモン」/「アンチェイン」1枚をコストを支払わず登場できる。その後、このカードをバトルエリアに置く。【お互いのターン】自分の「アンチェイン」が登場したとき、≪ディレイ≫。・自分のデジモン1体を手札の「マキナモン」の記述があるLv.6以下のデジモンカードにコストを支払わず進化できる。
//! security_effect: 【セキュリティ】このカードの【メイン】効果を発揮する。
//! Q&A: Q6523, Q6524.
use crate::card_query::catalog::p_237 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_237::*;

fn main(ctx: &Ctx) -> RunResult {
    let play = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |d| {
        query::PLAY_0.matches(&d) || query::PLAY_1.matches(&d)
    })?;
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
    }
}
fn evolve(ctx: &Ctx) -> RunResult {
    let mode = crate::effect_evolution::catalog::p_237::RESPECT.mode();
    let payment = Payment::WithoutPaying;
    let mut pairs = Vec::new();
    for host in ctx.all_digimons(Filter::your_digimon()) {
        for &zone in &[CardZone::Hand] {
            for index in ctx.effect_digivolve_candidates(
                &host,
                zone,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| d.is_digimon_card() && d.is_level_at_most(6) && query::EVOLUTION.matches(&d),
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

fn trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|m| {
        m.receipt().player == ctx.controller
            && m.receipt()
                .facts
                .as_ref()
                .is_some_and(|f| f.matches_name(&query::TRIGGER))
    })
}

pub static CARD: CardDef = CardDef {
    number: "P-237",
    name: "ユニークエンブレム：偽神の天昇",
    card_type: CardType::Option,
    colors: &[Color::Green, Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::LIBERATOR],
    use_requirement: Some(|d| query::WAIVER.matches(d)),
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
                "[Main] You may play 1 [Maquinamon] or [Unchained] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「マキナモン」/「アンチェイン」1枚をコストを支払わず登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「瑪奇納獸」/「安琴恩」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“玛机那兽”/“安琴恩”。此后，将此卡牌置于战斗区。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Unchained]s are played, ＜Delay＞.・1 of your Digimon may digivolve into a level 6 or lower Digimon card with [Maquinamon] in its text in the hand without paying the cost.",
                "【お互いのターン】自分の「アンチェイン」が登場したとき、≪ディレイ≫。・自分のデジモン1体を手札の「マキナモン」の記述があるLv.6以下のデジモンカードにコストを支払わず進化できる。",
                "【雙方回合】我方「安琴恩」登場時，《延遲》。・我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中有記載「瑪奇納獸」Lv.6以下的數碼寶貝卡。",
                "【双方的回合】当我方的“安琴恩”登场时，≪延迟≫。\n・可以不支付费用将我方1只数码宝贝进化成手牌中记述有“玛机那兽”且等级不高于Lv.6的数码宝贝卡牌。",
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
                turn: TurnScope::Always,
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
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static NAMED: CardDef = CardDef {
        number: "T537-L-NAMED",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-L-TAMER",
        name: "アンチェイン",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static EVO: CardDef = CardDef {
        number: "T537-L-EVO",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn main_free_plays_named_trash_card_and_places_option() {
        let r = Registry::new(vec![&CARD, &FILL, &NAMED, &TAMER, &EVO]);
        let mut g = setup();
        g.players[0].battle = vec![Instance::new(1, vec![NAMED.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![NAMED.number.into()];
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
        assert_eq!(e.committed().players[0].battle.len(), 3);
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(e.committed().memory, 6);
    }
    #[test]
    fn unchained_play_can_decline_delay_or_free_evolve_under_printed_requirements() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &NAMED, &TAMER, &EVO]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![NAMED.number.into()]),
                Instance::new(2, vec![CARD.number.into()]).with_effect_placement(),
            ];
            g.players[0].hand = vec![TAMER.number.into(), EVO.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(if accept { EVO.number } else { NAMED.number })
            );
            assert_eq!(e.committed().memory, 9);
        }
    }
    #[test]
    fn no_eligible_main_play_still_places_option() {
        let r = Registry::new(vec![&CARD, &FILL, &NAMED, &TAMER, &EVO]);
        let mut g = setup();
        g.players[0].battle = vec![Instance::new(1, vec![NAMED.number.into()])];
        g.players[0].hand = vec![CARD.number.into(), FILL.number.into()];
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
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert_eq!(e.committed().players[0].hand, vec![FILL.number.to_string()]);
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = Registry::new(vec![&CARD, &FILL, &NAMED, &TAMER, &EVO]);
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

    #[test]
    fn security_free_plays_named_hand_or_trash_card_and_places_option_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &NAMED, &TAMER, &EVO]);
        for player in [0, 1] {
            for candidate in [&NAMED, &TAMER] {
                for from_hand in [false, true] {
                    let mut g = setup();
                    g.turn = 1 - player;
                    g.memory = if player == 0 { -9 } else { 9 };
                    g.players[player].security = vec![SecCard::down(CARD.number.into())];
                    if from_hand {
                        g.players[player].hand = vec![candidate.number.into()];
                    } else {
                        g.players[player].trash = vec![candidate.number.into()];
                    }
                    g.players[1 - player].battle =
                        vec![Instance::new(20, vec![FILL.number.into()])];
                    let memory = g.memory;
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
                    assert_eq!(e.committed().memory, memory);
                    assert!(e.committed().players[player].hand.is_empty());
                    assert!(e.committed().players[player].trash.is_empty());
                    assert!(e.committed().players[player].security.is_empty());
                    assert_eq!(e.committed().players[player].battle.len(), 2);
                    for number in [candidate.number, CARD.number] {
                        assert!(
                            e.committed().players[player]
                                .battle
                                .iter()
                                .any(|i| { i.stack_top().is_some_and(|card| card == number) })
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn waiver_uses_own_breeding_maquinamon_text_tamer_at_both_seats() {
        let qualified = &crate::cards::card_ex11_070::CARD;
        let r = Registry::new(vec![&CARD, &FILL, qualified]);
        for player in [0, 1] {
            for (owner, source, allowed) in [
                (player, qualified, true),
                (player, &FILL, false),
                (1 - player, qualified, false),
            ] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[owner].breeding = vec![Instance::new(1, vec![source.number.into()])];
                g.players[player].hand = vec![CARD.number.into()];
                let mut e = Engine::new(g, &r);
                let action = Action::UseOption {
                    player,
                    hand_idx: 0,
                };
                assert_eq!(
                    legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&action),
                    allowed
                );
                if allowed {
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().memory, if player == 0 { 6 } else { -6 });
                    assert_eq!(
                        e.committed().players[player].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
}
