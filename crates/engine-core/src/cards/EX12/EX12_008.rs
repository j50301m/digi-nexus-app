//! EX12-008 ToyAgumon（トイアグモン） — Digimon / Red / Lv.3 / DP 2000 / play cost 3 / Rookie / Vaccine /
//!   [Puppet]/[ME].
//! Digivolve: Red 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[ME] trait: Cost 0
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 card with the [Puppet] or [ME] trait from your hand,
//!   ＜Draw 1＞ and gain 1 memory.
//! [Inherited Effect]
//!   ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's
//!   unsuspended Digimon with the highest DP.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_008::TRASH_GATE;
use crate::decision::prompt::catalog::ex12_008::TRASH_PICK;

/// A card with the [Puppet] or [ME] trait.
fn puppet_or_me(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_008::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_008::TRAIT_EXACT_2.matches(&d)
}

/// `[Start of Your Main Phase]`: by trashing 1 [Puppet]/[ME] hand card, ＜Draw 1＞ and gain
/// 1 memory (§15-7 all-or-nothing by-cost; skipped silently with no matching hand card).
const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| puppet_or_me(d),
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
    number: "EX12-008",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.2 w/[ME] trait" — trait line, no colour gate.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::ME],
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
            "[Start of Your Main Phase] By trashing 1 card with the [Puppet] or [ME] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
            "【自分のメインフェイズ開始時】自分の手札から、特徴「パペット型」/「ME」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
            "【我方主要階段開始時】從我方手牌中，廢除1張擁有「玩偶型」/「ME」特徵的卡片，《1抽》、記憶體+1。",
            "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“玩偶型”/“ME”特征的卡牌，并《抽1张卡》，且内存值+1。",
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
        // [Inherited] ＜Raid＞ — active while a digivolution card, any turn.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Puppet]-trait hand card (the trash-cost target).
    static PUP: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A Lv.4 top so the inherited ＜Raid＞ box is live when ToyAgumon is buried.
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-008");
        assert_eq!(CARD.digivolve.len(), 2, "Red Lv.2 line + Lv.2 [ME] SDC");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ME"] && r.level == Some(2) && r.cost == 0)
        );
        assert!(test_base_traits(&CARD).any(|t| t == "パペット型"));
        assert_eq!(CARD.persistent.len(), 1, "the inherited ＜Raid＞ grant");
    }

    // [Start of Your Main Phase]: trash the [Puppet] hand card → draw 1 + gain 1 memory.
    #[test]
    fn start_of_main_trash_puppet_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &PUP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX12-008"]));
        g.players[0].hand = vec!["T-PUP".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PUP"),
            "the [Puppet] card was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 1 after paying the trash cost"
        );
        assert_eq!(crate::memory_from(c, 0), 3, "gained 1 memory (2 → 3)");
    }

    // Inherited ＜Raid＞: live only while EX12-008 is a digivolution card, not as the top.
    #[test]
    fn inherited_raid_only_when_buried() {
        let reg = Registry::new(vec![&CARD, &TOP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX12-008", "T-TOP4"])); // buried under a Lv.4 top
        g.players[0].battle.push(inst(2, &["EX12-008"])); // itself the top
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Raid, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "buried ToyAgumon grants its stack ＜Raid＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Raid),
            "as the top card the inherited box is dormant"
        );
    }
}
