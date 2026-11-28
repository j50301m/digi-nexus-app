//! EX1-004 Greymon（グレイモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Champion, Vaccine, [Dinosaur].
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] You may play 1 [Tai Kamiya] with a play cost of 3 or
//!            less from your hand without paying its memory cost.
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`,
//!   `once_per_turn`): the wording has NO "attacks a player" clause, so it fires on any attack.
//! - "You may play 1 [Tai Kamiya] with play cost 3 or less from your hand for free" =
//!   `play_one_card_from_zones_gated(&[Zone::Hand], is_tai_kamiya_cost3, gate)` — a labeled yes/no
//!   gate then the play (§7-1, no memory paid). Q3191: cards that INCLUDE [Tai Kamiya] in their
//!   name (e.g. BT5-093 [Tai Kamiya & Matt Ishida]) qualify → `name_contains("八神太一")`.

use crate::card_query::catalog::ex1_004 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_004::PLAY_GATE;

/// A card with [Tai Kamiya] in its name and a play cost of 3 or less (Q3191: name-INCLUSION, so
/// [Tai Kamiya & Matt Ishida] qualifies).
fn is_tai_kamiya_cost3(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) && d.is_play_cost_at_most(3)
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_tai_kamiya_cost3, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX1-004",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] You may play 1 [Tai Kamiya] with a play cost of 3 or less from your hand without paying its memory cost.",
            "【アタック時】[ターンに1回]自分の手札から、登場コスト3以下の「八神太一」1枚をコストを支払わずに登場できる。",
            "【攻擊時】［每回合1次］從我方手牌中，1張登場消耗值3以下的「八神太一」不需耗費消耗值即可登場。",
            "【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张登场费用不高于3的“八神太一”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3), // at the "3 or less" boundary
        ..CardDef::EMPTY
    };
    static TAI_EXPENSIVE: CardDef = CardDef {
        number: "T-TAI4",
        name: "八神太一 (Ultimate)",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4), // above the cap — never eligible
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["EX1-004", "T-HOST"])];
        g.players[1].security = vec!["T-HOST".into()];
        g
    }

    #[test]
    fn plays_tai_kamiya_for_free() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAI]);
        let mut g = base();
        g.memory = 0; // free play must not require memory
        g.players[0].hand = vec!["T-TAI".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Answer the yes/no gate true, then any follow-up.
        while r == StepResult::AwaitDecision {
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-TAI")),
            "Tai Kamiya was played to the battle area"
        );
        assert_eq!(
            c.memory, before,
            "played for free — memory unchanged by the play"
        );
    }

    #[test]
    fn declining_the_gate_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAI]);
        let mut g = base();
        g.players[0].hand = vec!["T-TAI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TAI"),
            "declined ⇒ Tai Kamiya stays in hand"
        );
    }

    #[test]
    fn expensive_tai_is_not_eligible() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAI_EXPENSIVE]);
        let mut g = base();
        g.players[0].hand = vec!["T-TAI4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // No eligible candidate → no gate is ever offered.
        while r == StepResult::AwaitDecision {
            assert!(
                !matches!(
                    e.decision().map(|d| d.kind.selection_kind().clone()),
                    Some(DecisionKind::YesNo)
                ),
                "a >3-cost [Tai Kamiya] never offers the free-play gate"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(e.committed().players[0].hand.iter().any(|x| x == "T-TAI4"));
    }
}
