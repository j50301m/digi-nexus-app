//! BT13-050 Sunflowmon（サンフラウモン） — Green Digimon / Lv.4 / DP 3000 / play 4 / digivolve: Green Lv.3 cost 2.
//! Traits: Vegetation · Form Champion · Attribute Data.
//! [Effect] [Main] By suspending this Digimon, 1 of your Digimon may digivolve into a Digimon card
//!   with [Fairy] in one of its traits in the hand for the digivolution cost. When it would digivolve
//!   by this effect, reduce the digivolution cost by 2.
//! [Inherited] [Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green
//!   Tamer, reduce the digivolution cost by 1.
//! [Security] (none)
//!
//! References: §2-3-5-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_050::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt13_050::SOURCE_PICK;
use crate::decision::prompt::catalog::bt13_050::TARGET_PICK;

/// 「特徴に「妖精型」を含む」デジモンカード
fn fairy_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt13_050::TRAIT_CONTAINS_1.matches(&d)
}

/// "if you have a green Tamer" — a Tamer whose effective colours include green.
fn has_green_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
            && ctx
                .game
                .effective_colors(ctx.registry, &i.iid())
                .contains(&Color::Green)
    })
}

/// The hand slots `source` could digivolve into, narrowed to the [Fairy] cards this effect prints.
fn fairy_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt13_050::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &fairy_digimon,
    )
}

/// Your Digimon with at least one hand [Fairy] card to digivolve into.
fn valid_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| !fairy_slots(ctx, s.clone()).is_empty())
        .collect()
}

// Pay the optional suspend condition first; the subsequent digivolution remains optional.
static MAIN_DIGIVOLVE_FAIRY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DIGIVOLVE_GATE),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // §15-8-3-7: source, target and the line cost are read after the suspend was paid.
            // Pick the SOURCE (only those some hand [Fairy] card can digivolve from).
            let sources = valid_sources(ctx);
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            // Offer only the hand [Fairy] cards THIS source can reach.
            let targets = fairy_slots(ctx, source.clone());
            let opts: Vec<CardId> = targets
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&j) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = targets.get(j) else {
                return Ok(Outcome::Nothing);
            };
            // "for the digivolution cost … reduce by 2" — the reduction is on the cost PAID, so the
            // executor prices the line and subtracts it there.
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 2 },
                requirements: crate::effect_evolution::catalog::bt13_050::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }
    }),
});

