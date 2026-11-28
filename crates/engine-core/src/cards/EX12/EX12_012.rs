//! EX12-012 Apemon（ハヌモン） — Digimon / Red / Lv.4 / DP 4000 / play cost 4 / Champion / Vaccine /
//!   [Beastkin]/[Shambala]/[SW].
//! Digivolve: Red 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Shambala] trait: Cost 2
//! [Effect]
//!   ＜Raid＞
//!   [On Play] [When Digivolving] By trashing 1 card with the [SW] trait from your hand, ＜Draw 2＞.
//! [Inherited Effect]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_012::TRASH_GATE;
use crate::decision::prompt::catalog::ex12_012::TRASH_PICK;

/// A card with the [SW] trait.
fn sw_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_012::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-012",
    name: "ハヌモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.3 w/[Shambala] trait" — trait line, no colour gate.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["シャンバラ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By trashing 1 card with the [SW] trait from your hand, ＜Draw 2＞.",
            "【登場時】【進化時】自分の手札から、特徴「SW」を持つカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】【進化時】從我方手牌中，廢除1張擁有「SW」特徵的卡片，《2抽》。",
            "【登场时】【进化时】可从我方的手牌中，丢弃1张拥有“SW”特征的卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| sw_trait(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| sw_trait(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited][Your Turn] This Digimon gets +2000 DP.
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

    // An [SW]-trait hand card (the trash-cost target).
    static SW: CardDef = CardDef {
        number: "T-SW",
        name: "Swmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SW],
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
    // Red Lv.3 digivolve target for the printed line (cost 2).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-012");
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "Red Lv.3 line + Lv.3 [Shambala] SDC"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シャンバラ"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.properties.contains(&Property::Raid),
            "printed ＜Raid＞"
        );
        assert_eq!(
            CARD.effects.len(),
            2,
            "[On Play] + [When Digivolving] share the body"
        );
        assert_eq!(
            CARD.persistent.len(),
            1,
            "the inherited [Your Turn] +2000 DP"
        );
    }

    // [On Play]: trash the [SW] hand card → draw 2 (engine-driven).
    #[test]
    fn on_play_trash_sw_draws_two() {
        let reg = Registry::new(vec![&CARD, &SW, &FILL]);
        let mut g = base_game();
        g.memory = 4;
        g.players[0].hand = vec!["EX12-012".into(), "T-SW".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
            c.players[0].trash.iter().any(|x| x == "T-SW"),
            "the [SW] card was trashed"
        );
        // Hand: [EX12-012, T-SW] → play → [T-SW] → trash → [] → draw 2 → 2 cards.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 2 after paying the trash cost"
        );
    }

    // Declining the gate → no trash and no draw (§15-7 all-or-nothing, "by" is optional).
    #[test]
    fn declined_gate_no_trash_no_draw() {
        let reg = Registry::new(vec![&CARD, &SW, &FILL]);
        let mut g = base_game();
        g.memory = 4;
        g.players[0].hand = vec!["EX12-012".into(), "T-SW".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "nothing trashed when declined"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "no draw when declined (only T-SW left)"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Apemon trashes the [SW] hand card and draws 2.
    #[test]
    fn when_digivolving_trash_sw_draws_two() {
        let reg = Registry::new(vec![&CARD, &HOST3, &SW, &FILL]);
        let mut g = base_game();
        g.memory = 4;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-HOST3".into()]));
        g.players[0].hand = vec!["EX12-012".into(), "T-SW".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
            c.players[0].trash.iter().any(|x| x == "T-SW"),
            "the [SW] card was trashed"
        );
        // hand after digivolve leaves T-SW (1) + the §8-1-3 digivolve draw (1) = 2, then trash T-SW
        // (1) + this effect's ＜Draw 2＞ (2) = 3.
        assert_eq!(c.players[0].hand.len(), 3, "drew 2 after paying the cost");
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
