//! BT26-004 Pagumon / パグモン — digi-egg; purple; Lv.2; DP None; play cost None.
//! Form: 幼年期; Attribute: None; Traits: レッサー型 / グローイングドーン / ビートブレイク.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [When Attacking] [Once Per Turn] By placing 1 card from your hand face down under any of your [Glowing Dawn] trait Tamers, ＜Draw 1＞.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【アタック時】[ターン1回]自分の手札1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置くことで、≪1ドロー≫。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］將我方1張手牌背面朝上放置在我方擁有「灼熱黎明」特徵的馴獸師下面，《1抽》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]可将我方1张手牌正面朝下置于我方拥有“光辉黎明”特征的驯兽师下方，并《抽1张卡》。
//! security_effect (zh-Hans): none
//! Q&A: Q6954, Q6955, Q6956, Q6957.
use crate::card_query::catalog::bt26_004 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_004::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: None,
        card_prompt: &HAND,
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(
                    Filter::your_digimon()
                        .card_type(Some(CardType::Tamer))
                        .with_trait(&query::GLOWING_DAWN),
                )
            },
            prompt: &HOST,
            auto_single: true,
        },
        cards: CostTamerCards::HandFaceDown,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-004",
    name: "パグモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[
        TypeTrait::LESSER,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By placing 1 card from your hand face down under any of your [Glowing Dawn] trait Tamers, ＜Draw 1＞.",
            "【アタック時】[ターン1回]自分の手札1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置くことで、≪1ドロー≫。",
            "【攻擊時】［每回合1次］將我方1張手牌背面朝上放置在我方擁有「灼熱黎明」特徵的馴獸師下面，《1抽》。",
            "【攻击时】[每回合1次]可将我方1张手牌正面朝下置于我方拥有“光辉黎明”特征的驯兽师下方，并《抽1张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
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
        number: "T538-004-F",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-004-H",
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
        number: "T538-004-T",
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

    #[test]
    fn attack_stores_hand_at_bottom_before_drawing_and_can_decline() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TAMER]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle.push(Instance::new(
                    1,
                    vec![CARD.number.into(), HOST.number.into()],
                ));
                let mut t = Instance::new(10, vec![TAMER.number.into()]);
                t.stack_mut().insert(0, StackCard::down(HOST.number.into()));
                g.players[seat].battle.push(t);
                g.players[seat].hand = vec![FILL.number.into()];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, accept);
                let t = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .expect("Tamer");
                assert_eq!(t.stack().len(), if accept { 3 } else { 2 });
                assert_eq!(
                    t.stack().first().expect("bottom").as_str(),
                    if accept { FILL.number } else { HOST.number }
                );
                assert!(!t.face_down_ids().is_empty());
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    if accept { 11 } else { 12 }
                );
                assert_eq!(e.committed().players[seat].hand.len(), 1);
            }
        }
    }
}
