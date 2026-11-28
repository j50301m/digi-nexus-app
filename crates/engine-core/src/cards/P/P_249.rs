//! P-249 ストラビモン — digimon; yellow; play 3; Lv 3; DP 1000.
//! Form: Hybrid; Attribute: Variable; Traits: 獣人型.
//! Digivolve: [{"colors": ["yellow", "blue"], "cost": 0, "level": 2}].
//! effect: 【自分のメインフェイズ開始時】自分の手札/トラッシュから、特徴「ハイブリッド体」を持つカード1枚をこのデジモンの進化元の下か進化元効果を持つ自分のテイマーの下に置くことで、そのデジモン/テイマーを手札の特徴「ハイブリッド体」を持つカードに支払うコスト-2で進化できる。
//! inherited_effect: 【消滅時】自分の手札から、進化元効果を持つテイマーカード1枚をコストを支払わず登場できる。
//! Q&A: Q7481.
use crate::card_query::catalog::p_249 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_249::*;

fn hosts(ctx: &Ctx) -> Vec<Iid> {
    let mut hosts = ctx.self_iid.clone().into_iter().collect::<Vec<_>>();
    hosts.extend(ctx.game.battle(ctx.controller).filter_map(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .filter(|d| d.is_tamer() && d.has_inherited_box())
            .map(|_| i.iid())
    }));
    hosts
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: |d| query::HYBRID.matches(&d),
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PICK),
        host: CostPlacementHost::Field {
            candidates: hosts,
            prompt: &HOST,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, paid| {
        let Some(target) = paid.paid().and_then(|p| p.placement_hosts().next()) else {
            return Ok(Outcome::Nothing);
        };
        let mode = crate::effect_evolution::catalog::p_249::RESPECT.mode();
        let payment = Payment::PrintedCost { discount: 2 };
        let candidates = ctx
            .effect_digivolve_candidates(
                &target,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| query::HYBRID.matches(&d),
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
fn inherited(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| d.is_tamer_card() && d.has_inherited_box(),
        &GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "P-249",
    name: "ストラビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Hybrid,
    attribute: Attribute::Variable,
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 [Hybrid] trait card from your hand or trash as this Digimon's bottom digivolution card or under any of your Tamers with inherited effects, that Digimon or Tamer may digivolve into a [Hybrid] trait card in the hand with the cost reduced by 2.",
                "【自分のメインフェイズ開始時】自分の手札/トラッシュから、特徴「ハイブリッド体」を持つカード1枚をこのデジモンの進化元の下か進化元効果を持つ自分のテイマーの下に置くことで、そのデジモン/テイマーを手札の特徴「ハイブリッド体」を持つカードに支払うコスト-2で進化できる。",
                "【我方主要階段開始時】從我方手牌/廢卡區中，將1張擁有「混合體」特徵的卡片放置在此數碼寶貝的進化元下面或我方持有進化元效果的馴獸師下面，該數碼寶貝/馴獸師可以耗費消耗值-2進化成手牌中擁有「混合體」特徵的卡片。",
                "【我方的主要阶段开始时】可从我方的手牌/废弃区中，将1张拥有“混合体”特征的卡牌置于此数码宝贝进化源最下方或我方拥有进化源效果的驯兽师最下方，并可以将该数码宝贝/驯兽师以需支付的费用-2进化成手牌中拥有“混合体”特征的卡牌。",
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
                "[On Deletion] You may play 1 Tamer card with inherited effects from your hand without paying the cost.",
                "【消滅時】自分の手札から、進化元効果を持つテイマーカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方手牌中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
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
                stages: &PAY,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: inherited,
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
                e.committed().players[0].battle[0]
                    .stack()
                    .len()
                    .saturating_sub(1),
                usize::from(accept)
            );
            assert_eq!(e.committed().memory, 9);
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

    static TAMER: CardDef = CardDef {
        number: "T537-L-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static EVO: CardDef = CardDef {
        number: "T537-L-EVO",
        name: "Hybrid",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        digivolve_onto_tamer: &[SpiritEvolution {
            color: Some(Color::Yellow),
            method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
            cost: SpiritCost::Memory(4),
            names: &[],
            ..SpiritEvolution::EMPTY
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
                    let Some(iid) = ctx.all_digimons(Filter::your_digimon()).first().cloned()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn hybrid_option_fee_goes_to_tamer_bottom_and_only_actual_receiver_evolves() {
        let r = Registry::new(vec![&CARD, &FILL, &FEE, &HOST, &TAMER, &EVO]);
        let mut g = setup();
        g.phase = Phase::Breeding;
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![FILL.number.into(), TAMER.number.into()]),
        ];
        g.players[0].hand = vec![FEE.number.into(), EVO.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::AdvancePhase));
        assert_eq!(step, StepResult::AwaitDecision);
        let kind = &e.decision().unwrap().kind;
        let chosen = match kind.selection_kind() {
            DecisionKind::ChooseMaterials {
                locations,
                constraints,
                min,
                ..
            } => {
                let host = locations
                    .iter()
                    .position(|l| l.as_ref().is_some_and(|l| l.iid == 2))
                    .unwrap();
                Answer::Indices(constraints.complete_selection(&[host], *min).unwrap())
            }
            other => panic!("expected joint card/host window: {other:?}"),
        };
        let step = answer(&mut e, &r, chosen);
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        let t = &e.committed().players[0].battle[1];
        assert_eq!(t.stack_bottom().map(String::as_str), Some(FEE.number));
        assert_eq!(t.stack()[1], FILL.number);
        assert_eq!(t.stack_top().map(String::as_str), Some(EVO.number));
        assert_eq!(e.committed().memory, 7);
    }
    #[test]
    fn inherited_deletion_free_plays_a_tamer_with_inherited_box() {
        let r = Registry::new(vec![&CARD, &FILL, &FEE, &HOST, &TAMER, &EVO, &DRIVER]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
            Instance::new(3, vec![DRIVER.number.into()]),
        ];
        g.players[0].hand = vec![TAMER.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
        finish(&mut e, &r, step, true);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number))
        );
        assert_eq!(e.committed().memory, 9);
    }
}
