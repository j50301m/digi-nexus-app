//! BT26-005 Pinamon / ピナモン — digi-egg; purple; Lv.2; DP None; play cost None.
//! Form: 幼年期; Attribute: None; Traits: ヒナ鳥型 / セイバーズ.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [On Deletion] By trashing the bottom face-down card from under any of your Tamers, you may play 1 play cost 5 or lower [Avian] or [DATA SQUAD] trait card from your trash without paying the cost.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【消滅時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分のトラッシュから、特徴「鳥型」/「セイバーズ」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【消滅時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，並從我方廢卡區中，1張擁有「鳥型」/「拯救隊」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【消灭时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的废弃区中，不支付费用登场1张拥有“鸟型”/“拯救队”特征且登场费用不高于5的卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q6958.
use crate::card_query::catalog::bt26_005 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_005::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            pick_free_play_from_zones_offered(
                ctx,
                &[Zone::Trash],
                |d| {
                    d.printed_play_cost().at_most(5)
                        && (query::AVIAN.matches(&d) || query::DATA_SQUAD.matches(&d))
                },
                &PLAY,
            )?
            .into_iter()
            .collect(),
        ))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-005",
    name: "ピナモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::BIRD, TypeTrait::DATA_SQUAD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] By trashing the bottom face-down card from under any of your Tamers, you may play 1 play cost 5 or lower [Avian] or [DATA SQUAD] trait card from your trash without paying the cost.",
            "【消滅時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分のトラッシュから、特徴「鳥型」/「セイバーズ」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。",
            "【消滅時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，並從我方廢卡區中，1張擁有「鳥型」/「拯救隊」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
            "【消灭时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的废弃区中，不支付费用登场1张拥有“鸟型”/“拯救队”特征且登场费用不高于5的卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnDeletion,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &PAY,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-005-F",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-005-H",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[
            TypeTrait::GLOWING_DAWN,
            TypeTrait::BAGRA_ARMY,
            TypeTrait::TS,
        ],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-005-T",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::GLOWING_DAWN, TypeTrait::DATA_SQUAD],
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
        assert!(e.refusals().is_empty(), "{:?}", e.refusals());
    }

    static DELETE: CardDef = CardDef {
        number: "T538-005-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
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
    #[test]
    fn deletion_can_play_the_just_trashed_stored_tamer_without_a_cost() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TAMER, &DELETE]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), HOST.number.into()],
                )];
                let mut t = Instance::new(10, vec![TAMER.number.into()]);
                t.stack_mut()
                    .insert(0, StackCard::down(TAMER.number.into()));
                g.players[seat].battle.push(t);
                g.players[1 - seat]
                    .battle
                    .push(Instance::new(20, vec![DELETE.number.into()]));
                let mut e = Engine::new(g, &r);
                let before = e.committed().memory;
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                finish(&mut e, &r, step, accept);
                assert_eq!(e.committed().memory, before);
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1)
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .filter(|i| i.stack_top().is_some_and(|c| c == TAMER.number))
                        .count(),
                    if accept { 2 } else { 1 }
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 10)
                        .expect("original Tamer")
                        .stack()
                        .len()
                        .saturating_sub(1),
                    usize::from(!accept)
                );
                assert!(
                    !e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == TAMER.number)
                );
            }
        }
    }
}
