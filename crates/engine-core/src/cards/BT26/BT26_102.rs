//! BT26-102 Seven Code PAD / セブンコードPAD — option; white; play cost 7.
//! Form: None; Attribute: None; Traits: アプモン / セブンコード.
//! Digivolve: [].
//! effect (en): ＜Use Req. ([Seven Code] trait)＞ (Specified cards let you ignore color requirements.)[Main] By placing 6 [Seven Code] trait Digimon cards from your battle area, link cards or trash as 1 of your [Seven Code] trait Digimon's bottom digivolution cards, that Digimon may digivolve into [Dantemon] in the hand, ignoring digivolution requirements and without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] You may play 1 play cost 5 or lower [Appmon] trait card from your hand or trash without paying the cost. Then, add this card to the hand.
//! effect (ja): ≪使用条件《特徴「セブンコード」》≫（指定のカードで色条件を無視できる）【メイン】自分のバトルエリア/リンクカード/トラッシュから、特徴「セブンコード」を持つデジモンカード6枚を特徴「セブンコード」を持つ自分のデジモン1体の進化元の下に置くことで、そのデジモンを手札の「ダンテモン」に進化条件を無視してコストを支払わず進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】自分の手札/トラッシュから、特徴「アプモン」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。その後、このカードを手札に加える。
//! effect (zh-Hant): 《使用條件《「七代碼」特徵》》（以指定的卡片可以無視顏色條件）【主要】從我方戰鬥區/連線卡片/廢卡區中，將6張擁有「七代碼」特徵的數碼寶貝卡放置在我方1隻擁有「七代碼」特徵的數碼寶貝的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「但丁獸」。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】從我方手牌/廢卡區中，1張擁有「APP獸」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。之後，將這張卡片加入手牌。
//! effect (zh-Hans): 《使用条件《特征“七代码”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】可从我方的战斗区/链接卡牌/废弃区中，将6张拥有“七代码”特征的数码宝贝卡牌置于我方1只拥有“七代码”特征的数码宝贝进化源最下方，并可以将该数码宝贝无视进化条件且不支付费用进化成手牌中的“但丁兽”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“应用兽”特征且登场费用不高于5的卡牌。此后，此卡牌加入手牌。
//! Q&A: Q7127, Q7128, Q7183, Q7184, Q7185, Q7186.
use crate::card_query::catalog::bt26_102 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_102::*;
static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE),
    payment: CostPlan::One(CostPart::PlaceBattleLinkTrashUnder {
        count: 6,
        accept: |d| d.is_digimon_card() && query::MATERIAL_CODE.matches(&d),
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().with_trait(&query::HOST_CODE))
            },
            prompt: &HOST,
            auto_single: false,
        },
        prompt: &MATERIAL,
    }),
    benefit: &EffectStage::Process(|ctx, s| {
        let Some(host) = s.paid().and_then(|p| p.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        let mode = crate::effect_evolution::catalog::bt26_102::IGNORE_ALL.mode();
        let slots = ctx.effect_digivolve_candidates(
            &host,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|d| query::DANTE.matches(&d),
        );
        let cards = slots
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(cards, 0, 1, &EVOLVE)?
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
            payment: Payment::WithoutPaying,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});
fn security(ctx: &Ctx) -> RunResult {
    let ops = pick_free_play_from_zones_offered(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| d.printed_play_cost().at_most(5) && query::APPMON.matches(&d),
        &PLAY,
    )?
    .into_iter()
    .collect::<Vec<_>>();
    Ok(if ops.is_empty() {
        Outcome::Sequence(vec![Op::ReturnThisSecurityCard])
    } else {
        Outcome::then_sequence(ops, |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })
    })
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_CODE.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-102",
    name: "セブンコードPAD",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::APPMON, TypeTrait::SEVEN_CODE],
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
                "[Main] By placing 6 [Seven Code] trait Digimon cards from your battle area, link cards or trash as 1 of your [Seven Code] trait Digimon's bottom digivolution cards, that Digimon may digivolve into [Dantemon] in the hand, ignoring digivolution requirements and without paying the cost.",
                "【メイン】自分のバトルエリア/リンクカード/トラッシュから、特徴「セブンコード」を持つデジモンカード6枚を特徴「セブンコード」を持つ自分のデジモン1体の進化元の下に置くことで、そのデジモンを手札の「ダンテモン」に進化条件を無視してコストを支払わず進化できる。",
                "【主要】從我方戰鬥區/連線卡片/廢卡區中，將6張擁有「七代碼」特徵的數碼寶貝卡放置在我方1隻擁有「七代碼」特徵的數碼寶貝的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「但丁獸」。",
                "【主要】可从我方的战斗区/链接卡牌/废弃区中，将6张拥有“七代码”特征的数码宝贝卡牌置于我方1只拥有“七代码”特征的数码宝贝进化源最下方，并可以将该数码宝贝无视进化条件且不支付费用进化成手牌中的“但丁兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 play cost 5 or lower [Appmon] trait card from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「アプモン」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「APP獸」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“应用兽”特征且登场费用不高于5的卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    use_requirement: Some(use_requirement),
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
        ..body("T539-102-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        traits: &[TypeTrait::SEVEN_CODE],
        form: Form::AppStandard,
        ..body("T539-102-HOST", 3, 3000)
    };
    static MATERIAL: CardDef = CardDef {
        traits: &[TypeTrait::SEVEN_CODE],
        form: Form::AppStandard,
        ..body("T539-102-MATERIAL", 3, 3000)
    };
    static DANTE: CardDef = CardDef {
        name: "ダンテモン",
        ..body("T539-102-DANTE", 7, 15000)
    };
    static RECRUIT: CardDef = CardDef {
        number: "T539-102-RECRUIT",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::APPMON],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-102-SEC",
        card_type: CardType::Tamer,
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                let ids = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_option_use_requires_all_six_materials_before_free_evolution_ignoring_printed_lines() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &MATERIAL, &DANTE, &SEC]);
        for seat in 0..2 {
            for count in [5, 6] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                    g.players[seat].hand = vec![CARD.number.into(), DANTE.number.into()];
                    g.players[seat].trash = vec![MATERIAL.number.into(); count];
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::UseOption {
                            player: seat,
                            hand_idx: 0,
                        }),
                    );
                    finish(&mut e, &r, step, accept);
                    let paid = count == 6 && accept;
                    assert_eq!(
                        e.committed().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(if paid { DANTE.number } else { HOST.number })
                    );
                    assert_eq!(
                        e.committed().players[seat].battle[0].stack().len(),
                        if paid { 8 } else { 1 }
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .filter(|c| c.as_str() == MATERIAL.number)
                            .count(),
                        if paid { 0 } else { count }
                    );
                    assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
                }
            }
        }
    }
    #[test]
    fn security_can_play_an_appmon_tamer_and_always_returns_this_card_to_hand() {
        let r = Registry::new(vec![&CARD, &FILL, &RECRUIT, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                g.players[seat].trash = vec![RECRUIT.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, accept);
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .any(|c| c.as_str() == CARD.number)
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number)),
                    accept
                );
            }
        }
    }
    #[test]
    fn q7127_q7128_real_copipemon_uses_pad_from_held_reveal_and_departed_link_effect_cannot_delete()
    {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &crate::cards::card_bt26_084::CARD,
            &crate::cards::card_bt26_086::CARD,
            &crate::cards::card_bt26_063::CARD,
            &crate::cards::card_bt26_010::CARD,
            &crate::cards::card_bt26_019::CARD,
            &crate::cards::card_bt26_028::CARD,
            &crate::cards::card_bt26_037::CARD,
            &crate::cards::card_bt26_051::CARD,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec!["BT26-084".into()]),
                Instance::new(2, vec!["BT26-010".into()]),
                Instance::new(3, vec!["BT26-019".into()]),
            ];
            g.players[seat].hand = vec!["BT26-063".into(), "BT26-086".into()];
            g.players[seat].trash = vec!["BT26-028".into(), "BT26-037".into(), "BT26-051".into()];
            g.players[seat].deck = vec![
                FILL.number.into(),
                FILL.number.into(),
                FILL.number.into(),
                SEC.number.into(),
                CARD.number.into(),
                SEC.number.into(),
            ];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: seat,
                    source: LinkSource::Hand(0),
                    target: 1,
                }),
            );
            let mut mixed = false;
            for _ in 0..128 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                    Answer::Number(
                        options
                            .iter()
                            .position(|o| {
                                o.effect_ref.as_ref().is_some_and(|f| f.card == "BT26-084")
                            })
                            .unwrap_or(0) as i32,
                    )
                } else if d.prompt.source.as_deref() == Some("BT26-086")
                    && d.prompt.label.as_ref()
                        == Some(crate::decision::prompt::catalog::bt26_086::LINK.text())
                {
                    Answer::Indices(vec![])
                } else if d.prompt.source.as_deref() == Some("BT26-086")
                    && d.prompt.label.as_ref()
                        == Some(crate::decision::prompt::catalog::bt26_086::ATTACK.text())
                {
                    Answer::Optional(None)
                } else if let DecisionKind::ChooseMaterials {
                    zones,
                    constraints,
                    min,
                    options,
                    locations,
                    ..
                } = d.kind.selection_kind()
                {
                    mixed = zones.contains(&CardZone::Battle)
                        && zones.contains(&CardZone::Trash)
                        && zones.contains(&CardZone::Link);
                    let host = options
                        .iter()
                        .enumerate()
                        .rfind(|(i, c)| {
                            c.as_str() == "BT26-084"
                                && locations
                                    .get(*i)
                                    .and_then(|l| l.as_ref())
                                    .is_some_and(|l| l.iid == 1)
                        })
                        .map(|(i, _)| i)
                        .unwrap();
                    Answer::Indices(constraints.complete_selection(&[host], *min).unwrap())
                } else if let DecisionKind::OrderCards {
                    options,
                    constraints,
                    ..
                } = &d.kind
                {
                    let ids = (0..options.len()).collect::<Vec<_>>();
                    Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
            assert!(mixed, "the real fee combines battle, Link and trash cards");
            let h = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap();
            assert_eq!(h.stack_top().map(String::as_str), Some("BT26-086"));
            assert_eq!(h.stack().len(), 8);
            assert!(h.links().is_empty());
            assert!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .any(|c| c.as_str() == FILL.number),
                "the evolution bonus draws from the unrevealed deck, not either held SEC filler"
            );
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20),
                "Q7128: the departed Tellermon Link effect cannot delete the surviving enemy"
            );
            assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
        }
    }
}
