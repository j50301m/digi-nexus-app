//! BT17-030 Pulsemon（パルスモン） — Digimon / Yellow,Green / Lv.3 / DP 2000 / play 3 / digivolve Yellow,Green 1
//!   from Lv.2 / Rookie / Vaccine / [Beastkin]/[Abadin Electronics].
//! Effect: [Special Digivolution Condition] [Digivolve] [Bibimon]: Cost 0
//!         [Start of Your Main Phase] By placing 1 [Leon Alexander] from your hand as this
//!           Digimon's bottom digivolution card, if you have 3 or more security cards, gain 1
//!           memory. If you have 2 or fewer, ＜Recovery +1 (Deck)＞.
//! Inherited: [All Turns] While this Digimon has [Pulsemon] in its text, it gets +1000 DP.
//! Security: (none)
//! Q&A: Q2777 — if you DON'T perform the "by placing 1 [Leon Alexander]" action, the rest of the
//!   effect doesn't activate (a §15-7-2 cost; not paid ⇒ no benefit).
//!
//! Q&A references: Q2965.

use crate::card_query::catalog::bt17_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_030::PLACE_LEON_GATE;
use crate::decision::prompt::catalog::bt17_030::PLACE_LEON_PICK;

// [Start of Your Main Phase]: by placing 1 [Leon Alexander] from hand under self (bottom), then
// branch on security count: ≥3 → gain 1 memory; ≤2 → ＜Recovery +1 (Deck)＞.
static START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_LEON_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: |d| query::NAME_EXACT_1.matches(&d),
            bottom: true,
            prompt: &PLACE_LEON_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // The benefit branches on the security count of the post-cost board (§15-8-3-7);
            // the two branches are mutually exclusive (≥3 / ≤2).
            let sec = ctx.game.security_len(p);
            if sec >= 3 {
                ops.push(Op::GainMemory {
                    player: p,
                    delta: 1,
                });
            } else {
                ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-030",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Bibimon]: Cost 0 (exact name, colour-agnostic).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ビビモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] By placing 1 [Leon Alexander] from your hand as this Digimon's bottom digivolution card, if you have 3 or more security cards, gain 1 memory. If you have 2 or fewer, ＜Recovery +1 (Deck)＞.",
            "【自分のメインフェイズ開始時】自分の手札から、「レオン アレクサンダー」1枚をこのデジモンの進化元の下に置くことで、自分のセキュリティが3枚以上なら、メモリー+1。自分のセキュリティが2枚以下なら、≪リカバリー+1《デッキ》≫。",
            "【我方主要階段開始時】從我方手牌中，將1張「列昂・亞歷山大」放置在此數碼寶貝的進化元下面，若我方安全區卡片有3張以上，記憶體+1。若我方安全區卡片在2張以下，《復活+1《卡組》》。",
            "【我方的主要阶段开始时】可从我方的手牌中，将1张“列昂·亚历山大”置于此数码宝贝的进化源最下方，若我方持有3张或更多安防卡牌，则内存值+1。若我方持有的安防卡牌不多于2张，则《恢复+1〈卡组〉》。",
        ),
    }],
    effects: &[Effect::staged(
        When::StartOf(Phase::Main),
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &START_OF_MAIN_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                inherited_pulsemon_condition(
                    ctx,
                    &crate::card_query::catalog::bt17_030::TEXT_PULSEMON,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEON: CardDef = CardDef {
        number: "T-LEON",
        name: "レオン アレクサンダー",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// A top that HAS [Pulsemon] in its text — §4-23-2: a Digimon's text is its top card's, so
    /// this is what makes the buried inherited box's own condition true.
    static PULSE_TOP: CardDef = CardDef {
        number: "BT16-047", // Achillesmon — on the [Pulsemon] text list, not named for it
        name: "アキレウスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase] with ≥3 security: place [Leon] under self (bottom), gain 1 memory.
    #[test]
    fn start_main_three_security_gains_memory() {
        let reg = Registry::new(vec![&CARD, &LEON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-030"]));
        g.players[0].hand = vec!["T-LEON".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "gained 1 memory (≥3 security branch)");
        // [Leon] went to the BOTTOM of Pulsemon's stack.
        let pulse = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("pulse");
        assert_eq!(
            pulse.stack_bottom().map(String::as_str),
            Some("T-LEON"),
            "Leon at the bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-LEON"),
            "Leon left the hand"
        );
    }

    // [Start of Your Main Phase] with ≤2 security: ＜Recovery +1 (Deck)＞ instead (security +1).
    #[test]
    fn start_main_two_security_recovery() {
        let reg = Registry::new(vec![&CARD, &LEON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-030"]));
        g.players[0].hand = vec!["T-LEON".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 2, "no memory gain on the ≤2 branch");
        assert_eq!(
            c.players[0].security.len(),
            3,
            "＜Recovery +1 (Deck)＞ added 1 security"
        );
    }

    // No [Leon Alexander] in hand: the cost can't be paid → the whole effect is skipped (Q2777).
    #[test]
    fn no_leon_no_effect() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-030"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::AdvancePhase),
            StepResult::Idle,
            "no question, no effect"
        );
        assert_eq!(
            e.committed().memory,
            2,
            "no memory gain without paying the cost"
        );
    }

    // The inherited [All Turns] Pulsemon-text grant: BT17-030 buried under a host gives +1000 DP
    // (it always has [Pulsemon] in its text).
    #[test]
    fn inherited_pulsemon_plus_1000() {
        let reg = Registry::new(vec![&CARD, &FILLER, &PULSE_TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        // Top = a 3000 Digimon, under = BT17-030 → +1000 from the inherited Pulsemon grant.
        g.players[0].battle.push(inst(1, &["BT17-030", "BT16-047"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "+1000 from Pulsemon-text inherited"
        );
    }

    /// §4-23-2: with the [Pulsemon] text on the BURIED card only, it is that card's text and not
    /// the Digimon's — the inherited box's own condition is not met, so no DP is granted.
    #[test]
    fn a_buried_pulsemon_text_card_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-030", "T-FILL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "the buried card's text is not the carrier's"
        );
    }
}
