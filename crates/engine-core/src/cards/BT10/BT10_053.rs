//! BT10-053 Ajatarmon（アヤタラモン） — Green Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Vegetation], Vaccine.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [Main][Once Per Turn] By suspending 1 of your green Digimon, you may play 1 Digimon card
//!           with [Vegetation], [Plant], or [Fairy] in one of its traits and 3000 DP or less from
//!           your hand without paying its play cost.
//! Inherited: [Your Turn][Once Per Turn] When an effect suspends one of your Digimon, gain 1 memory.
//! Security: (none)
//!
//! - effect[0] `[Main][Once Per Turn]` (`When::Main` via `Action::ActivateMain`): the §15-7 cost is
//!   "suspend 1 of your green Digimon" — Q1977: you may suspend Ajatarmon ITSELF (no self-exclusion;
//!   the cost candidate set is `Filter::your_digimon().color(Green)` unsuspended). The benefit is
//!   "play 1 [Vegetation]/[Plant]/[Fairy]-trait Digimon ≤3000 DP from your hand free". Decision UX:
//!   a labeled yes/no gate (the whole "By …, you may play" is optional), then the green-Digimon
//!   suspend pick, then the hand-card pick (mandatory once opted in) → `Op::Suspend{by_effect}` +
//!   `Op::PlayCardFromZone{Hand, free}`. No green Digimon ⇒ no offer; §15-7-5: an empty hand only
//!   leaves the play half with nothing to do, so it never withholds the choice.
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenSuspended`): when an EFFECT suspends one of
//!   YOUR Digimon (`Event::Suspended { owner == controller, by_effect }`), gain 1 memory. Q1978: a
//!   ＜Blitz＞ attack-declare suspend is NOT "by an effect" → does not fire (gated on `by_effect`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_053::MAIN_GATE;
use crate::decision::prompt::catalog::bt10_053::PLAY_PICK;
use crate::decision::prompt::catalog::bt10_053::SUSPEND_PICK;

/// "a Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits and 3000 DP or less" —
/// Q1971-precedent: any trait CONTAINING "Plant" counts. Shared by BT10-053/057's veg-line filters.
pub fn veg_plant_fairy_le3000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_dp_at_most(3000)
        // 「特徴に「植物型」か「妖精型」を含む」
        && (crate::card_query::catalog::bt10_053::TRAIT_CONTAINS_1.matches(&d) || crate::card_query::catalog::bt10_053::TRAIT_CONTAINS_2.matches(&d))
}

/// §15-8-4-4-1: declarable only with an unsuspended green Digimon to pay with (Q1977 — self
/// counts). §15-7-5: the hand is NOT part of the declaration test — the condition an
/// activation-type box must be able to perform is the COST.
fn can_declare_the_suspend_cost(ctx: &Ctx) -> bool {
    !ctx.all_digimons(Filter::your_digimon().color(Color::Green).suspended(false))
        .is_empty()
}

const MAIN_PLAY_VEG_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // The §15-7 cost candidates: the controller's UNSUSPENDED green field Digimon (incl. self, Q1977).
            let suspend_cands: Vec<Iid> =
                ctx.all_digimons(Filter::your_digimon().color(Color::Green).suspended(false));
            // §15-7-2: no payable cost ⇒ the whole optional clause is skipped. §15-7-5: nothing eligible
            // in hand only leaves the play half with nothing to do — the choice is still offered.
            if suspend_cands.is_empty() {
                return Vec::new();
            }
            suspend_cands
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;

        // §15-8-3-7: the hand is read after the suspend was paid.
        let play_cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(veg_plant_fairy_le3000))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_idx, _)) = play_cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

fn inherited_effect_suspend_gain_memory(ctx: &Ctx) -> RunResult {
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
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-053",
    name: "アヤタラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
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
                "[Your Turn][Once Per Turn] When an effect suspends one of your Digimon, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のデジモンが効果でレストしたとき、メモリー+1。",
                "【我方回合】［每回合1次］我方的數碼寶貝因效果而休息時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的数码宝贝因效果转换为休息状态时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] By suspending 1 of your green Digimon, you may play 1 Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits and 3000 DP or less from your hand without paying its play cost.",
                "【メイン】[ターンに1回]緑の自分のデジモン1体をレストさせることで、自分の手札から、特徴に「植物型」か「妖精型」を含むDP3000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】［每回合1次］使我方1隻綠色數碼寶貝休息，並從我方手牌中，1張含有「植物型」或「妖精型」特徵DP值3000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】[每回合1次]可将我方的1只绿色数码宝贝转换为休息状态，并可以从我方的手牌中不支付费用登场1张特征中包含“植物型”或“妖精型”且DP不高于3000的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(can_declare_the_suspend_cost)),
                stages: &MAIN_PLAY_VEG_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_effect_suspend_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEG3000: CardDef = CardDef {
        number: "T-VEG",
        name: "Vegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    static VEG4000: CardDef = CardDef {
        number: "T-VG4",
        name: "Bigvegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: suspend a green Digimon (here Ajatarmon itself, Q1977) → play a 3000-DP veg Digimon free.
    #[test]
    fn main_suspends_green_and_plays_veg_free() {
        let reg = Registry::new(vec![&CARD, &VEG3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-053"], false)); // Ajatarmon (the only green Digimon)
        g.players[0].hand = vec!["T-VEG".into()];
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    e.answer_choice(Answer::Iids(vec![1])) // suspend Ajatarmon itself (Q1977)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])), // play the veg card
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
            "Ajatarmon suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEG")),
            "the veg Digimon was played"
        );
        assert_eq!(
            before_mem, c.memory,
            "played for free (no memory paid for the play)"
        );
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST53",
        name: "Hostmon53",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // inherited [Your Turn][OPT] `When::WhenSuspended`: Ajatarmon must be BURIED (not top) for
    // ActiveAt::Inherited to be live. An effect suspending the carrier → gain 1 memory.
    #[test]
    fn inherited_gains_memory_when_effect_suspends_carrier() {
        static SUSP: CardDef = CardDef {
            number: "T-SUS53B",
            name: "Suspender53B",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        // Ajatarmon BURIED under a bigger host — the inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT10-053", "T-HOST53"], false));
        g.players[0].battle.push(inst(2, &["T-SUS53B"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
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
            "the carrier was suspended"
        );
        assert_eq!(
            c.memory, 1,
            "inherited box gained 1 memory when an effect suspended the carrier"
        );
    }

    // §15-7-5 (ruling 99): a 4000-DP veg Digimon is NOT eligible (>3000), so the play half can do
    // nothing — and the box is still declarable and the gate still asked. Saying yes really
    // suspends the green Digimon, nothing is played, and no §15-7-2 "not executed" line appears.
    #[test]
    fn the_suspend_gate_is_offered_with_only_an_over_3000_hand_card() {
        let reg = Registry::new(vec![&CARD, &VEG4000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-053"], false));
        g.players[0].hand = vec!["T-VG4".into()];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "§15-8-4-4-1 asks only whether the COST can be performed"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);

        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::Idle,
            "the play half asks nothing — no ≤3000 candidate in hand"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-VG4".to_string()),
            "the 4000-DP card stays in hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // §15-8-4-4-1: the suspend cost needs an unsuspended green Digimon (Q1977: self counts), so a
    // suspended Ajatarmon alone cannot declare the [Main].
    #[test]
    fn main_not_declarable_while_the_only_green_is_suspended() {
        let reg = Registry::new(vec![&CARD, &VEG3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-053"], true));
        g.players[0].hand = vec!["T-VEG".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "nothing unsuspended to pay with"
        );
        g.players[0].battle[0].suspended = false;
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "unsuspended, it can pay"
        );
    }
}
