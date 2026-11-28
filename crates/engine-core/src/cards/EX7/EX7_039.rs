//! EX7-039 Jazamon（ジャザモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Bird Dragon].
//! Digivolve: Black/Red Lv.2: Cost 0 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 card with the [Rock Dragon] or [Earth Dragon] trait in
//!     your hand, ＜Draw 1＞ and gain 1 memory.
//!   (Rule) Trait: Has [Machine Dragon] Type.
//! [Inherited]
//!   [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_039::PAY_GATE;
use crate::decision::prompt::catalog::ex7_039::PAY_PICK;

/// A [Rock Dragon] or [Earth Dragon] trait card (any card type — the hand-trash cost candidate).
fn rock_or_earth_dragon(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex7_039::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex7_039::TRAIT_EXACT_2.matches(&d)
}

/// `[Start of Your Main Phase]`: by trashing 1 [Rock Dragon]/[Earth Dragon] hand card, ＜Draw 1＞ and
/// gain 1 memory. Optional §15-7 pay — gate first, then the mandatory pick.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| rock_or_earth_dragon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &PAY_PICK,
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
    number: "EX7-039",
    name: "ジャザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    // §4-24 dual-colour Black/Red Lv.2 cost 0 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BIRD_DRAGON],
    rule_traits: &["機竜型"],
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
            "[Start of Your Main Phase] By trashing 1 card with the [Rock Dragon] or [Earth Dragon] trait in your hand, ＜Draw 1＞ and gain 1 memory.",
            "【自分のメインフェイズ開始時】自分の手札から、特徴に「岩竜型」/「地竜型」を持つカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
            "【我方主要階段開始時】從我方手牌中，廢除1張擁有「岩龍型」/「地龍型」特徵的卡片，並《1抽》、記憶體+1。",
            "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“岩龙型”/“地龙型”特征的卡牌，并《抽1张卡》，且内存值+1。",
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
        turn: TurnScope::OpponentTurn,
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

    static ROCKDRA: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK_DRAGON],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [Start of Your Main Phase]: trash a [Rock Dragon] hand card → ＜Draw 1＞ + gain 1 memory.
    #[test]
    fn start_of_main_trashes_then_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ROCKDRA, &PLAIN]);
        let mut g = base_game();
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.players[0].battle.push(inst(1, &["EX7-039"]));
        g.players[0].hand = vec!["T-PLAIN".into(), "T-ROCK".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Gate yes, then pick the single [Rock Dragon] candidate.
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|h| h == "T-ROCK"),
            "the [Rock Dragon] hand card was trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|h| h == "T-ROCK"),
            "…and landed in the trash"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "lost T-ROCK, gained 1 from the draw"
        );
        assert_eq!(crate::memory_from(c, 0), 4, "gained 1 memory (3 → 4)");
    }

    // REVERT-PROOF: no [Rock Dragon]/[Earth Dragon] hand card → the box does nothing (no gate).
    #[test]
    fn start_of_main_skips_without_candidate() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base_game();
        g.phase = Phase::Breeding;
        g.players[0].battle.push(inst(1, &["EX7-039"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-PLAIN".to_string()],
            "no eligible candidate — hand untouched"
        );
        assert_eq!(crate::memory_from(c, 0), 3, "no memory gained");
    }

    // Inherited [Opponent's Turn] +2000 DP: applies on the OPPONENT's turn, not on yours.
    #[test]
    fn inherited_opponent_turn_dp_2000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        // Stack: Jazamon (inherited), Hostmon (top).
        g.players[0].battle.push(inst(1, &["EX7-039", "T-HOST"]));
        g.turn = 1; // the OPPONENT's turn
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Opponent's Turn] +2000 DP applies on the opponent's turn"
        );
        g.turn = 0; // your own turn → the [Opponent's Turn] grant is off
        assert!(
            !crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "no +2000 DP on your own turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::OpponentTurn, 2000);
    }
}
