//! BT20-007 Dracomon（ドラコモン） — Digimon / Red / Lv.3 / DP 1000 / play cost 3 / Rookie / Data / [Dragon].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect] [Special Digivolution Condition] [Digivolve] [Bebydomon]: Cost 0
//!   [Start of Your Main Phase] By trashing 1 card with [Dracomon] or [Examon] in its text in your hand,
//!     ＜Draw 1＞ and gain 1 memory.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q4290 — the trashable card is a card with [Dracomon] in its text OR a card with [Examon] in its
//!   text. Q4291 — "X in its text" = X appears in the card's name / traits / effects / inherited /
//!   (Rule) / digivolution requirements / DNA / DigiXros / burst / App Fusion / Link / Assembly (so
//!   e.g. a [Dracomon]-text card need not be named Dracomon). Modelled by `has_dracomon_examon_in_text`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_007::TRASH_GATE;
use crate::decision::prompt::catalog::bt20_007::TRASH_PICK;

// [Start of Your Main Phase] By trashing 1 [Dracomon]/[Examon]-text card in hand, ＜Draw 1＞ + memory.
const START_MAIN_TRASH_FOR_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::bt20_007::TEXT_DRACOMONEXAMON.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![
            Op::Draw { player: p, n: 1 },
            Op::GainMemory {
                player: p,
                delta: 1,
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT20-007",
    name: "ドラコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Bebydomon]: Cost 0 (bare-name §2-3-1 line).
        DigivolveReq {
            name_exact: Some("ベビドモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON],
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
            "[Start of Your Main Phase] By trashing 1 card with [Dracomon] or [Examon] in its text in your hand, ＜Draw 1＞ and gain 1 memory.",
            "【自分のメインフェイズ開始時】自分の手札から、「ドラコモン」/「エグザモン」の記述があるカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
            "【我方主要階段開始時】從我方手牌中，廢除1張有記載「天龍獸」/「艾克薩獸」的卡片，並《1抽》、記憶體+1。",
            "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张记述有“龙仔兽”/“艾可萨兽”的卡牌，并《抽1张卡》，且内存值+1。",
        ),
    }],
    effects: &[Effect::staged(
        When::StartOf(Phase::Main),
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &START_MAIN_TRASH_FOR_DRAW_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dracomon]-text card (named, so name-contains true) to pay the cost with.
    static DRACO_TEXT: CardDef = CardDef {
        number: "T-DRACO",
        name: "ドラコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-[Dracomon]/[Examon]-text card (can't pay the cost).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BEBYDOMON: CardDef = CardDef {
        number: "T-BEBY",
        name: "ベビドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DRACO_TEXT, &PLAIN, &BEBYDOMON])
    }

    // [Start of Your Main Phase]: trash a [Dracomon]-text card → draw 1 and gain 1 memory.
    #[test]
    fn start_main_trashes_for_draw_and_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-007"]));
        g.players[0].hand = vec!["T-DRACO".into(), "T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        // [Start of Your Main Phase] fires when the Main phase is entered (Breeding → Main).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Pick the [Dracomon]-text card (only candidate) to trash.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory");
        // Trash 1 (−1), draw 1 (+1) → net hand size unchanged but the [Dracomon] card is now in trash.
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DRACO".to_string()),
            "the [Dracomon]-text card was trashed"
        );
        assert_eq!(c.players[0].hand.len(), hand_before, "−1 trash +1 draw");
    }

    // §15-7-2: declining the trash cost pays nothing and grants nothing.
    #[test]
    fn declining_grants_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-007"]));
        g.players[0].hand = vec!["T-DRACO".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 0, "no memory gained on decline");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRACO".to_string()),
            "nothing trashed on decline"
        );
    }

    // Inherited [Your Turn] +2000 DP while buried as a digivolution card.
    #[test]
    fn inherited_grants_2000_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        // BT20-007 buried under a Lv.4 top → its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT20-007", "T-DRACO"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            2000 + 2000,
            "+2000 on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
