//! BT23-049 Monodramon（モノドラモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Mini Dragon]·[CS].
//! Digivolve: Black Lv.2: Cost 0. [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait:
//!   Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 card with the [Dragonkin], [Cyborg], [Device] or [CS]
//!     trait from your hand, ＜Draw 1＞ and gain 1 memory.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_049::TRASH_GATE;
use crate::decision::prompt::catalog::bt23_049::TRASH_PICK;

/// "1 card with the [Dragonkin], [Cyborg], [Device] or [CS] trait".
fn cost_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt23_049::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt23_049::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt23_049::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::bt23_049::TRAIT_EXACT_4.matches(&d)
}

const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| cost_trait(d),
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
    number: "BT23-049",
    name: "モノドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::CS],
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
            "[Start of Your Main Phase] By trashing 1 card with the [Dragonkin], [Cyborg], [Device] or [CS] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
            "【自分のメインフェイズ開始時】自分の手札から、特徴に「竜人型」/「サイボーグ型」/「デヴァイス」/「CS」を持つカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
            "【我方主要階段開始時】從我方手牌中，廢除1張擁有「龍人型」/「生化型」/「裝置」/「CS」特徵的卡片，《1抽》、記憶體+1。",
            "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“龙人型”/“改造型”/“装置”/“CS”特征的卡牌，并《抽1张卡》，且内存值+1。",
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
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAGONKIN: CardDef = CardDef {
        number: "T-DRK",
        name: "Drakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: trash the [Dragonkin] hand card → draw 1 + gain 1 memory.
    #[test]
    fn start_of_main_trashes_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &DRAGONKIN, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-049"]));
        g.players[0].hand = vec!["T-DRK".into(), "T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires the start-of-Main box
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the trait-matching card is offered.
                    assert_eq!(options, vec!["T-DRK".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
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
                .trash
                .iter()
                .any(|card| card.number() == &"T-DRK".to_string()),
            "the cost card was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "trashed 1, drew 1 (net hand size unchanged)"
        );
        assert_eq!(crate::memory_from(c, 0), 6, "gained 1 memory");
    }

    // Declining the "by" cost leaves everything untouched.
    #[test]
    fn declining_the_cost_does_nothing() {
        let reg = Registry::new(vec![&CARD, &DRAGONKIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-049"]));
        g.players[0].hand = vec!["T-DRK".into()];
        g.players[0].deck = vec!["T-DRK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(c.players[0].hand.len(), 1, "nothing drawn");
        assert_eq!(crate::memory_from(c, 0), 5, "no memory gained");
    }

    // Inherited [All Turns] +1000 DP while buried.
    #[test]
    fn inherited_grants_1000_dp() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-049", "T-TOP"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 1000,
            "inherited +1000 DP"
        );
    }
}
