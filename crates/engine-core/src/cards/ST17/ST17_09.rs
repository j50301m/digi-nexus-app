//! ST17-09 Cherubimon（ケルビモン） — Green/Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Cherub],
//! Vaccine.
//! Digivolve: Green Lv.5: Cost 4 / Purple Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve][Antylamon]: Cost 3
//!         ＜Alliance＞
//!         [When Digivolving] You may delete 1 level 4 or lower Digimon. Then, you may play 1 level
//!           4 or lower green or purple Digimon card from your hand or trash without paying the cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-24, §2-3-1-2.

use crate::cards::prelude::*;

fn lv4_green_or_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(4)
        && (d.printed_colors().contains(&Color::Green)
            || d.printed_colors().contains(&Color::Purple))
}

// Both clauses are "you may": ask whether to activate (a clear labelled yes/no) BEFORE the target
// pick, and label each pick — the two clauses chain, so the player must see which one they are on.

use crate::decision::prompt::catalog::st17_09::DELETE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let delete_filter = Filter::any_digimon().max_level(4);
    if !ctx.all_digimons(delete_filter.clone()).is_empty()
        && let Some(iid) = ctx.pick_digimon_prompt(delete_filter, true, &DELETE_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            |ctx, _| play_after_delete(ctx),
        ));
    }
    play_after_delete(ctx)
}

fn play_after_delete(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], lv4_green_or_purple_digimon)
}

