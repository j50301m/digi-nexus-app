//! BT22-055 Recomon（レコモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Tool / [Recording].
//! Digivolve: Black Lv.2: Cost 0. [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait:
//!   Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 Digimon card with the [Appmon] trait from your hand, ＜Draw 2＞.
//! [Link DP] +2000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//! [Link Effect] ＜Blocker＞
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_055::TRASH_GATE;
use crate::decision::prompt::catalog::bt22_055::TRASH_PICK;

/// "a Digimon card with the [Appmon] trait" — the §15-7 trash-cost predicate.
fn appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt22_055::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-055",
    name: "レコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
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
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::RECORDING],
    attribute: Attribute::Tool,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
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
            "[On Play] By trashing 1 Digimon card with the [Appmon] trait from your hand, ＜Draw 2＞.",
            "【登場時】自分の手札から、特徴に「アプモン」を持つデジモンカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】從我方手牌中，廢除1張擁有「APP獸」特徵的數碼寶貝卡，並《2抽》。",
            "【登场时】可从我方的手牌中，丢弃1张拥有“应用兽”特征的数码宝贝卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                |_, d| appmon_digimon(d),
                &TRASH_GATE,
                &TRASH_PICK,
            )),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON: CardDef = CardDef {
        number: "T-APP",
        name: "Appfodder",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash an [Appmon] Digimon from hand → draw 2.
    #[test]
    fn on_play_trash_appmon_draw_two() {
        let reg = Registry::new(vec![&CARD, &APPMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-055".into(), "T-APP".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-APP".to_string()),
            "the [Appmon] card was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 2 (hand: 2 fillers after trashing the Appmon)"
        );
    }

    // [Link Effect] ＜Blocker＞ is live only while Recomon sits in a Digimon's links.
    #[test]
    fn blocker_live_only_while_linked() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no link card → no ＜Blocker＞"
        );
        g.players[0].battle[0].links_mut().push("BT22-055".into());
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "linked → ＜Blocker＞ live"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "[Link DP] +2000 applied"
        );
    }
}
