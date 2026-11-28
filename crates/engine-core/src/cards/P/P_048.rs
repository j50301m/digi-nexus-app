//! P-048 アルフォースブイドラモン ゼロ — Blue Lv.6 Digimon; DP 12000; play cost 13.
//! 究極体; ワクチン種; 聖騎士型. Digivolve: Blue Lv.5 for 4. Inherited/security: none.
//! 【進化時】自分のトラッシュから、デジタマカード以外のカード3枚を好きな順番でデッキの下に戻すことで、このデジモンと自分のテイマー1体をアクティブにする。
//! 【自分のターン】[ターンに1回]自分のトラッシュからデッキにカードが戻ったとき、メモリー+1。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_048::{RETURN_GATE, RETURN_PICK, TAMER_PICK};

const UNSUSPEND: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |card| card.printed_card_type() != CardType::DigiEgg,
        count: CostCardCount::Exact(3),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut targets: Vec<_> = ctx.self_iid.clone().into_iter().collect();
        if let Some(tamer) = ctx.pick_digimon_prompt(
            Filter::your_digimon().card_type(Some(CardType::Tamer)),
            false,
            &TAMER_PICK,
        )? {
            targets.push(tamer);
        }
        Ok(Outcome::Sequence(vec![Op::Simultaneous(
            Simultaneous::Unsuspend { targets },
        )]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-048",
    name: "アルフォースブイドラモン ゼロ",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-digivolving",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may place 3 non-Digi-Egg cards from your trash at the bottom of your deck in any order to unsuspend this Digimon and 1 of your Tamers. ",
                "【進化時】自分のトラッシュから、デジタマカード以外のカード3枚を好きな順番でデッキの下に戻すことで、このデジモンと自分のテイマー1体をアクティブにする。",
                "【進化時】從我方廢卡區中，將3張數碼蛋卡以外的卡片，依任意順序放回卡組下面，並將此數碼寶貝和我方1隻馴獸師置為活動狀態。",
                "【进化时】可从我方的废弃区中，将3张除数码蛋卡牌以外的卡牌自选顺序放回到卡组最下方，并将此数码宝贝和我方的1张驯兽师转换为活跃状态。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-trash-return",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is returned from your trash to your deck, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のトラッシュからデッキにカードが戻ったとき、メモリー+1。",
                "【我方回合】［每回合1次］卡片從我方廢卡區回到卡組時，記憶體+1。",
                "【我方的回合】[每回合1次]当卡牌从我方的废弃区中放回到卡组时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                active_at: EffectLocation::Top,
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &UNSUSPEND,
            },
        ),
        Effect::new(
            When::TrashToDeck,
            EffectBox {
                active_at: EffectLocation::Top,
                turn: TurnScope::YourTurn,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event
                        .placements()
                        .iter()
                        .any(|card| card.returned_from_trash(ctx.controller))
                })),
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn board() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        for p in &mut g.players {
            p.deck = vec!["ST1-03".into(); 8];
            p.security = vec![SecCard::down("ST1-03".into()); 3];
        }
        g
    }

    #[test]
    fn digivolving_cost_unsuspends_both_then_the_separate_box_gains_one_memory_after_restore() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = board();
        let mut host = Instance::new(1, vec!["ST2-08".into()]);
        host.suspended = true;
        g.players[0].battle.push(host);
        for (iid, number) in [(2, "BT1-085"), (3, "BT1-086")] {
            let mut t = Instance::new(iid, vec![number.into()]);
            t.suspended = true;
            g.players[0].battle.push(t);
        }
        g.players[0].hand = vec!["P-048".into()];
        g.players[0].trash = vec![
            "ST1-03".into(),
            "ST1-06".into(),
            "ST1-09".into(),
            "ST1-01".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![2, 0, 1])),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            7,
            "cost 4, then one memory from the three-card batch"
        );
        assert!(!e.committed().players[0].battle[0].suspended);
        assert!(e.committed().players[0].battle[1].suspended);
        assert!(!e.committed().players[0].battle[2].suspended);
        assert_eq!(e.committed().players[0].trash, vec!["ST1-01".to_string()]);
        assert_eq!(e.committed().players[0].deck.len(), 10);
        assert_eq!(
            e.committed().players[0]
                .deck
                .iter()
                .take(3)
                .map(|c| c.as_str())
                .collect::<Vec<_>>(),
            vec!["ST1-06", "ST1-03", "ST1-09"]
        );
    }

    #[test]
    fn insufficient_payment_and_declining_leave_both_suspended_without_a_memory_gain() {
        let reg = Registry::new(crate::cards::all_cards());
        for count in [2, 3] {
            let mut g = board();
            let mut host = Instance::new(1, vec!["ST2-08".into()]);
            host.suspended = true;
            g.players[0].battle.push(host);
            let mut t = Instance::new(2, vec!["BT1-086".into()]);
            t.suspended = true;
            g.players[0].battle.push(t);
            g.players[0].hand = vec!["P-048".into()];
            g.players[0].trash = vec!["ST1-03".into(); count];
            let mut e = Engine::new(g, &reg);
            let state = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            if count == 3 {
                assert_eq!(state, StepResult::AwaitDecision);
                assert_eq!(e.answer_choice(Answer::Optional(None)), StepResult::Idle);
            } else {
                assert_eq!(state, StepResult::Idle, "Q4166: two cards cannot pay three");
            }
            assert_eq!(e.committed().memory, 6);
            assert_eq!(e.committed().players[0].trash.len(), count);
            assert!(e.committed().players[0].battle.iter().all(|i| i.suspended));
        }
    }

    #[test]
    fn another_cards_return_to_deck_top_triggers_the_standalone_box() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = board();
        g.players[0].battle = vec![
            Instance::new(1, vec!["P-048".into()]),
            Instance::new(2, vec!["BT4-071".into()]),
        ];
        g.players[0].hand = vec!["EX3-054".into()];
        g.players[0].trash = vec!["BT4-063".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            7,
            "Darkdramon costs 5 minus one returned card; P-048 independently gains one"
        );
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(
            e.committed().players[0].hand[0].as_str(),
            "BT4-063",
            "the returned top card becomes the bonus draw"
        );
    }
}
