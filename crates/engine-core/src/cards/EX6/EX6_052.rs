//! EX6-052 Bastemon（バステモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Beastkin].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   ＜Scapegoat＞ (When this Digimon would be deleted other than by one of your effects, by deleting
//!     1 of your other Digimon, prevent that deletion.)
//!   [When Digivolving] You may play 1 level 3 purple Digimon card from your trash without paying the
//!     cost.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When an opponent's Digimon is deleted, you may play 1 level 4
//!     or lower purple Digimon card from your trash without paying the cost.
//! [Security] (none)
//!
//! - ＜Scapegoat＞ = `Property::Scapegoat` (§16-32 DETECTION-ONLY printed icon — the engine runs the
//!   "would be deleted → by deleting 1 other, prevent" replacement).
//! - effect[0] `[When Digivolving]`: optional "you may play 1 Lv.3 purple Digimon from your trash
//!   without paying the cost" (`play_one_card_from_zones_gated`, trash-only).
//! - inherited `[Opponent's Turn][Once Per Turn]` `When::OnAnyDeletion`: scoped — it must be the
//!   OPPONENT's turn AND the deleted card was an OPPONENT's Digimon (`owner != controller`, deleted
//!   card is a field Digimon). Then optional play of 1 Lv.4-or-lower purple Digimon from your trash
//!   for free. (Mirror of `common::opponent_digimon_deleted_on_your_turn` but for the OPPONENT's turn.)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_052::PLAY_LE4_GATE;
use crate::decision::prompt::catalog::ex6_052::PLAY_LV3_GATE;

/// A Lv.3 PURPLE Digimon card (the `[When Digivolving]` trash-play target).
fn purple_lv3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors().contains(&Color::Purple)
}

/// A Lv.4-or-lower PURPLE Digimon card (the inherited trash-play target).
fn purple_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && d.printed_colors().contains(&Color::Purple)
}

/// `[When Digivolving]`: you may play 1 Lv.3 purple Digimon from your trash for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_lv3, &PLAY_LV3_GATE)
}

/// Inherited `[Opponent's Turn][Once Per Turn]` `When::OnAnyDeletion`: when an OPPONENT's Digimon is
/// deleted on the opponent's turn, you may play 1 Lv.4-or-lower purple Digimon from your trash free.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && ctx.game.turn() != ctx.controller
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le4, &PLAY_LE4_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-052",
    name: "バステモン",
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
    traits: &[crate::TypeTrait::BEASTKIN],
    properties: &[Property::Scapegoat],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 3 purple Digimon card from your trash without paying the cost.",
                "【進化時】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon is deleted, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "【相手のターン】[ターンに1回]相手のデジモンが消滅したとき、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝消滅時，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合】[每回合1次]当对方的数码宝贝被消灭时，可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static P3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethree",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 Digimon Bastemon can digivolve over so its [When Digivolving] fires.
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 top so Bastemon's INHERITED [Opponent's Turn] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon (on p1's turn) that deletes its OWN Digimon iid 20 — an OPPONENT Digimon
    // (from p0's view) being deleted on the OPPONENT's turn → fires Bastemon's inherited box.
    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdeleter",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn structure_scapegoat() {
        assert!(
            CARD.properties.contains(&Property::Scapegoat),
            "printed ＜Scapegoat＞"
        );
    }

    // [When Digivolving]: play a Lv.3 purple Digimon from trash for free.
    #[test]
    fn when_digivolving_plays_lv3_purple_from_trash() {
        let reg = Registry::new(vec![&CARD, &LV4, &P3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV4"]));
        g.players[0].hand = vec!["EX6-052".into()];
        g.players[0].trash = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the Lv.3 purple was played from trash for free"
        );
    }

    // Inherited [Opponent's Turn]: an OPPONENT's Digimon is deleted on the opponent's turn → you may
    // play a Lv.4-or-lower purple Digimon from your trash for free.
    #[test]
    fn inherited_plays_le4_purple_on_opp_digimon_deleted() {
        let reg = Registry::new(vec![&CARD, &TOP, &P4, &SELFDEL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-052", "T-TOP"])); // Bastemon buried under a Lv.5 top
        g.players[0].trash = vec!["T-P4".into()]; // a Lv.4 purple in trash
        g.players[1].battle.push(inst(20, &["T-P4"])); // the opponent Digimon to be deleted
        g.players[1].battle.push(inst(21, &["T-SDEL"])); // p1's deleter (activates [Main])
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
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
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "the Lv.4 purple was played from trash for free on the opp-Digimon deletion"
        );
    }

    // Inherited box does NOT fire when it's YOUR turn (must be [Opponent's Turn]).
    #[test]
    fn inherited_does_not_fire_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &P4, &SELFDEL]);
        let mut g = Game::new();
        g.turn = 0; // YOUR turn (p0)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-052", "T-TOP"]));
        g.players[0].trash = vec!["T-P4".into()];
        // p0 deletes an opponent Digimon on p0's own turn → inherited [Opponent's Turn] must NOT fire.
        g.players[0].battle.push(inst(2, &["T-SDEL"]));
        g.players[1].battle.push(inst(20, &["T-P4"]));
        let mut e = Engine::new(g, &reg);
        // p0's SELFDEL deletes iid 20 (an opponent Digimon) — but it's p0's turn.
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "inherited box must not offer a play on YOUR turn"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "no trash-play on your turn"
        );
    }
}
