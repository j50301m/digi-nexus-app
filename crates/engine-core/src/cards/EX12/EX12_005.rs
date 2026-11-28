//! EX12-005 Agumon（アグモン） — Digimon / Red / Lv.3 / DP 2000 / play cost 3 / Rookie / Vaccine /
//!   [Reptile]/[VB].
//! Digivolve: Red 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] [Koromon]/Lv.2 w/[VB] trait: Cost 0
//! [Effect]
//!   [On Play] By trashing 1 card with [Greymon] in its name or the [VB] trait from your hand,
//!   ＜Draw 2＞.
//! [Inherited Effect]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex12_005 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_005::TRASH_GATE;
use crate::decision::prompt::catalog::ex12_005::TRASH_PICK;

/// A card with [Greymon] in its name (§2-3-1-3 contains) or the [VB] trait.
fn greymon_name_or_vb(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GREYMON.matches(&d)
        || crate::card_query::catalog::ex12_005::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-005",
    name: "アグモン",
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
        // SDC "[Koromon]" — bare-bracket exact-name line, colour/level-agnostic.
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.2 w/[VB] trait" — trait line, no colour gate.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["VB"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::VB],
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
            "[On Play] By trashing 1 card with [Greymon] in its name or the [VB] trait from your hand, ＜Draw 2＞.",
            "【登場時】自分の手札から、名称に「グレイモン」を含むか特徴「VB」を持つカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】從我方手牌中，廢除1張名稱包含「暴龍獸」或擁有「VB」特徵的卡片，《2抽》。",
            "【登场时】可从我方的手牌中，丢弃1张名称中包含“暴龙兽”或拥有“VB”特征的卡牌，并《抽2张卡》。",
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
                |_, d| greymon_name_or_vb(d),
                &TRASH_GATE,
                &TRASH_PICK,
            )),
        },
    )],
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

    // A [Greymon]-named hand card (name-contains match; no [VB]).
    static GREY: CardDef = CardDef {
        number: "T-GREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Yellow non-[VB] "Koromon" — matches ONLY the SDC exact-name line (not the Red / [VB] lines).
    static KOROMON: CardDef = CardDef {
        number: "T-KORO",
        name: "コロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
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
        assert_eq!(CARD.number, "EX12-005");
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 2000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "Red Lv.2 line + [Koromon] SDC + Lv.2 [VB] SDC"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("コロモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["VB"] && r.level == Some(2) && r.cost == 0)
        );
        assert_eq!(
            CARD.persistent.len(),
            1,
            "the inherited [Your Turn] +2000 DP"
        );
    }

    // [On Play]: trash the [Greymon]-named hand card → draw 2 (engine-driven).
    #[test]
    fn on_play_trash_greymon_name_draws_two() {
        let reg = Registry::new(vec![&CARD, &GREY, &FILL]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0].hand = vec!["EX12-005".into(), "T-GREY".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            c.players[0].trash.iter().any(|x| x == "T-GREY"),
            "the [Greymon]-named card was trashed as the cost"
        );
        // Hand: [EX12-005, T-GREY] → play → [T-GREY] → trash → [] → draw 2 → 2 cards.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 2 after paying the trash cost"
        );
    }

    // Declining the gate → no trash and no draw (§15-7 all-or-nothing, "by" is optional).
    #[test]
    fn declined_gate_no_trash_no_draw() {
        let reg = Registry::new(vec![&CARD, &GREY, &FILL]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0].hand = vec!["EX12-005".into(), "T-GREY".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            "no draw when declined (only T-GREY left)"
        );
    }

    // SDC: digivolving from a Yellow non-[VB] "Koromon" rides the exact-name line at cost 0
    // (neither the Red Lv.2 line nor the [VB] line applies).
    #[test]
    fn sdc_digivolve_from_koromon_costs_zero() {
        let reg = Registry::new(vec![&CARD, &KOROMON, &FILL]);
        let mut g = base_game();
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["T-KORO"]));
        g.players[0].hand = vec!["EX12-005".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the [On Play]-less digivolve extras, if any
        }
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .and_then(|i| i.stack_top())
            .map(String::as_str);
        assert_eq!(top, Some("EX12-005"), "digivolved onto Koromon");
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "the [Koromon] SDC line costs 0"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
