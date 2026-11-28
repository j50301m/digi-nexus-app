//! BT21-064 Guilmon（ギルモン） — Purple/Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus,
//! [Reptile]/[Hero].
//! Digivolve: Purple/Red Lv.2: Cost 1.
//! Effect: [Special Digivolution Condition] [Digivolve] [Gigimon]/Lv.2 w/[Hero] trait: Cost 0
//!         [On Play] By trashing 1 card with [Guilmon], [Growlmon], [Gallantmon] or [Megidramon] in
//!           its name or the [Hero] trait from your hand, ＜Draw 2＞.
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//!
//! - dual-colour Lv.2 cost-1 printed line → TWO single-colour OR-lines (§4-24): Purple Lv.2 / Red Lv.2,
//!   each cost 1. PLUS the `[Special Digivolution Condition]` two OR-lines: "[Gigimon]"
//!   (`name_exact: Some("ギギモン")`, no level) and "Lv.2 w/[Hero] trait" (`traits: &["ヒーロー"]`), each
//!   cost 0.
//! - effect[0] `[On Play]`: "by trashing 1 card with [Guilmon]/[Growlmon]/[Gallantmon]/[Megidramon] in
//!   its name or the [Hero] trait from hand, ＜Draw 2＞" (`common::trash_one_in_hand_draw_two` — labeled
//!   yes/no gate then the mandatory which-card pick; no matching hand card ⇒ no offer).
//! - inherited `[On Deletion]` gain 1 memory (`When::OnDeletion` / `ActiveAt::Inherited`).

use crate::card_query::catalog::bt21_064 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_064::TRASH_GATE;
use crate::decision::prompt::catalog::bt21_064::TRASH_PICK;

/// "a card with [Guilmon], [Growlmon], [Gallantmon] or [Megidramon] in its name or the [Hero] trait".
fn guilmon_family_or_hero(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GUILMON.matches(&d)
        || query::NAME_CONTAINS_GROWLMON.matches(&d)
        || query::NAME_CONTAINS_GALLANTMON.matches(&d)
        || query::NAME_CONTAINS_4.matches(&d)
        || crate::card_query::catalog::bt21_064::TRAIT_EXACT_1.matches(&d)
}

fn on_deletion_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-064",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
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
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Gigimon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ギギモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Hero] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::HERO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
            ),
        },
        EffectText {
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
                "[On Play] By trashing 1 card with [Guilmon], [Growlmon], [Gallantmon] or [Megidramon] in its name or the [Hero] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、名称に「ギルモン」/「グラウモン」/「デュークモン」/「メギドラモン」を含むか特徴に「ヒーロー」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張名稱包含「基爾獸」/「古拉獸」/「紅蓮騎士獸」/「滅世魔龍獸」或擁有「英雄」特徵的卡片，並《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张名称中包含“基尔兽”/“古拉兽”/“公爵兽”/“灭世龙兽”或拥有“HERO”特征的卡牌，并《抽2张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| guilmon_family_or_hero(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &GROWLMON, &PLAIN])
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 4);
        assert_eq!(CARD.digivolve[2].name_exact, Some("ギギモン"));
        assert_eq!(CARD.digivolve[3].traits, &["ヒーロー"]);
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play]: trash a [Growlmon]-named card → draw 2.
    #[test]
    fn on_play_trash_named_draw_two() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-064".into(), "T-GROWL".into()];
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-PL".into()];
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|x| x == "T-GROWL"));
        assert_eq!(c.players[0].hand.len(), 2);
    }

    // inherited [On Deletion]: gain 1 memory when the carrier is deleted.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GROWLMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        // Growlmon over a Guilmon under-card (the Guilmon inherited box is live).
        g.players[0].battle.push(inst(1, &["BT21-064", "T-GROWL"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let after = e.committed().memory;
        // p0 gains 1 memory on the carrier's deletion: `game.memory += +1` for player 0.
        assert_eq!(
            after - before,
            1,
            "p0 gained 1 memory on the carrier's deletion"
        );
    }
}
