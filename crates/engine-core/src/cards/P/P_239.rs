//! P-239 ピコデビモン — digimon; purple; play 4; Lv 3; DP 3000.
//! Form: Rookie; Attribute: Virus; Traits: 小悪魔型.
//! Digivolve: [{"colors": ["purple"], "cost": 0, "level": 2}].
//! effect: ≪ブロッカー≫【消滅時】自分のトラッシュから、このカードを「ヴァンデモン」の記述がある自分のデジモン1体の進化元の下に置くことで、そのデジモンを手札の名称に「ヴァンデモン」を含むデジモンカードにコストを支払わず進化できる。
//! inherited_effect: 【消滅時】自分の手札1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。
//! Q&A: Q6923.
use crate::card_query::catalog::p_239 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_239::*;

fn hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| {
            top_card_def(ctx.game, ctx.registry, h).is_some_and(|d| query::HOST_TEXT.matches(&d))
        })
        .collect()
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::PlaceThisTrashUnder {
        host: CostPlacementHost::Field {
            candidates: hosts,
            prompt: &HOST,
            auto_single: false,
        },
    }),
    benefit: &EffectStage::Process(|ctx, paid| {
        let Some(target) = paid.paid().and_then(|p| p.placement_hosts().next()) else {
            return Ok(Outcome::Nothing);
        };
        let mode = crate::effect_evolution::catalog::p_239::RESPECT.mode();
        let payment = Payment::WithoutPaying;
        let candidates = ctx
            .effect_digivolve_candidates(
                &target,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| d.is_digimon_card() && query::MYOTISMON.matches(&d),
            )
            .into_iter()
            .filter(|i| ctx.printed_hand_digivolution_payment_allows(&target, *i, &payment))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let cards = candidates
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(cards, 0, 1, &EVOLVE)?
            .first()
            .and_then(|i| candidates.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target,
            hand_index: index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});
static INHERITED: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-239",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    form: Form::Rookie,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::EVIL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By placing this card from your trash as the bottom digivolution card of 1 of your Digimon with [Myotismon] in its text, that Digimon may digivolve into a Digimon card with [Myotismon] in its name in the hand without paying the cost.",
                "【消滅時】自分のトラッシュから、このカードを「ヴァンデモン」の記述がある自分のデジモン1体の進化元の下に置くことで、そのデジモンを手札の名称に「ヴァンデモン」を含むデジモンカードにコストを支払わず進化できる。",
                "【消滅時】從我方廢卡區中，將這張卡片放置在我方1隻有記載「吸血魔獸」的數碼寶貝的進化元下面，該數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「吸血魔獸」的數碼寶貝卡。",
                "【消灭时】可从我方的废弃区中，将此卡牌置于我方1只记述有“吸血魔兽”的数码宝贝进化源最下方，并可以不支付费用将该数码宝贝进化成手牌中的名称中包含“吸血魔兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower Digimon.",
                "【消滅時】自分の手札1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【消滅時】廢除我方手牌1張，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【消灭时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED,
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

    static MYOTIS: CardDef = CardDef {
        number: "T537-L-MYOTIS",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static EVO: CardDef = CardDef {
        number: "T537-L-EVO",
        name: "ネオヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 7,
            ..DigivolveReq::EMPTY
        }],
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
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx
                            .game
                            .battle(ctx.controller)
                            .find(|i| Some(i.iid()) != ctx.self_iid)
                            .map(|i| i.iid())
                            .expect("fixture target"),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn original_deleted_card_pays_anchored_fee_and_free_evolves_receiver() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &MYOTIS, &EVO, &DRIVER]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![MYOTIS.number.into()]),
                Instance::new(3, vec![DRIVER.number.into()]),
            ];
            g.players[0].trash = vec![CARD.number.into()];
            g.players[0].hand = vec![EVO.number.into()];
            let mut e = Engine::new(g, &r);
            let before = serde_json::to_value(e.game()).unwrap();
            let original =
                before["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"].clone();
            let neighbor = before["players"][0]["trash"][0]["identity"]["cid"].clone();
            assert_ne!(original, neighbor);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            let after = serde_json::to_value(e.committed()).unwrap();
            if accept {
                assert_eq!(
                    after["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"],
                    original
                );
                assert_eq!(after["players"][0]["trash"][0]["identity"]["cid"], neighbor);
            }
            let host = &e.committed().players[0].battle[0];
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some(if accept { EVO.number } else { MYOTIS.number })
            );
            assert_eq!(e.committed().memory, 9);
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .filter(|c| c.as_str() == CARD.number)
                    .count(),
                if accept { 1 } else { 2 }
            );
        }
    }
    #[test]
    fn inherited_deletion_fee_withholds_benefit_when_declined() {
        let r = Registry::new(vec![&CARD, &FILL, &MYOTIS, &EVO, &DRIVER]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), MYOTIS.number.into()]),
            Instance::new(3, vec![DRIVER.number.into()]),
        ];
        g.players[0].hand = vec![FILL.number.into()];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
        finish(&mut e, &r, step, false);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.committed().players[0].hand, vec![FILL.number.to_string()]);
    }

    static HIGH: CardDef = CardDef {
        number: "T537-L-HIGH",
        name: "High",
        card_type: CardType::Digimon,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn paid_inherited_deletion_trashes_hand_and_deletes_only_level_four_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &MYOTIS, &EVO, &DRIVER, &HIGH]);
        for player in [0, 1] {
            let mut g = setup();
            g.turn = player;
            g.memory = if player == 0 { 9 } else { -9 };
            g.players[player].battle = vec![
                Instance::new(1, vec![CARD.number.into(), MYOTIS.number.into()]),
                Instance::new(3, vec![DRIVER.number.into()]),
            ];
            g.players[player].hand = vec![FILL.number.into()];
            g.players[1 - player].battle = vec![
                Instance::new(20, vec![EVO.number.into()]),
                Instance::new(21, vec![HIGH.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[player].hand.is_empty());
            assert!(
                e.committed().players[player]
                    .trash
                    .iter()
                    .any(|card| card == FILL.number)
            );
            assert_eq!(e.committed().players[1 - player].battle.len(), 1);
            assert_eq!(e.committed().players[1 - player].battle[0].iid, 21);
            assert_eq!(
                e.committed().players[1 - player].trash,
                vec![EVO.number.to_string()]
            );
            assert_eq!(e.committed().memory, if player == 0 { 9 } else { -9 });
        }
    }

    #[test]
    fn printed_blocker_is_live_only_as_top_card() {
        let r = Registry::new(vec![&CARD, &FILL, &MYOTIS]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![CARD.number.into(), MYOTIS.number.into()]),
            Instance::new(3, vec![FILL.number.into()]),
        ];
        let e = Engine::new(g, &r);
        assert!(has_keyword(e.game(), &r, 1, Property::Blocker));
        assert!(!has_keyword(e.game(), &r, 2, Property::Blocker));
        assert!(!has_keyword(e.game(), &r, 3, Property::Blocker));
    }
}
