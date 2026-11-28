//! BT22-027 Ryugumon（リュウグウモン） — Digimon / Blue / Lv.6 / DP 11000 / play 11 / Mega / Data /
//!   [Mollusk][LIBERATOR]. (Rule) Trait: Has [Aquatic] Type.
//! Digivolve: Blue Lv.5: Cost 3.
//! [Effect]
//!   ＜Decode (Lv.5 w/[Aqua]/[Sea Animal] in any trait)＞
//!   [On Play] [When Digivolving] By placing 1 level 5 or lower Digimon card with [Aqua] or
//!     [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card,
//!     1 of your opponent's Digimon or Tamers can't suspend until their turn ends.
//!   [All Turns] [Once Per Turn] When effects add to this Digimon's digivolution cards, return 1 of
//!     your opponent's level 5 or lower Digimon to the bottom of the deck.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3377, §15-7.

use crate::cards::prelude::*;

static DEC: DecodeSpec = DecodeSpec {
    trait_fragments: &["水棲"],
    level: Some(5),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt22_027::PLACE_GATE;
use crate::decision::prompt::catalog::bt22_027::PLACE_PICK;
use crate::decision::prompt::catalog::bt22_027::RETURN_PICK;
use crate::decision::prompt::catalog::bt22_027::SUSPEND_PICK;

fn le5_aqua_sea(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 5)
        && has_aqua_trait(&d, &crate::card_query::catalog::bt22_027::TRAIT_CONTAINS_1)
}

/// The opponent's Digimon and Tamers (Tamers aren't `Filter::opponent_digimon()` targets).
fn opponent_lock_targets(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .map(|inst| inst.iid())
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .collect()
}

/// `[On Play]/[When Digivolving]`: by placing a Lv.5-or-lower [Aquatic]/[Sea Animal] hand Digimon as
/// this Digimon's bottom dvc, 1 opponent Digimon/Tamer can't suspend until their turn ends.
static PLACE_THEN_LOCK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: le5_aqua_sea,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board — the
            // placement itself can take an opponent Digimon off the field via effect[2].
            let targets = opponent_lock_targets(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &SUSPEND_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::Restrict {
                iid: target,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// `[All Turns][OPT]`: when a dvc is added to this Digimon, return 1 opponent Lv.5-or-lower Digimon
/// to the bottom of the deck.
fn on_dvc_added(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(5));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-027",
    name: "リュウグウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    properties: &[Property::Decode { spec: &DEC }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【登場時】【進化時】自分の手札から、特徴に「水棲」を含むLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】從我方手牌中，將1張含有「水棲」特徵Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元下面，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】可从我方的手牌中，将1张特征中包含“水栖”且等级不高于Lv.5的数码宝贝卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects add to this Digimon's digivolution cards, return 1 of your opponent's level 5 or lower Digimon to the bottom of the deck.",
                "【お互いのターン】[ターンに1回]このデジモンの進化元が効果で増えたとき、Lv.5以下の相手のデジモン1体をデッキの下に戻す。",
                "【雙方回合】［每回合1次］此數碼寶貝的進化元因效果而增加時，將對方1隻Lv.5以下的數碼寶貝放回卡組下面。",
                "【双方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，将对方1只等级不高于Lv.5的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_LOCK_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_LOCK_STAGES,
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_dvc_added(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AQ3: CardDef = CardDef {
        number: "T-AQ3",
        name: "Aq3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): digivolving into Ryugumon also offers the same
    // place-then-lock body.
    #[test]
    fn when_digivolving_places_and_locks() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &AQ3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"], false)); // digivolve source
        g.players[0].hand = vec!["BT22-027".into(), "T-AQ3".into()];
        g.players[0].deck = vec!["T-AQ3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let ryu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リュウグウモン");
        assert_eq!(ryu.stack_bottom().map(String::as_str), Some("T-AQ3"));
    }

    #[test]
    fn structure_decode_and_under_placed_trigger() {
        assert!(matches!(
            CARD.properties.first(),
            Some(Property::Decode { spec }) if spec.level == Some(5)
        ));
        assert!(CARD.effects.iter().any(|e| e.when == When::WhenUnderPlaced));
    }

    // [On Play]: place an [Aquatic] hand card under Ryugumon → lock 1 opponent; the placement then
    // fires the [All Turns] trigger, returning the opponent Lv.5 Digimon to the deck bottom.
    #[test]
    fn on_play_places_locks_and_returns() {
        let reg = Registry::new(vec![&CARD, &AQ3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-027".into(), "T-AQ3".into()];
        g.players[1].battle.push(inst(10, &["T-O5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let ryu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("リュウグウモン");
        assert_eq!(
            ryu.stack_bottom().map(String::as_str),
            Some("T-AQ3"),
            "placed at bottom"
        );
        assert_eq!(
            c.players[1].battle.len(),
            0,
            "the [All Turns] trigger returned the opponent Lv.5 to the deck bottom"
        );
    }

    // §15-7-5: an empty opponent board is the benefit's problem, not the offer's. The placement is
    // still offered and still paid; only the lock is skipped, and nothing reports a failed cost.
    #[test]
    fn the_place_gate_is_offered_with_no_opponent_to_lock() {
        let reg = Registry::new(vec![&CARD, &AQ3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-027".into(), "T-AQ3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLACE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLACE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the placement gate was offered with nothing to lock"
        );
        let c = e.committed();
        let ryu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("リュウグウモン");
        assert_eq!(
            ryu.stack_bottom().map(String::as_str),
            Some("T-AQ3"),
            "the cost was really paid — the hand card is the bottom digivolution card"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }
}
