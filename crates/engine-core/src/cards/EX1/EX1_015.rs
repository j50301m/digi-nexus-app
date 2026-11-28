//! EX1-015 Garurumon（ガルルモン） — Digimon / Blue / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine / [Beast].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] You may play 1 [Matt Ishida] with a play cost of 3 or
//!            less from your hand without paying its memory cost.
//! Security: (none)
//!
//! - inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, self-trigger on the attacking
//!   host): a single optional "you may play 1 …" → the gated helper `play_one_card_from_zones_gated`
//!   (labeled yes/no gate FIRST, then the mandatory card pick; no candidate ⇒ whole clause skipped).
//!   Candidate = a hand card NAMED [Matt Ishida] (alias-aware) with printed play cost ≤ 3 (a Tamer).
//!   The play is FREE (`Op::PlayCardFromZone { free: true }`). `once_per_turn: true` = the printed [OPT].

use crate::card_query::catalog::ex1_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_015::PLAY_GATE;

/// "1 [Matt Ishida] with a play cost of 3 or less" — the free-play candidate ([Matt Ishida] is a
/// Tamer; alias-aware name match, printed play cost ≤ 3).
fn matt_ishida_le3(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) && d.is_play_cost_at_most(3)
}

fn inherited_play_matt(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], matt_ishida_le3, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX1-015",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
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
            "[When Attacking][Once Per Turn] You may play 1 [Matt Ishida] with a play cost of 3 or less from your hand without paying its memory cost.",
            "【アタック時】[ターンに1回]自分の手札から、登場コスト3以下の「石田ヤマト」1枚をコストを支払わずに登場できる。",
            "【攻擊時】［每回合1次］從我方手牌中，1張登場消耗值3以下的「石田大和」不需耗費消耗值即可登場。",
            "【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张登场费用不高于3的“石田大和”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_play_matt(ctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A [Matt Ishida] Tamer with play cost 2 (≤ 3) — the valid free-play target.
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Matt Ishida] Tamer with play cost 4 (> 3) — filtered OUT.
    static MATT_HI: CardDef = CardDef {
        number: "T-MATTHI",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        // entered_turn 1 → not summoning-sick, so it may attack
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    // [When Attacking]: opting in plays the cost-2 [Matt Ishida] from hand for free.
    #[test]
    fn attacking_plays_matt_ishida_free() {
        let reg = Registry::new(vec![&CARD, &HOST, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // free play — no memory needed
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-015", "T-HOST"])); // host carrying Garurumon
        g.players[0].hand = vec!["T-MATT".into()];
        g.players[1].security = vec!["T-HOST".into()]; // a security so the attack is legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in to the play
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MATT")),
            "the [Matt Ishida] Tamer was played to the battle area"
        );
        assert!(c.players[0].hand.is_empty(), "it left the hand");
        assert_eq!(c.memory, 0, "played without paying its memory cost");
    }

    // A [Matt Ishida] with play cost 4 is not a candidate → no gate is even offered.
    #[test]
    fn high_cost_matt_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &HOST, &MATT_HI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-015", "T-HOST"]));
        g.players[0].hand = vec!["T-MATTHI".into()];
        g.players[1].security = vec!["T-HOST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut offered_play = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            if matches!(e.decision().map(|d| &d.kind), Some(DecisionKind::YesNo)) {
                offered_play = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !offered_play,
            "no ≤3-cost [Matt Ishida] candidate ⇒ no play gate offered"
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|c| c == "T-MATTHI"),
            "the cost-4 Matt stayed"
        );
    }
}
