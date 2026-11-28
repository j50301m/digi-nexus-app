//! P-242 桂レイ — tamer; purple; play 4; Lv None; DP None.
//! Form: None; Attribute: None; Traits: アプリドライヴァー/アプモン.
//! Digivolve: [].
//! effect: 【自分のメインフェイズ開始時】自分の手札から、特徴「システム」/「ライフ」/「変化」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。【メイン】このテイマーをレストさせることで、自分のトラッシュから、特徴「システム」/「ライフ」/「変化」を持つデジモンカード1枚を自分のデジモン1体に支払うコスト-1でリンクできる。
//! security_effect: 【セキュリティ】このカードをコストを支払わず登場させる。
//! Q&A: Q6928.
use crate::card_query::catalog::p_242 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_242::*;
static START: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| {
            query::FEE_0.matches(&d) || query::FEE_1.matches(&d) || query::FEE_2.matches(&d)
        },
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }),
});
fn linked(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && (query::LINK_0.matches(&d) || query::LINK_1.matches(&d) || query::LINK_2.matches(&d))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let hosts = ctx.all_digimons(Filter::your_digimon());
        let candidates = ctx
            .game
            .trash(ctx.controller)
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
            source: LinkCardSource::Trash(*index),
            discount: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-242",
    name: "桂レイ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::APP_DRIVER, TypeTrait::APPMON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 [System], [Life] or [Transmutation] trait card from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「システム」/「ライフ」/「変化」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「系統」/「生活」/「變化」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“系统”/“生活”/“变化”特征的卡牌，并《抽1张卡》，且内存值+1。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Tamer, you may link 1 [System], [Life] or [Transmutation] trait Digimon card from your trash to 1 of your Digimon with the cost reduced by 1.",
                "【メイン】このテイマーをレストさせることで、自分のトラッシュから、特徴「システム」/「ライフ」/「変化」を持つデジモンカード1枚を自分のデジモン1体に支払うコスト-1でリンクできる。",
                "【主要】使此馴獸師休息，從我方廢卡區中，1張擁有「系統」/「生活」/「變化」特徵的數碼寶貝卡耗費消耗值-1即可與我方1隻數碼寶貝連線。",
                "【主要】可将此驯兽师转换为休息状态，并可以从我方的废弃区中，以需支付的费用-1将1张拥有“系统”/“生活”/“变化”特征的数码宝贝卡牌与我方1只数码宝贝链接。",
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
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START,
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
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
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static FEE: CardDef = CardDef {
        number: "T537-L-FEE",
        name: "Fee",
        card_type: CardType::Option,
        form: Form::Hybrid,
        attribute: Attribute::Life,
        traits: &[TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T537-L-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &FEE, &HOST])
    }
    #[test]
    fn main_start_fee_can_be_declined_or_paid() {
        for accept in [false, true] {
            let r = registry();
            let mut g = setup();
            g.phase = Phase::Breeding;
            g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[0].hand = vec![FEE.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::AdvancePhase));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == FEE.number),
                accept
            );
            assert_eq!(e.committed().memory, if accept { 10 } else { 9 });
            assert_eq!(
                e.committed().players[0].deck.len(),
                if accept { 9 } else { 10 }
            );
            assert_eq!(
                e.committed().players[0].hand,
                vec![if accept {
                    FILL.number.to_string()
                } else {
                    FEE.number.to_string()
                }]
            );
        }
    }
    #[test]
    fn unmatching_hand_card_cannot_pay_main_start_fee() {
        let r = registry();
        let mut g = setup();
        g.phase = Phase::Breeding;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[0].hand = vec![FILL.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::AdvancePhase));
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].hand, vec![FILL.number.to_string()]);
        assert_eq!(e.committed().memory, 9);
    }

    static LINK: CardDef = CardDef {
        number: "T537-L-LINK",
        name: "Link",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        attribute: Attribute::Life,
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
    #[test]
    fn main_suspend_fee_links_eligible_trash_card_with_one_discount() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &FEE, &HOST, &LINK]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![HOST.number.into()]),
            ];
            g.players[0].trash = vec![LINK.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(e.committed().players[0].battle[0].suspended, accept);
            assert_eq!(
                e.committed().players[0].battle[1].links().len(),
                usize::from(accept)
            );
            assert_eq!(e.committed().memory, if accept { 7 } else { 9 });
        }
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = Registry::new(vec![&CARD, &FILL, &FEE, &HOST, &LINK]);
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
