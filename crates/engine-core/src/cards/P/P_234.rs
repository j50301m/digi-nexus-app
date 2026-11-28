//! P-234 大空勇仁 — tamer; black; play 3; Lv None; DP None.
//! Form: None; Attribute: None; Traits: アプリドライヴァー/アプモン/リヴァイアサン.
//! Digivolve: [].
//! effect: 【登場時】自分のデッキの上から4枚オープンする。その中の特徴「システム」/「ナビ」/「ツール」/「リヴァイアサン」を持つカード1枚を手札に加える。残りはデッキの下に戻す。【自分のターン】自分のデジモンのリンクカードが効果で破棄されたとき、このテイマーをレストさせることで、自分の手札から、特徴「システム」/「ナビ」/「ツール」/「リヴァイアサン」を持つカード1枚を自分のデジモン1体に支払うコスト-2でリンクできる。
//! security_effect: 【セキュリティ】このカードをコストを支払わず登場させる。
//! Q&A: Q6522.
use crate::card_query::catalog::p_234 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_234::*;

fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let selected = pick_one_revealed_where(
                ctx,
                &cards,
                |d| {
                    query::REVEAL_0.matches(d)
                        || query::REVEAL_1.matches(d)
                        || query::REVEAL_2.matches(d)
                        || query::REVEAL_3.matches(d)
                },
                &PICK,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(selected.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
fn trigger(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::LinkCardsTrashed{owner,..} if *owner==ctx.controller)
}
fn linked(d: LiveCard<'_>) -> bool {
    query::LINK_0.matches(&d)
        || query::LINK_1.matches(&d)
        || query::LINK_2.matches(&d)
        || query::LINK_3.matches(&d)
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let hosts = ctx.all_digimons(Filter::your_digimon());
        let candidates = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(linked)
                    && hosts
                        .iter()
                        .any(|h| ctx.link_condition_ok(c, ctx.controller, h))
            })
            .map(|(i, c)| (i, c.clone()))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let options = candidates.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, card)) = ctx
            .pick_from_cards_prompt(options, 0, 1, &PICK)?
            .first()
            .and_then(|i| candidates.get(*i))
        else {
            return Ok(Outcome::Nothing);
        };
        let hosts = hosts
            .into_iter()
            .filter(|h| ctx.link_condition_ok(card, ctx.controller, h))
            .collect();
        let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::LinkCard {
            host,
            source: LinkCardSource::Hand(*index),
            discount: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-234",
    name: "大空勇仁",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[
        TypeTrait::APP_DRIVER,
        TypeTrait::APPMON,
        TypeTrait::LEVIATHAN,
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 [System], [Navi], [Tool] or [Leviathan] trait card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴「システム」/「ナビ」/「ツール」/「リヴァイアサン」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「系統」/「導航」/「工具」/「利維坦」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“系统”/“导航”/“工具”/“利维坦”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。\n",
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
                "[Your Turn] When effects trash any of your Digimon's link cards, by suspending this Tamer, you may link 1 [System], [Navi], [Tool] or [Leviathan] trait card from your hand to 1 of your Digimon with the cost reduced by 2.",
                "【自分のターン】自分のデジモンのリンクカードが効果で破棄されたとき、このテイマーをレストさせることで、自分の手札から、特徴「システム」/「ナビ」/「ツール」/「リヴァイアサン」を持つカード1枚を自分のデジモン1体に支払うコスト-2でリンクできる。",
                "【我方回合】我方數碼寶貝的連線卡片因效果而被廢除時，使此馴獸師休息，從我方手牌中，1張擁有「系統」/「導航」/「工具」/「利維坦」特徵的卡片耗費消耗值-2即可與我方1隻數碼寶貝連線。",
                "【我方的回合】当我方数码宝贝的链接卡牌因效果被丢弃时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，以需支付的费用-2将1张拥有“系统”/“导航”/“工具”/“利维坦”特征的卡牌与我方1只数码宝贝链接。",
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
            When::AnyLinkCardsTrashed,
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

    static LINK: CardDef = CardDef {
        number: "T537-L-LINK",
        name: "Link",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        attribute: Attribute::System,
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            name_exact: None,
            in_text: None,
            cost: 3,
        }),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T537-L-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-L-DRIVER",
        name: "Driver",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx.all_digimons(Filter::your_digimon()).first().cloned()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::TrashLinks {
                        iid,
                        amount: LinkTrashAmount::Exact(1),
                        picked: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn reveal_accepts_attribute_system_card() {
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &HOST, &DRIVER]);
        let mut g = setup();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            LINK.number.into(),
            FILL.number.into(),
            LINK.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].hand, vec![LINK.number.to_string()]);
    }
    #[test]
    fn effect_link_trash_pays_tamer_suspend_and_link_discount() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &LINK, &HOST, &DRIVER]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![HOST.number.into()]).with_links(vec![LINK.number.into()]),
                Instance::new(3, vec![DRIVER.number.into()]),
            ];
            g.players[0].hand = vec![LINK.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(e.committed().players[0].battle[0].suspended, accept);
            assert_eq!(
                e.committed().players[0].battle[1].links().len(),
                usize::from(accept)
            );
            assert_eq!(e.committed().memory, if accept { 8 } else { 9 });
        }
    }
    #[test]
    fn swapping_link_card_does_not_trigger_effect_trash_observer() {
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &HOST, &DRIVER]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![HOST.number.into()]).with_links(vec![LINK.number.into()]),
        ];
        g.players[0].hand = vec![LINK.number.into()];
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
        finish(&mut e, &r, step, true);
        assert!(!e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().memory, 6);
        assert_eq!(e.committed().players[0].battle[1].links().len(), 1);
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &HOST, &DRIVER]);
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
    fn on_play_reveal_reads_p241_leviathan_rule_trait() {
        let rule_tamer = &crate::cards::card_p_241::CARD;
        let r = Registry::new(vec![&CARD, &FILL, &LINK, &HOST, &DRIVER, rule_tamer]);
        let mut g = setup();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILL.number.into(),
            FILL.number.into(),
            rule_tamer.number.into(),
            FILL.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].hand,
            vec![rule_tamer.number.to_string()]
        );
    }
}