pub static CARD: CardDef = CardDef {
    number: "ST17-09",
    name: "ケルビモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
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
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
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
            colors: &[],
            level: None,
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("アンティラモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CHERUB],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may delete 1 level 4 or lower Digimon. Then, you may play 1 level 4 or lower green or purple Digimon card from your hand or trash without paying the cost.",
            "【進化時】Lv.4以下のデジモン1体を消滅できる。その後、自分の手札/トラッシュから、緑/紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【進化時】消滅1隻Lv.4以下的數碼寶貝。之後，從我方手牌/廢卡區中，1張綠色/紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
            "【进化时】可以消灭1只等级不高于Lv.4的数码宝贝。此后，可以从我方的手牌/废弃区中，不支付费用登场1张等级不高于Lv.4的绿色/紫色数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANTYLAMON: CardDef = CardDef {
        number: "T-ANTY",
        name: "アンティラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static GREENLV4: CardDef = CardDef {
        number: "T-G4",
        name: "Greenfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_alliance() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST17-09"]));
        let e = Engine::new(g, &reg);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Alliance
        ));
    }

    #[test]
    fn alliance_pumps_attacker_by_suspending_an_ally() {
        // §16-24: Cherubimon (printed ＜Alliance＞) attacks; suspending an ally (5000 DP) adds that
        // DP to the attacker AND grants it ＜Security A. +1＞ for the attack.
        static BOSS: CardDef = CardDef {
            number: "T-BOSS",
            name: "Boss",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(15000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREENLV4, &BOSS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST17-09"])); // Cherubimon (12000, ＜Alliance＞)
        g.players[0].battle.push(stack_of(2, &["T-G4"])); // an ally (5000) to suspend
        g.players[1].battle.push({
            let mut i = stack_of(3, &["T-BOSS"]); // only the Alliance pump wins this battle
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(3),
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![2])); // ＜Alliance＞: suspend ally iid 2
        }
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            c.players[1].battle.is_empty(),
            "17000 DP during the attack defeats 15000 DP"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the ally was suspended as the ＜Alliance＞ cost"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000,
            "the 5000 DP bonus expired after the attack"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the security bonus also expired"
        );
    }

    #[test]
    fn alliance_reads_support_dp_after_successful_suspension() {
        use crate::cards::{card_st1_03, card_st4_07, card_st8_07, card_st17_03};
        let reg = Registry::new(vec![
            &CARD,
            &card_st17_03::CARD,
            &card_st4_07::CARD,
            &card_st8_07::CARD,
            &card_st1_03::CARD,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST17-09"]));
        g.players[0]
            .battle
            .push(stack_of(2, &["ST17-03", "ST4-07"]));
        g.players[1].battle.push(stack_of(3, &["ST8-07"]));
        g.players[1].security = vec!["ST1-03".into(); 4];
        let mut engine = Engine::new(g, &reg);
        assert_eq!(crate::effective_dp(engine.game(), &reg, 2), 6000);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(crate::effective_dp(engine.game(), &reg, 2), 7000);
        assert_eq!(
            crate::effective_dp(engine.game(), &reg, 1),
            19000,
            "the Block question observes the actual suspended support DP"
        );
        assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert_eq!(engine.committed().players[1].security.len(), 2);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 1), 12000);
        assert!(!crate::has_keyword(
            engine.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    #[test]
    fn when_digivolving_deletes_then_plays_from_trash() {
        // Preserve the existing-trash control and the newly deleted own-card branch.
        for (newly_deleted, delete, play) in [
            (false, true, true),
            (true, true, true),
            (false, false, true),
            (true, true, false),
        ] {
            let reg = Registry::new(vec![&CARD, &ANTYLAMON, &GREENLV4, &OPP]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 6;
            g.next_iid = 100; // the green Lv.4 played from trash gets a fresh iid (≠ the host iid 1)
            g.players[0].battle.push(stack_of(1, &["T-ANTY"])); // source (digivolves into Cherubimon)
            g.players[0].hand = vec!["ST17-09".into()];
            g.players[0].deck = vec!["T-OPP".into()]; // for the §8-1-3 draw
            if newly_deleted {
                g.players[0].battle.push(stack_of(3, &["T-G4"]));
            } else {
                g.players[0].trash = vec!["T-G4".into()];
            }
            g.players[1].battle.push(stack_of(2, &["T-OPP"])); // opponent Lv.4 to delete
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            // Record the effect's decisions in order (skipping the digivolve-cost ChooseMode) to prove
            // each optional clause has one independent choice.
            let mut seen: Vec<(&str, Option<PromptText>)> = Vec::new();
            let mut decision_steps = 0;
            while r == StepResult::AwaitDecision {
                decision_steps += 1;
                assert!(decision_steps <= 32, "decision loop did not advance");
                let d = e.decision().expect("decision");
                let label = d.prompt.label.clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // digivolve line

                    DecisionKind::ChooseDigimon { .. } => {
                        seen.push(("digimon", label));
                        e.answer_choice(Answer::Iids(if delete {
                            vec![if newly_deleted { 3 } else { 2 }]
                        } else {
                            vec![]
                        }))
                    }
                    DecisionKind::ChooseCards { .. } => {
                        seen.push(("cards", label));
                        e.answer_choice(Answer::Indices(if play { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let expected = vec![
                ("digimon", Some(DELETE_PICK.text().clone())),
                ("cards", Some(GATED_PLAY_PICK_PROMPT.text().clone())),
            ];
            assert_eq!(seen, expected, "optional picks remain independent");
            assert_eq!(
                !e.committed().players[if newly_deleted { 0 } else { 1 }]
                    .battle
                    .iter()
                    .any(|i| i.iid == if newly_deleted { 3 } else { 2 }),
                delete,
                "only the chosen deletion removes its original instance"
            );
            assert_eq!(
                e.committed().players[0].battle.iter().any(|i| i
                    .stack()
                    .last()
                    .map(String::as_str)
                    == Some("T-G4")),
                play,
                "the green Lv.4 only enters if its independent play was accepted"
            );
        }
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. No shipped card contains [Antylamon] today; the fixture is synthetic (the pool is not a rule).
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "アンティラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "アンティラモン Zwart",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-EX"]));
        g.players[0].battle.push(stack_of(2, &["T-CT"]));
        g.players[0].hand = vec!["ST17-09".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Antylamon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[Antylamon Zwart] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
