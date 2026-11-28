//! BT26-052 Pristimon / プリスティモン — digimon; black; Lv.3; DP 2000; play cost 3.
//! Form: 成長期; Attribute: ワクチン種; Traits: パペット型 / グローイングドーン / ビートブレイク.
//! Digivolve: [{"colors": ["black"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[Glowing Dawn] trait: Cost 0
//! [On Play] Reveal the top 3 cards of your deck. Add 1 [Glowing Dawn] trait card and 1 black [BEATBREAK] trait card among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.2:コスト0
//! 【登場時】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つカード1枚と特徴「ビートブレイク」を持つ黒のカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): ≪再起動≫（このデジモンは相手のアクティブフェイズでもアクティブになる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「灼熱黎明」特徵Lv.2:消耗值0【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「灼熱黎明」特徵的卡片和1張擁有「覺醒節拍」特徵黑色的卡片加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 《再起動》（此數碼寶貝即使在對方的活動階段仍為活動狀態）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“光辉黎明”特征的Lv.2：费用0
//! 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光辉黎明”特征的卡牌和1张拥有“觉醒节拍”特征的黑色卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 《重启》（此数码宝贝在对方的激活阶段中也会转换为活跃状态）
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_052 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_052::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let first = revealed_offsets_where(&revealed, |d| query::GD.matches(&d));
            let second = revealed_offsets_where(&revealed, |d| {
                d.has_color(Color::Black) && query::BB.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: GD_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GD_GROUP.clone()),
                            eligible: joint_first_role_cands(&first, &second),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: BB_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(BB_GROUP.clone()),
                            eligible: second,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut taken = sets.into_iter().flatten().collect::<Vec<_>>();
            taken.sort_unstable();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(taken)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-052",
    name: "プリスティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::PUPPET,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["グローイングドーン"],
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Glowing Dawn] trait card and 1 black [BEATBREAK] trait card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つカード1枚と特徴「ビートブレイク」を持つ黒のカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「灼熱黎明」特徵的卡片和1張擁有「覺醒節拍」特徵黑色的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光辉黎明”特征的卡牌和1张拥有“觉醒节拍”特征的黑色卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)",
                "≪再起動≫（このデジモンは相手のアクティブフェイズでもアクティブになる）",
                "《再起動》（此數碼寶貝即使在對方的活動階段仍為活動狀態）",
                "《重启》（此数码宝贝在对方的激活阶段中也会转换为活跃状态）",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-052-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-052-HOST",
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
        number: "T538-052-DELETE",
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
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &d.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                Answer::Indices(
                    constraints
                        .complete_order(
                            &(0..options.len()).collect::<Vec<_>>(),
                            &(0..options.len()).collect::<Vec<_>>(),
                        )
                        .unwrap(),
                )
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static BOTH: CardDef = CardDef {
        number: "T538-052-BOTH",
        name: "Both",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        traits: &[TypeTrait::GLOWING_DAWN, TypeTrait::BEATBREAK],
        ..CardDef::EMPTY
    };
    static DAWN: CardDef = CardDef {
        number: "T538-052-DAWN",
        name: "Dawn",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static BEAT: CardDef = CardDef {
        number: "T538-052-BEAT",
        name: "Beat",
        card_type: CardType::Option,
        colors: &[Color::Black],
        traits: &[TypeTrait::BEATBREAK],
        ..CardDef::EMPTY
    };
    #[test]
    fn reveal_adds_two_distinct_roles_and_never_adds_one_overlap_twice() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &BOTH, &DAWN, &BEAT]);
        for seat in 0..2 {
            for overlap in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].deck[11] = if overlap { BOTH.number } else { DAWN.number }.into();
                g.players[seat].deck[10] = if overlap { FILL.number } else { BEAT.number }.into();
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
                    e.committed().players[seat].hand.len(),
                    if overlap { 1 } else { 2 }
                );
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    if overlap { 11 } else { 10 }
                );
            }
        }
    }
    #[test]
    fn inherited_reboot_unsuspends_at_the_opponent_active_phase() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &BOTH, &DAWN, &BEAT]);
        for seat in 0..2 {
            let mut g = setup(seat);
            let mut i = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
            i.suspended = true;
            g.players[seat].battle = vec![i];
            let mut e = Engine::new(g, &r);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Reboot));
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert!(!e.committed().players[seat].battle[0].suspended);
        }
    }
}
