//! BT7-084 Eosmon（エオスモン） — White Digimon, Lv.6, DP 11000, play cost 12, Mega, [Unknown] type, Unknown.
//! Digivolve: White/Green Lv.5: Cost 3.
//! Effect: [Your Turn] All of your other [Eosmon] get +1000 DP.
//!         [On Deletion] You may play 1 level 5 or lower [Eosmon] from your hand without paying its
//!         memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q2965.

use crate::card_query::catalog::bt7_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_084::ON_DEL_GATE;

/// "1 level 5 or lower [Eosmon]" — a Digimon named Eosmon with level ≤5.
fn eosmon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && query::NAME_EXACT_EOSMON.matches(&d)
        && d.is_level_at_most(5)
}

/// "your OTHER [Eosmon]" — the board-wide grant recipient predicate (self-exclusion handled by
/// `Scope::YourOtherMatching`).
fn is_eosmon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::NAME_EXACT_EOSMON)
}
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], eosmon_le5, &ON_DEL_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-084",
    name: "エオスモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::White],
            level: Some(5),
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
            level: Some(5),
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
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may play 1 level 5 or lower [Eosmon] from your hand without paying its memory cost.",
            "【消滅時】自分の手札から、Lv.5以下の「エオスモン」1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張Lv.5以下的「厄俄斯獸」不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张等级不高于Lv.5的“厄俄斯兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOtherMatching(is_eosmon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EOS5: CardDef = CardDef {
        number: "T-E5",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // [Your Turn]: another [Eosmon] gets +1000 DP; THIS Eosmon does NOT (self-excluded). Off-turn,
    // the buff is gone.
    #[test]
    fn your_turn_buffs_other_eosmon_not_self() {
        let reg = Registry::new(vec![&CARD, &EOS5]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(on_field(1, &["BT7-084"])); // the source (Lv.6)
        g.players[0].battle.push(on_field(2, &["T-E5"])); // another Eosmon (Lv.5)
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            7000,
            "other Eosmon 6000 + 1000"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 11000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "source Eosmon NOT buffed (other-only)"
        );
        // Opponent's turn: [Your Turn] buff inactive.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 6000, "no buff off-turn");
    }

    // [On Deletion]: play a ≤Lv.5 [Eosmon] from hand for free.
    #[test]
    fn on_deletion_plays_eosmon_le5_from_hand() {
        let reg = Registry::new(vec![&CARD, &EOS5, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-084"]));
        g.players[0].battle.push(on_field(2, &["T-SDEL"])); // the [Main] that deletes this Eosmon
        g.players[0].hand = vec!["T-E5".into()]; // the ≤Lv.5 Eosmon to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut gate_done = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!gate_done) {
                gate_done = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete the Lv.6 Eosmon
                }
                DecisionKind::YesNo if !gate_done => {
                    gate_done = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the [On Deletion] play
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-E5".to_string())),
            "the ≤Lv.5 Eosmon entered the battle area from the hand"
        );
    }

    // Registration / stats sanity: White OR Green Lv.5 (a colour list in ONE slot is an
    // OR — two single-colour lines) + Unknown attribute.
    #[test]
    fn registers_with_dual_color_digivolve() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[0].colors, &[Color::White]);
        assert_eq!(CARD.digivolve[0].cost, 3);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Green]);
        assert_eq!(CARD.digivolve[1].cost, 3);
        assert!(CARD.attribute.as_trait() == Attribute::Unknown.as_trait());
    }

    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdelmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // Delete the Lv.6 Eosmon (the one with [On Deletion]); avoid the Lv.5 helper.
                    let cands = ctx.all_digimons(
                        crate::FilterData::your_digimon()
                            .matches_name(const { &crate::NameRef::test_contains("エオスモン") })
                            .min_level(6),
                    );
                    match cands.first() {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: iid.clone(),
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
}
