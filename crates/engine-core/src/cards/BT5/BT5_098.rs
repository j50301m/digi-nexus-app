//! BT5-098 Meteor Shower（メテオスコール） — Yellow Option, play cost 3.
//! Effect: [Main] You may play 1 yellow Digimon card with [Starmon] in its name from your hand
//!           without paying its memory cost.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - the `[Main]` body (shared with `[Security]`): a single optional "you may play 1" — a gated
//!   yes/no then the card pick (`play_one_card_from_zones_gated`), candidate = yellow Digimon whose
//!   name contains [Starmon].

use crate::card_query::catalog::bt5_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_098::PLAY_GATE;

fn yellow_starmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Yellow)
        && query::NAME_CONTAINS_1.matches(&d)
}

fn main_body(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], yellow_starmon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT5-098",
    name: "メテオスコール",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 yellow Digimon card with [Starmon] in its name from your hand without paying its memory cost.",
                "【メイン】自分の手札から、名称に「スターモン」を含む黄のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】從我方手牌中，1張名稱含有「星星獸」的黃色數碼寶貝不需耗費消耗值即可登場。",
                "【主要】可以从我方的手牌中，不支付费用登场1张名称中包含“星兽”的黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static STARMON: CardDef = CardDef {
        number: "T-STAR",
        name: "スターモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A YELLOW Digimon on your field to satisfy the Option's §4-22 colour requirement.
    static YELLOW_SRC: CardDef = CardDef {
        number: "T-YSRC",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1: plays a yellow Starmon from hand for free.
    #[test]
    fn main_plays_starmon_free() {
        let reg = Registry::new(vec![&CARD, &STARMON, &YELLOW_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "T-YSRC")); // §4-22 yellow source
        g.players[0].hand = vec!["BT5-098".into(), "T-STAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-STAR")),
            "Starmon played for free"
        );
    }

    // box #1 [Security]: activates the [Main] body from a security check — plays a hand Starmon free.
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &STARMON]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-STAR")); // attacker
        g.players[0].hand = vec!["T-STAR".into()]; // the hand Starmon the security effect plays
        g.players[0].security = vec!["BT5-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-STAR")),
            "Starmon played for free from the security-triggered [Main] body"
        );
    }
}
