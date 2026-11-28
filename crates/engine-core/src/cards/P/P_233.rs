//! P-233 花嵐エリ — tamer; blue; play 3; Lv None; DP None.
//! Form: None; Attribute: None; Traits: アプリドライヴァー/アプモン.
//! Digivolve: [].
//! effect: 【登場時】自分のデッキの上から3枚オープンする。その中の特徴「ゲーム」を持つカード1枚と特徴「無敵」/「ライフ」/「エンタメ」を持つカード1枚を手札に加える。残りはデッキの下に戻す。【自分のターン】自分のデジモンに特徴「ゲーム」/「ライフ」/「エンタメ」を持つカードがリンクしたとき、このテイマーをレストさせることで、メモリー+1。
//! security_effect: 【セキュリティ】このカードをコストを支払わず登場させる。
use crate::card_query::catalog::p_233 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_233::*;

fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |d| query::GAME.matches(d));
            let second = revealed_offsets_where(&cards, |d| {
                query::INVINCIBLE.matches(d)
                    || query::LIFE.matches(d)
                    || query::ENTERTAIN.matches(d)
            });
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
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(sets.into_iter().flatten().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
fn trigger(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::Linked{members} if members.iter().any(|m|m.owner==ctx.controller&&ctx.registry.get(&m.card).is_some_and(|d|query::LINK_GAME.matches(&d)||query::LINK_LIFE.matches(&d)||query::LINK_ENTERTAIN.matches(&d))))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-233",
    name: "花嵐エリ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::APP_DRIVER, TypeTrait::APPMON],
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Game] trait card and 1 [Invincible], [Life] or [Entertainment] trait card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「ゲーム」を持つカード1枚と特徴「無敵」/「ライフ」/「エンタメ」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「遊戲」特徵的卡片和1張擁有「無敵」/「生活」/「娛樂」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“游戏”特征的卡牌和1张拥有“无敌”/“生活”/“娱乐”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。\n",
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
                "[Your Turn] When any of your Digimon get linked to a [Game], [Life] or [Entertainment] trait card, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンに特徴「ゲーム」/「ライフ」/「エンタメ」を持つカードがリンクしたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】擁有「遊戲」/「生活」/「娛樂」特徵的卡片與我方數碼寶貝連線時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当拥有“游戏”/“生活”/\"娱乐\"的卡牌与我方数码宝贝进行链接时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::staged(
            When::AnyLinked,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trigger)),
                stages: &PAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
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

    static MATCH: CardDef = CardDef {
        number: "T537-L-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        attribute: Attribute::Game,
        traits: &[TypeTrait::INVINCIBLE],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            name_exact: None,
            in_text: None,
            cost: 0,
        }),
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_reveal_assigns_distinct_matching_physical_cards() {
        let r = Registry::new(vec![&CARD, &FILL, &MATCH]);
        let mut g = setup();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            MATCH.number.into(),
            MATCH.number.into(),
            MATCH.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert_eq!(e.committed().players[0].deck.len(), 2);
    }
    #[test]
    fn own_game_link_suspends_tamer_only_after_accepting_cost() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &MATCH]);
            let mut g = setup();
            g.memory = 8;
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![MATCH.number.into()]),
            ];
            g.players[0].hand = vec![MATCH.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: 0,
                    source: LinkSource::Hand(0),
                    target: 2,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(e.committed().players[0].battle[0].suspended, accept);
            assert_eq!(e.committed().memory, if accept { 9 } else { 8 });
        }
    }
    #[test]
    fn opposite_turn_link_does_not_offer_own_turn_fee() {
        let r = Registry::new(vec![&CARD, &FILL, &MATCH]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[1].battle = vec![Instance::new(20, vec![MATCH.number.into()])];
        g.players[1].hand = vec![MATCH.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Link {
                player: 1,
                source: LinkSource::Hand(0),
                target: 20,
            }),
        );
        finish(&mut e, &r, step, true);
        assert!(!e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().memory, -9);
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = Registry::new(vec![&CARD, &FILL, &MATCH]);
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
}
