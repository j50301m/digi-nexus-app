//! BT10-048 Sunflowmon（サンフラウモン） — Green Digimon, Lv.4, DP 3000, play cost 4, Champion, [Vegetation], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [When Digivolving] By suspending 1 of your green Digimon, you may play 1 Digimon card with
//!         [Vegetation], [Plant], or [Fairy] in one of its traits and 3000 DP or less from your hand
//!         without paying its play cost.
//! Inherited: [Your Turn][Once Per Turn] When an effect suspends one of your Digimon, ＜Draw 1＞. (Draw
//!         1 card from your deck.)
//! Security: (none)
//!
//! References: Q1971, Q1974, §15-7, §15-7-5, §15-9.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_048::COST_GATE;
use crate::decision::prompt::catalog::bt10_048::COST_PICK;
use crate::decision::prompt::catalog::bt10_048::PLAY_PICK;

/// "Digimon card with [Vegetation]/[Plant]/[Fairy] in one of its traits and 3000 DP or less."
fn veg_plant_fairy_le3000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.dp().matches(|dp| dp <= 3000)
        // 「特徴に「植物型」か「妖精型」を含む」
        && (crate::card_query::catalog::bt10_048::TRAIT_CONTAINS_1.matches(&d) || crate::card_query::catalog::bt10_048::TRAIT_CONTAINS_2.matches(&d))
}

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // Cost candidates: your UNSUSPENDED green Digimon (§15-7-2 fail-closed — a suspended one can't pay).
            let green_digimon: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon().color(Color::Green).suspended(false))
                .into_iter()
                .filter(|iid| !ctx.restricted(iid, Restriction::Suspend))
                .collect();
            // §15-7-5: only the suspend decides whether to ask. A hand with nothing playable leaves the
            // play half with nothing to do, which is the player's call, not a reason to skip the question.
            if green_digimon.is_empty() {
                return Vec::new();
            }
            green_digimon
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;

        // §15-8-3-7: the hand is read after the suspend was paid.
        let hand_cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(veg_plant_fairy_le3000))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = hand_cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

fn inherited_on_your_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_digimon && m.by_effect)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-048",
    name: "サンフラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect suspends one of your Digimon, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】[ターンに1回]自分のデジモンが効果でレストしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】［每回合1次］我方的數碼寶貝因效果而休息時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当我方的数码宝贝因效果转换为休息状态时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By suspending 1 of your green Digimon, you may play 1 Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits and 3000 DP or less from your hand without paying its play cost.",
                "【進化時】緑の自分のデジモン1体をレストさせることで、自分の手札から、特徴に「植物型」か「妖精型」を含むDP3000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】使我方1隻綠色數碼寶貝休息，並從我方手牌中，1張含有「植物型」或「妖精型」特徵DP值3000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可将我方的1只绿色数码宝贝转换为休息状态，并可以从我方手牌中不支付费用登场1张特征中包含“植物型”或“妖精型”且DP不高于3000的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_your_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green Digimon to pay the suspend cost.
    static GREENMON: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Fairy] Digimon, DP 2000 ≤ 3000 — the play candidate.
    static FAIRY2000: CardDef = CardDef {
        number: "T-FAY",
        name: "Faymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    // A [Vegetation] Digimon at DP 4000 > 3000 — NOT a play candidate.
    static VEG4000: CardDef = CardDef {
        number: "T-VEG4",
        name: "Bigvegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: gate yes → suspend a green Digimon → play the ≤3000 [Fairy] from hand free.
    #[test]
    fn when_digivolving_suspends_and_plays() {
        let reg = Registry::new(vec![&CARD, &SRC3, &GREENMON, &FAIRY2000, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        // Source (will become Sunflowmon) + a separate green Digimon to suspend.
        g.players[0].battle = vec![inst(1, &["T-SRC3"], false), inst(2, &["T-GRN"], false)];
        g.players[0].hand = vec!["BT10-048".into(), "T-FAY".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // suspend cost: pick the OTHER green Digimon (iid 2).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the green Digimon was suspended as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FAY")),
            "the ≤3000 [Fairy] was played from hand for free"
        );
    }

    // §15-7-5 (ruling 99): a >3000 hand Digimon is not playable, so the play half can do nothing
    // — and the suspend is still offered. Saying yes really suspends the green Digimon (which is
    // itself worth something: it feeds the inherited draw below), nothing is played, and no
    // §15-7-2 "not executed" line appears.
    #[test]
    fn the_suspend_gate_is_offered_with_no_playable_hand_card() {
        let reg = Registry::new(vec![&CARD, &SRC3, &GREENMON, &VEG4000, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC3"], false), inst(2, &["T-GRN"], false)];
        g.players[0].hand = vec!["BT10-048".into(), "T-VEG4".into()]; // 4000 > 3000 → not playable
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);

        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::Idle,
            "the play half asks nothing — no ≤3000 candidate in hand"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEG4")),
            "the >3000 Digimon was not played"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // inherited [Your Turn]: an EFFECT suspending one of YOUR Digimon draws 1.
    #[test]
    fn inherited_draws_on_your_effect_suspend() {
        // A separate carrier with a [Main] that suspends a chosen friendly Digimon by effect.
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        // Suspend a friendly Digimon OTHER than self (the carrier).
                        let target = ctx
                            .all_digimons(
                                crate::FilterData::your_digimon().exclude(ctx.self_iid.clone()),
                            )
                            .into_iter()
                            .next();
                        Ok(match target {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Suspend { iid }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Carrier (iid 1) over a buried Sunflowmon (inherited box); a friendly target to suspend (iid 2).
        g.players[0].battle = vec![
            inst(1, &["BT10-048", "T-SUS"], false),
            inst(2, &["T-FILL"], false),
        ];
        g.players[0].deck = vec!["T-FILL".into()]; // the draw source
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the friendly Digimon was suspended by an effect"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the inherited box drew 1 on the by-effect friendly suspend"
        );
    }
}
