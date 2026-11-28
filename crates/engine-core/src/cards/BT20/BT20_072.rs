//! BT20-072 Phantomon（ファントモン） — Digimon / Purple / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Ghost]·[LIBERATOR].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   ＜Execute＞ (At the end of your turn, this Digimon may attack. At the end of that attack, delete
//!     this Digimon. Your opponent's unsuspended Digimon can also be attacked with this effect.)
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash
//!     without paying the cost.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash
//!     without paying the cost.
//! [Security] (none)
//!
//! - properties: N1 §16-38 ＜Execute＞ is a fixed printed icon → `Property::Execute` (the engine's
//!   `execute_step` handles the end-of-your-turn optional attack — which may target an unsuspended
//!   opponent Digimon OR the player — followed by self-deletion; NO per-card code beyond the icon).
//! - traits: [Ghost] is the printed §2-3-1 type (from `digi_types`), so it sits in `traits` (the
//!   rule-trait view) — this also satisfies "rule_trait [Ghost]".
//! - effect[0] `[On Deletion]` (top box) AND effect[1] inherited `[On Deletion]` share one body:
//!   OPTIONALLY play 1 Lv.4-or-lower [Ghost] Digimon from your TRASH for free
//!   (`play_one_card_from_zones_gated`, [Trash] only — labeled yes/no then mandatory pick; skipped
//!   when no candidate). The inherited copy fires for whatever sits on top of a buried Phantomon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_072::GATE;

/// A Lv.4-or-lower Digimon card with the [Ghost] trait (rule-trait aware).
fn ghost_le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt20_072::TRAIT_EXACT_1.matches(&d)
}

/// `[On Deletion]` (top + inherited): you may play 1 Lv≤4 [Ghost] Digimon from trash for free.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], ghost_le4_digimon, &GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT20-072",
    name: "ファントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Execute],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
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
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 [Ghost] Digimon sitting in the trash (the free-play candidate).
    static GHOST3: CardDef = CardDef {
        number: "T-G3",
        name: "Ghost3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A Lv.5 [Ghost] — too high a level to be a candidate.
    static GHOST5: CardDef = CardDef {
        number: "T-G5",
        name: "Ghost5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // N1: the printed ＜Execute＞ icon is detectable via `has_keyword`.
    #[test]
    fn has_execute_property() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-072"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Execute),
            "printed ＜Execute＞"
        );
    }

    // [On Deletion]: a §17 DP→0 deletion → opt in → play the Lv.3 [Ghost] from trash for free (the
    // Lv.5 [Ghost] is not a candidate).
    #[test]
    fn on_deletion_plays_le4_ghost_from_trash() {
        let reg = Registry::new(vec![&CARD, &GHOST3, &GHOST5]);
        let mut g = base();
        let mut phantom = inst(1, &["BT20-072"]);
        phantom.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-7000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(phantom);
        g.players[0].trash = vec!["T-G5".into(), "T-G3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // only the Lv.3 [Ghost] is a candidate.
                    assert_eq!(options.len(), 1, "only the Lv.3 [Ghost] is eligible");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G3")),
            "the Lv.3 [Ghost] was played from the trash for free"
        );
    }

    // Inherited [On Deletion]: a buried Phantomon's inherited box fires for the deleted carrier.
    #[test]
    fn inherited_on_deletion_plays_ghost_from_trash() {
        let reg = Registry::new(vec![&CARD, &GHOST3, &HOST]);
        let mut g = base();
        let mut carrier = inst(1, &["BT20-072", "T-HOST"]); // Phantomon buried under HOST
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-11000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(carrier);
        g.players[0].trash = vec!["T-G3".into()];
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G3")),
            "the inherited [On Deletion] played the [Ghost] from trash"
        );
    }

    // [On Deletion] decline: opting OUT plays nothing (the [Ghost] stays in the trash).
    #[test]
    fn on_deletion_decline_keeps_trash() {
        let reg = Registry::new(vec![&CARD, &GHOST3]);
        let mut g = base();
        let mut phantom = inst(1, &["BT20-072"]);
        phantom.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-7000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(phantom);
        g.players[0].trash = vec!["T-G3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-G3"),
            "declined → the [Ghost] stays in the trash"
        );
    }
}