/// Inherited `[Your Turn][Once Per Turn]` `When::WouldDigivolve` cost reducer (shared shape with
/// BT13-049): with a green Tamer in play, the carrier's digivolve costs 1 less.
fn inherited_would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    if !has_green_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-050",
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
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Digimon, 1 of your Digimon may digivolve into a Digimon card with [Fairy] in one of its traits in the hand for the digivolution cost. When it would digivolve by this effect, reduce the digivolution cost by 2.",
                "【メイン】このデジモンをレストさせることで、自分のデジモン1体を手札の特徴に「妖精型」を含むデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
                "【主要】使此數碼寶貝休息，我方1隻數碼寶貝可以耗費進化消耗值進化成手牌中含有「妖精型」特徵的數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
                "【主要】可将此数码宝贝转换为休息状态，并可以支付进化费用将我方1只数码宝贝进化成手牌中的特征中包含“妖精型”的数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが進化するとき、緑の自分のテイマーがいるなら、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化時，若場上存在我方綠色馴獸師，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化时，若我方的场上存在绿色驯兽师，则需支付的费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_DIGIVOLVE_FAIRY_STAGES,
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_digivolve_reduce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 green source the Fairy card can digivolve from.
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand [Fairy] Lv.5 whose printed line is Green Lv.4 cost 5 (its cheapest accepting line for a
    // Lv.4 source). This fixture chooses another Lv.4; the suspended Sunflowmon is also eligible.
    static FAIRY5: CardDef = CardDef {
        number: "T-FAIRY5",
        name: "ライラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::FAIRY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Main]: suspend Sunflowmon, digivolve a Green4 source into a hand [Fairy] (line cost 5 − 2 = 3).
    #[test]
    fn main_suspends_self_and_digivolves_fairy_for_reduced_cost() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &FAIRY5, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-050"], false)); // Sunflowmon (suspends as cost)
        g.players[0].battle.push(inst(2, &["T-G4"], false)); // the Lv.4 source to digivolve
        g.players[0].hand = vec!["T-FAIRY5".into()];
        g.players[0].deck = vec!["T-G3".into(); 3]; // §8-1-3 draw filler
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Sunflowmon suspended (cost)"
        );
        let src = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-FAIRY5"),
            "source digivolved into the Fairy card"
        );
        // memory: 10 − (5 line cost − 2) = 10 − 3 = 7; then §8-1-3 draw doesn't touch memory.
        assert_eq!(c.memory, 7, "Fairy line cost 5 − 2 = 3 (10 → 7)");
    }

    /// §2-3-5-2: "reduce the digivolution cost by 2" reduces what is PAID. The opponent's
    /// "digivolution cost +1" raises the cost first, so a printed 1 becomes 1 + 1 − 2 = 0 — not the
    /// 1 you get by flooring the card's own subtraction before the surcharge is added.
    #[test]
    fn the_reduction_lands_after_the_opponents_surcharge() {
        // A cheap hand [Fairy]: green Lv.4 line, printed cost 1.
        static FAIRY_CHEAP: CardDef = CardDef {
            number: "T-FAIRY1",
            name: "Cheapmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::FAIRY],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(4),
                cost: 1,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        // The opponent's 「支払う進化コスト+1」 (EX3-016 / EX3-019 family).
        static SURCHARGE: CardDef = CardDef {
            number: "T-SUR",
            name: "Surchargemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            opponent_digivolve_surcharge: 1,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREEN3, &FAIRY_CHEAP, &GREEN4, &SURCHARGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-050"], false));
        g.players[0].battle.push(inst(2, &["T-G4"], false)); // bare source → the surcharge bites
        g.players[0].hand = vec!["T-FAIRY1".into()];
        g.players[0].deck = vec!["T-G3".into(); 3];
        g.players[1].battle.push(inst(3, &["T-SUR"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-FAIRY1"),
            "the source digivolved"
        );
        assert_eq!(c.memory, 10, "1 printed + 1 surcharge − 2 = 0 memory paid");
    }

    // [Main]: already suspended → the suspend-self cost is unpayable → nothing.
    #[test]
    fn main_unpayable_when_suspended() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &FAIRY5, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-050"], true)); // already suspended
        g.players[0].battle.push(inst(2, &["T-G4"], false));
        g.players[0].hand = vec!["T-FAIRY5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        // run fail-closes (no decision) → Idle, hand untouched.
        let mut r = r;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FAIRY5".to_string()),
            "no digivolve (cost unpayable)"
        );
    }

    // box1 [Inherited][WouldDigivolve]: BT13-050 buried under the stack top, a green Tamer in play →
    // the carrier's next digivolution costs 1 less.
    #[test]
    fn inherited_would_digivolve_reduces_cost_with_green_tamer() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static NEXT: CardDef = CardDef {
            number: "T-NEXT",
            name: "Nextmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(4),
                cost: 5,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-GTAMER",
            name: "GreenTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &NEXT, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5; // 5 for the digivolve cost 5 − 1 = 4
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-050", "T-TOP"], false)); // BT13-050 buried under the top
        g.players[0].battle.push(inst(2, &["T-GTAMER"], false)); // green Tamer
        g.players[0].hand = vec!["T-NEXT".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-NEXT"),
            "the digivolve completed"
        );
        assert_eq!(
            c.memory, 1,
            "digivolve cost 5 − 1 (green Tamer) = 4 (5 → 1)"
        );
    }

    // §15-7-5: the "by suspending this Digimon" cost is payable, so the [Main] is declarable and the
    // gate is offered with no hand [Fairy] card to digivolve into — Sunflowmon really suspends.
    #[test]
    fn the_suspend_gate_is_offered_with_no_fairy_card_in_hand() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &FAIRY5, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-050"], false));
        g.players[0].battle.push(inst(2, &["T-G4"], false));
        g.players[0].hand = vec![]; // nothing to digivolve into
        g.players[0].deck = vec!["T-G3".into(); 3];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "the cost is payable, so the [Main] is declarable"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &FAIRY5, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT13-050"], false)));
        g.players[0].battle.push(inst(2, &["T-G4"], false));
        g.players[0].hand = vec!["T-FAIRY5".into()];
        g.players[0].deck = vec!["T-G3".into(); 3];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Sunflowmon cannot declare the [Main]: {legal:?}"
        );
    }
}
