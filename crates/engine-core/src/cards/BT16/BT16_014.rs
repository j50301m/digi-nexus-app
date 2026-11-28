//! BT16-014 Goldramon (X Antibody)（ゴッドドラモンX抗体） — Digimon / Red+Yellow / Lv.6 / DP 13000 / play 13 / Mega /
//!   Vaccine / [Holy Dragon]/[X-Antibody]/[Four Great Dragons].
//! Digivolve: Red+Yellow Lv.5: Cost 5.
//! Effect: [Special Digivolution Condition] [Digivolve] [Goldramon]: Cost 2
//!         ＜Raid＞
//!         [When Digivolving] [When Attacking] You may use 1 [God Flame] or 1 Option card with the
//!           [Four Great Dragons] trait from your hand without paying the cost.
//!         [All Turns] This Digimon gains all effects of [Goldramon] in this Digimon's digivolution
//!           cards.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2612/Q2613 — the absorbed [Goldramon]'s [On Play]/[When Digivolving] effects ARE gained
//!   (the gain is [All Turns], so they activate as the digivolution confirms — see the BT16-062 /
//!   BT15-039 absorb idiom). [the official answers are blank in the oracle but the absorb mechanic
//!   is the documented one].
//!
//! - properties ＜Raid＞ (§16-23 attack-target switch — engine-fixed).
//! - digivolve: printed Red+Yellow Lv.5 cost 5 PLUS the special bare-`[Goldramon]` cost-2 line
//!   (`name_exact: Some("ゴッドドラモン")`, alias-aware, colour-agnostic).
//! - X-Antibody: the [X Antibody] trait canonical is `"X-Antibody"` (HYPHEN); the card NAME is
//!   "X Antibody" (SPACE). This card carries the trait `"X-Antibody"`.
//! - effect[0]/[1] `[When Digivolving]`+`[When Attacking]` (same run): "you may use 1 [God Flame] OR
//!   1 Option with the [Four Great Dragons] trait from your hand without paying the cost" — REUSE
//!   `common::gated_free_option_use` (labeled yes/no gate, then a labeled pick, then `Op::UseOptionFree`;
//!   empty candidates ⇒ skipped). The eligible predicate matches an Option named "God Flame" (alias
//!   aware) OR an Option with the [Four Great Dragons] trait.
//! - absorb (REUSE `effect_acquisitions`, BT10-011/BT12-072/BT15-039 needle):
//!   the "[All Turns] gains all effects of [Goldramon] in digivolution cards" clause.

use crate::card_query::catalog::bt16_014 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_014::OPTION_GATE;
use crate::decision::prompt::catalog::bt16_014::OPTION_PICK;

/// "1 [God Flame] OR 1 Option card with the [Four Great Dragons] trait" — both are Option cards.
fn god_flame_or_four_great_dragons(d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && (d.matches_option_name(&query::PRINTED_1)
            || crate::card_query::catalog::bt16_014::TRAIT_EXACT_1.matches(&d))
}

