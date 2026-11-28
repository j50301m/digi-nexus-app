//! BT6-085 Eosmon（エオスモン） — White Digimon, Lv.5, DP 6000, play cost 5, Ultimate, Attribute Unknown, no
//! types.
//! Digivolve: White/Green Lv.4: Cost 3.
//! Effect: (Rule) You can include up to 50 copies of cards with this card's card number in your deck.
//!         [When Attacking] You may play 1 level 5 or lower [Eosmon] from your hand without paying
//!         its memory cost.
//! Inherited: [Your Turn] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q1471.

use crate::card_query::catalog::bt6_085 as query;
use crate::cards::prelude::*;

/// A Lv.≤5 [Eosmon] Digimon — the [When Attacking] play filter ("Eosmon" is the shared name across
/// the Lv.4/5/6 trio).
fn eosmon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && query::NAME_EXACT_EOSMON.matches(&d)
        && d.printed_level().matches(|l| l <= 5)
}

use crate::decision::prompt::catalog::bt6_085::PLAY_GATE;

fn when_attacking_play_eosmon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], eosmon_le5, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT6-085",
    name: "エオスモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may play 1 level 5 or lower [Eosmon] from your hand without paying its memory cost.",
            "【アタック時】自分の手札から、Lv.5以下の「エオスモン」1枚をコストを支払わずに登場できる。",
            "【攻擊時】從我方手牌中，1張Lv.5以下的「厄俄斯獸」不需耗費消耗值即可登場。",
            "【攻击时】可以从我方的手牌中，不支付费用登场1张等级不高于Lv.5的“厄俄斯兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_play_eosmon(ctx),
        },
    )],
    persistent: &[Persistent {
        // [Inherited][Your Turn] This Digimon gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    // (Rule) "up to 50 copies of cards with this card's card number in your deck" — §2-3-4-6
    // (the deck-building copy limit BECOMES 50), escaping the §1-4-1-2 default of 4.
    deck_copy_limit: Some(50),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Eosmon in hand — a legal [When Attacking] play target.
    static EOSMON4: CardDef = CardDef {
        number: "T-EOS4",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: opt in, play a Lv.4 Eosmon from hand for free.
    #[test]
    fn when_attacking_plays_eosmon_from_hand() {
        let reg = Registry::new(vec![&CARD, &EOSMON4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // Eosmon Lv.5 (iid 1) on the field attacks the player; a Lv.4 Eosmon waits in hand.
        g.players[0].battle.push(stack_of(1, &["BT6-085"]));
        g.players[0].hand = vec!["T-EOS4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EOS4")),
            "Lv.4 Eosmon played for free from hand"
        );
    }

    // Inherited [Your Turn] +1000 DP on the host, only on your turn.
    #[test]
    fn inherited_plus_1000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-085", "T-HOST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000); // 11000 + 1000
        g.turn = 1; // opponent's turn — inactive
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 11000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
    }
}
