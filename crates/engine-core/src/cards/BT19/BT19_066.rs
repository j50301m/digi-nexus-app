//! BT19-066 Gizamon（ギザモン） — Digimon / Purple·Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Sea Animal].
//! Digivolve: Purple Lv.2: Cost 1 / Black Lv.2: Cost 1 (the two single-colour OR lines of the printed
//!   "Purple/Black" cost-area requirement, §4-24 — NEVER one `&[Purple,Black]` AND line). PLUS
//!   [Special Digivolution Condition] [Digivolve] [Pagumon]: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card with the [Composite] or [Wicked God] trait in your hand, ＜Draw 2＞.
//! [Inherited] ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_066::TRASH_GATE;
use crate::decision::prompt::catalog::bt19_066::TRASH_PICK;

/// A card (any type) with the [Composite] or [Wicked God] trait.
fn composite_or_wicked_god(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt19_066::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt19_066::TRAIT_EXACT_2.matches(&d)
}
// [On Play]: by trashing 1 [Composite]/[Wicked God] card from hand, ＜Draw 2＞.
const ON_PLAY_TRASH_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| composite_or_wicked_god(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT19-066",
    name: "ギザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Pagumon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("パグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SEA_ANIMAL],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By trashing 1 card with the [Composite] or [Wicked God] trait in your hand, ＜Draw 2＞.",
            "【登場時】自分の手札から、特徴に「合成型」/「邪神型」を持つカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】從我方手牌中，廢除1張擁有「合成型」/「邪神型」特徵的卡片，並《2抽》。",
            "【登场时】可从我方的手牌中，丢弃1张拥有“合成型”/“邪神型”特征的卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_TRASH_DRAW_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static COMPOSITE: CardDef = CardDef {
        number: "T-CMP",
        name: "Compositemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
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

    #[test]
    fn dual_lines_and_special_pagumon_line() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("パグモン") && r.cost == 0)
        );
    }

    // Inherited ＜Blocker＞: unconditional on the carrier.
    #[test]
    fn inherited_blocker_unconditional() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-066", "T-F"])); // Gizamon buried, plain top
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "carrier gains inherited ＜Blocker＞"
        );
    }

    // [On Play]: trash a [Composite] card from hand → Draw 2.
    #[test]
    fn on_play_trashes_composite_then_draws_2() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Gizamon to play + a [Composite] card (the cost) in hand.
        g.players[0].hand = vec!["BT19-066".into(), "T-CMP".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into()]; // 2 to draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CMP"),
            "the [Composite] card was trashed"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-CMP"),
            "left the hand"
        );
        // hand after: drew 2 fillers (the played Gizamon left the hand; the Composite was trashed).
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-F").count(),
            2,
            "＜Draw 2＞ added two cards to hand"
        );
    }

    // [On Play] with NO [Composite]/[Wicked God] card in hand → the cost can't be paid, no draw.
    #[test]
    fn on_play_no_matching_card_no_draw() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-066".into(), "T-F".into()]; // no [Composite]/[Wicked God]
        g.players[0].deck = vec!["T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "no draw happened (cost unpayable)"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