fn when_digivolving_or_attacking(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_free_option_use(
        ctx,
        FreeOptionSources::Hand,
        &mut ops,
        god_flame_or_four_great_dragons,
        &OPTION_GATE,
        &OPTION_PICK,
    )?;
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-014",
    name: "ゴッドドラモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Goldramon]: Cost 2 — bare name, colour-agnostic.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ゴッドドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Raid],
    // [All Turns] gains all TOP-box effects of [Goldramon] digivolution cards.
    effect_acquisitions: &[EffectAcquisition {
        turn: TurnScope::Always,
        subset: EffectSubset::Upper,
        active_at: ActiveAt::Top,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&["ゴッドドラモン"])),
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] You may use 1 [God Flame] or 1 Option card with the [Four Great Dragons] trait from your hand without paying the cost.",
                "【進化時】【アタック時】自分の手札から、「ゴッドフレイム」か特徴に「四大竜」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【進化時】【攻擊時】從我方手牌中，1張「神之烈焰」或擁有「四大龍」特徵的行動卡不需耗費消耗值即可使用。",
                "【进化时】【攻击时】可以从我方的手牌中，不支付费用使用1张“神之烈焰”或拥有“四大龙”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Acquisition(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all effects of [Goldramon] in this Digimon's digivolution cards.",
                "【お互いのターン】このデジモンは、このデジモンの進化元にある「ゴッドドラモン」の効果全てを得る。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝的進化元中「神龍獸」的全部效果。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中的“神龙兽”的所有效果。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "upper-review2",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Raid＞", "≪突進≫", "《突進》", "《突进》"),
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
                run: |ctx| when_digivolving_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_or_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 red/yellow source so Goldramon's printed line accepts it.
    static RY5: CardDef = CardDef {
        number: "T-RY5",
        name: "RedYellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A [Four Great Dragons] Option whose [Main] gains 1 memory — the free-use observable.
    static FGD_OPTION: CardDef = CardDef {
        number: "T-FGD",
        name: "四大竜の試練",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve into Goldramon X with a [Four Great Dragons] Option in hand →
    // gate yes → use it free (its [Main] gains 1 memory; the option pays NO play cost).
    #[test]
    fn when_digivolving_uses_four_great_dragons_option_free() {
        let reg = Registry::new(vec![&CARD, &RY5, &FGD_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RY5"])); // Lv.5 source
        g.players[0].hand = vec!["BT16-014".into(), "T-FGD".into()];
        g.players[0].deck = vec!["T-RY5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
        // The [Four Great Dragons] Option was used (went to trash) and its [Main] gained 1 memory.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FGD"),
            "the [Four Great Dragons] Option was used (now in trash)"
        );
        // Free use: memory = 6 start − 5 (the digivolve into Goldramon X) + 1 (the option's [Main]) = 2.
        // Had the option's own 5 use cost been charged it would be 6 − 5 − 5 + 1 = −3, so == 2 proves free.
        assert_eq!(
            c.memory, 2,
            "the option was used for free (its 5 use cost was NOT paid)"
        );
    }

    // The free-use is gated: declining the yes/no leaves the option in hand.
    #[test]
    fn declining_keeps_option_in_hand() {
        let reg = Registry::new(vec![&CARD, &RY5, &FGD_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RY5"]));
        g.players[0].hand = vec!["BT16-014".into(), "T-FGD".into()];
        g.players[0].deck = vec!["T-RY5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the free use
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FGD"),
            "declining left the option in hand"
        );
    }

    // box1 [When Attacking]: attacking with Goldramon X also may use a [Four Great Dragons] Option free.
    #[test]
    fn when_attacking_uses_four_great_dragons_option_free() {
        let reg = Registry::new(vec![&CARD, &FGD_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-014"])); // unsuspended attacker
        g.players[0].hand = vec!["T-FGD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            c.players[0].trash.iter().any(|x| x == "T-FGD"),
            "the [Four Great Dragons] Option was used for free"
        );
    }

    #[test]
    fn raid_and_absorb_and_lines() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert_eq!(
            CARD.effect_acquisitions[0].donors,
            EffectDonors::Names(AbsorbedNames::Exact(&["ゴッドドラモン"]))
        );
        // Red/Yellow Lv.5 cost 5 (a colour list in ONE slot is an OR — two single-colour
        // lines) PLUS the bare-name [Goldramon] cost-2 line.
        assert_eq!(CARD.digivolve.len(), 3);
        // X-Antibody trait canonical = HYPHEN.
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }
    #[test]
    fn hand_only_use_never_offers_the_matching_stored_option() {
        let reg = Registry::new(crate::cards::all_cards());
        for has_hand_copy in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.turn_count = 2;
            g.next_iid = 30;
            g.players[0]
                .battle
                .push(Instance::new(1, vec!["BT16-014".into()]));
            g.players[0]
                .battle
                .push(Instance::new(2, vec!["EX3-068".into(), "BT1-087".into()]));
            g.players[1].security = vec!["ST1-03".into(); 3];
            if has_hand_copy {
                g.players[0].hand = vec!["EX3-068".into()];
            }
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            if matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChoosePendingEffect { .. })
            ) {
                result = e.answer_choice(Answer::Number(0));
            }
            if has_hand_copy {
                assert_eq!(result, StepResult::AwaitDecision);
                match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChooseCards { options, zones, .. } => {
                        assert_eq!(options, &["EX3-068"]);
                        assert_eq!(zones, &[CardZone::Hand]);
                    }
                    other => panic!("unexpected decision: {other:?}"),
                }
                assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
                assert!(
                    e.committed().players[0]
                        .trash
                        .iter()
                        .any(|c| c == "EX3-068")
                );
            } else {
                assert_eq!(result, StepResult::Idle);
            }
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .stack(),
                vec!["EX3-068", "BT1-087"]
            );
        }
    }
}
