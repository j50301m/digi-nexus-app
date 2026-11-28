//! BT20-008 Huckmon（ハックモン） — Digimon / Red / Lv.3 / DP 1000 / play cost 3 / Rookie / Data / [Mini Dragon].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect] [Start of Your Main Phase] By trashing 1 card with [Huckmon] or [Sistermon] in its name or
//!   the [Royal Knight] trait in your hand, ＜Draw 1＞ and gain 1 memory.
//! [Inherited] [Your Turn] All of your Digimon get +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_008::TRASH_GATE;
use crate::decision::prompt::catalog::bt20_008::TRASH_PICK;

// [Start of Your Main Phase] By trashing 1 [Huckmon]/[Sistermon]-name OR [Royal Knight]-trait card in
// hand, ＜Draw 1＞ + memory.
const START_MAIN_TRASH_FOR_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| {
            huckmon_sistermon_or_rk(
                &d,
                &crate::card_query::catalog::bt20_008::NAME_CONTAINS_1,
                &crate::card_query::catalog::bt20_008::NAME_CONTAINS_2,
                &crate::card_query::catalog::bt20_008::TRAIT_EXACT_1,
            )
        },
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
    number: "BT20-008",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[EffectText {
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
            "[Start of Your Main Phase] By trashing 1 card with [Huckmon] or [Sistermon] in its name or the [Royal Knight] trait in your hand, ＜Draw 1＞ and gain 1 memory.",
            "【自分のメインフェイズ開始時】自分の手札から、名称に「ハックモン」/「シスタモン」を含むか特徴に「ロイヤルナイツ」を持つカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
            "【我方主要階段開始時】從我方手牌中，廢除1張名稱包含「哈克獸」/「修女獸」或擁有「皇家騎士」特徵的卡片，並《1抽》、記憶體+1。",
            "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张名称中包含“哈克兽”/“修女兽”或拥有“皇家骑士”特征的卡牌，并《抽1张卡》，且内存值+1。",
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
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Knight]-trait card (name NOT Huckmon/Sistermon) to pay the cost with.
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(15),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    // A non-qualifying card (can't pay the cost).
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &RK, &PLAIN])
    }

    // [Start of Your Main Phase]: trash a [Royal Knight]-trait card → draw 1 and gain 1 memory.
    #[test]
    fn start_main_trashes_rk_for_draw_and_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // Breeding → Main fires the trigger
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-008"]));
        g.players[0].hand = vec!["T-RK".into(), "T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let hand_before = g.players[0].hand.len();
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
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory");
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-RK".to_string()),
            "the [Royal Knight] card was trashed"
        );
        assert_eq!(c.players[0].hand.len(), hand_before, "−1 trash +1 draw");
    }

    // §15-7-2: with no qualifying card the gate never appears (the [Start of Main] does nothing).
    #[test]
    fn no_qualifying_card_no_effect() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-008"]));
        g.players[0].hand = vec!["T-PLAIN".into()]; // no Huckmon/Sistermon/Royal Knight
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::AdvancePhase),
            StepResult::Idle,
            "no gate raised"
        );
        let c = e.committed();
        assert_eq!(c.memory, 0, "nothing happened");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string())
        );
    }

    // Inherited [Your Turn]: ALL of your Digimon get +1000 DP.
    #[test]
    fn inherited_buffs_all_your_digimon_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        // BT20-008 buried under iid 1; iid 2 is another friendly Digimon (also +1000).
        g.players[0].battle.push(inst(1, &["BT20-008", "T-RK"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            13000 + 1000,
            "carrier +1000"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000 + 1000,
            "other friendly +1000"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 1000);
    }
}
