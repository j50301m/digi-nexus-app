//! BT11-093 Yuuya Kuga（久我ユウヤ） — Black Tamer, play cost 4.
//! Effect:
//!   [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!   [Your Turn] When one of your Digimon digivolves into a Digimon with [Greymon] in its name, by
//!     suspending this Tamer, that Digimon gets +2000 DP until the end of your opponent's turn. If it
//!     digivolved into a same-level Digimon, it isn't affected by your opponent's Option cards until
//!     the end of your opponent's turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q2119-2121, §15-1-3, §15-7.

use crate::card_query::catalog::bt11_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_093::DP_GATE;

/// "into a Digimon with [Greymon] in its name" — §2-3-1-3 contains (alias-aware) on the new top.
fn greymon_name(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::NAME_CONTAINS_GREYMON)
}

/// 「同じLv.に進化していた」 reads the digivolution's own level receipt: every source's level
/// before the digivolution equals the level after it. A single source is one comparison; a DNA
/// digivolution compares EVERY source (provisional ruling of 2026-09-16, evidence B — no official
/// Q&A answers the mixed-level DNA case yet, and no confirmed real-card board reproduces it).
/// Missing event facts (an old save, a synthetic invocation) establish no comparison.
fn digivolved_into_same_level(ctx: &Ctx) -> bool {
    let Event::Digivolved { levels, .. } = &ctx.event else {
        return false;
    };
    levels.as_ref().is_some_and(|l| {
        l.after().exists() && l.before().len() > 0 && l.before().all(|b| b == l.after())
    })
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const DIGIVOLVE_OBSERVER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return false;
        };
        // "one of YOUR Digimon" digivolving.
        if crate::find_instance(ctx.game, iid.clone())
            .is_none_or(|(owner, _)| owner != ctx.controller)
        {
            return false;
        }
        // "into a Digimon with [Greymon] in its name" — read the NEW top.
        if !top_card_def(ctx.game, ctx.registry, iid.clone()).is_some_and(|d| greymon_name(&d)) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer: unavailable if already suspended / can't suspend / declined.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DP_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { iid, .. } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let target = iid.clone();

            Ok(Outcome::then_sequence(
                vec![Op::ModifyDp {
                    iid: target.clone(),
                    delta: 2000,
                    duration: Duration::UntilNextTurn,
                }],
                move |ctx, _| {
                    if !digivolved_into_same_level(ctx) {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                        targets: vec![target],
                        immunity: Immunity::OpponentOptionEffects,
                        duration: until_their_turn_end(ctx),
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-093",
    name: "久我ユウヤ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into a Digimon with [Greymon] in its name, by suspending this Tamer, that Digimon gets +2000 DP until the end of your opponent's turn. If it digivolved into a same-level Digimon, it isn't affected by your opponent's Option cards until the end of your opponent's turn.",
                "【自分のターン】自分のデジモンが名称に「グレイモン」を含むデジモンに進化したとき、このテイマーをレストさせることで、次の相手のターン終了まで、そのデジモンをDP+2000。同じLv.に進化していたなら、次の相手のターン終了まで、そのデジモンは相手のオプションカードの効果を受けない。",
                "【我方回合】我方數碼寶貝進化成名稱包含「暴龍獸」的數碼寶貝時，使此馴獸師休息，在下一個對方回合結束前，該數碼寶貝的DP值+2000。若進化為相同Lv.，在下一個對方回合結束前，該數碼寶貝不受對方行動卡的效果影響。",
                "【我方的回合】当我方数码宝贝进化成名称中包含“暴龙兽”的数码宝贝时，可将此驯兽师转换为休息状态，直到下个对方的回合结束为止，该数码宝贝的DP+2000。若进化成了相同Lv.，直到下个对方的回合结束为止，该数码宝贝不会受到对方选项卡牌的效果影响。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_OBSERVER_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Lv.5 digivolve target (cost 3 from a Lv.4).
    static GREYMON: CardDef = CardDef {
        number: "T-GRY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn same_level_receipt(before: Vec<Option<u8>>, after: Option<u8>) -> bool {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(on_field(1, "BT11-093"));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT11-093".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: before.len() > 1,
                from_trash: false,
                by_effect: false,
                levels: Some(DigivolutionLevels::fixture(before, after)),

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &[],
            0,
        );
        digivolved_into_same_level(&ctx)
    }

    // Provisional ruling (2026-09-16, no official Q&A yet): a DNA digivolution counts as
    // "digivolved into the same level" only when EVERY source's level equals the result.
    #[test]
    fn a_dna_digivolution_needs_every_source_at_the_result_level() {
        assert!(same_level_receipt(vec![Some(5), Some(5)], Some(5)));
        assert!(!same_level_receipt(vec![Some(5), Some(4)], Some(5)));
        assert!(!same_level_receipt(vec![Some(4), Some(5)], Some(5)));
        assert!(same_level_receipt(vec![Some(5)], Some(5)));
        assert!(!same_level_receipt(vec![Some(4)], Some(5)));
        assert!(
            !same_level_receipt(vec![], Some(5)),
            "no source: no comparison"
        );
        assert!(
            !same_level_receipt(vec![None, Some(5)], Some(5)),
            "a level-less source never matches"
        );
    }

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3 (BT3-093 idiom).
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "BT11-093"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Start of Your Turn] negative: 4 memory (> 2) → unchanged.
    #[test]
    fn start_of_turn_does_nothing_above_two() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 4;
        g.players[0].battle.push(on_field(1, "BT11-093"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "memory unchanged above 2");
    }

    // [Your Turn]: digivolving a Digimon into a [Greymon]-name card → suspend Yuuya, +2000 DP.
    #[test]
    fn digivolve_into_greymon_grants_plus_2000() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT11-093")); // Yuuya (reactor, unsuspended)
        g.players[0].battle.push(on_field(2, "T-AGU")); // the Lv.4 source
        g.players[0].hand = vec!["T-GRY".into()]; // Greymon (cost 3 line)
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // suspend to grant +2000
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Yuuya suspended (the cost)"
        );
        // Greymon base DP 9000 + 2000 = 11000.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            11000,
            "the Greymon got +2000 DP"
        );
    }

    // [Your Turn] negative: digivolving into a NON-[Greymon] card does not open the window.
    #[test]
    fn non_greymon_no_buff() {
        // A non-Greymon Lv.5 target.
        static NOTGREY: CardDef = CardDef {
            number: "T-NG",
            name: "ティラノモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AGUMON, &NOTGREY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT11-093"));
        g.players[0].battle.push(on_field(2, "T-AGU"));
        g.players[0].hand = vec!["T-NG".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "no window for a non-Greymon"
        );
        assert_eq!(crate::effective_dp(c, &reg, 2), 9000, "no +2000 DP");
    }

    // M7: a SAME-LEVEL digivolve into a [Greymon]-name Digimon also grants
    // `Immunity::OpponentOptionEffects` — an opponent Option's delete against it is a no-op.
    #[test]
    fn same_level_greymon_immune_to_opponent_option() {
        // A Lv.5 [Greymon] that digivolves FROM a Lv.5 (same-level line).
        static GREY5_FROM5: CardDef = CardDef {
            number: "T-G55",
            name: "Rustグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(5),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        // A Lv.5 base (the same-level under-card).
        static BASE5: CardDef = CardDef {
            number: "T-B5",
            name: "Base5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        // An opponent OPTION that deletes iid 2 (the digivolved Greymon).
        static OPT_DELETE: CardDef = CardDef {
            number: "T-OPTD",
            name: "OptDelete",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREY5_FROM5, &BASE5, &OPT_DELETE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT11-093")); // Yuuya
        g.players[0].battle.push(on_field(2, "T-B5")); // the Lv.5 same-level source
        g.players[0].hand = vec!["T-G55".into()]; // Lv.5 Greymon (same-level line, cost 2)
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // suspend Yuuya for the +2000 / immunity
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
            "same-level Greymon gained OpponentOptionEffects immunity"
        );
        // Now p1 uses an Option that tries to delete the immune Greymon → no-op.
        let mut g2 = c.clone();
        g2.turn = 1; // p1's turn
        g2.memory = -5;
        g2.players[1].battle.push(on_field(3, "T-FILL"));
        g2.players[1].hand = vec!["T-OPTD".into()];
        assert!(
            crate::legal_actions(&g2, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 1,
                    hand_idx: 0
                })
        );
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard2 = 0;
        while r2 == StepResult::AwaitDecision && guard2 < 20 {
            guard2 += 1;
            r2 = e2.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e2.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "the opponent Option could NOT delete the immune Greymon"
        );
    }

    fn level_change_receipt_survives_an_earlier_effect(same_level: bool) {
        static BASE5: CardDef = CardDef {
            number: "T-FACT5",
            name: "Base5",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static TARGET: CardDef = CardDef {
            number: "T-FACT-GREY",
            name: "Factグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Black],
                    level: Some(4),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Black],
                    level: Some(5),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
            ],
            effects: &[Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let me = ctx.self_iid.clone().unwrap();
                        let mut ops = vec![crate::OpData::TrashDigivolutionAt {
                            iid: me.clone(),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        me.clone(),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        }];
                        if ctx.game.instance(&ctx.game.test_reference(3)).is_some() {
                            ops.push(crate::OpData::PlaceUnderAsDigivolution {
                                source: ctx.game.test_reference(3),
                                host: me,
                            });
                        }
                        Ok(crate::OutcomeData::Sequence(ops))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AGUMON, &BASE5, &TARGET, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT11-093"));
        g.players[0]
            .battle
            .push(on_field(2, if same_level { "T-FACT5" } else { "T-AGU" }));
        if !same_level {
            g.players[0].battle.push(on_field(3, "T-FACT5"));
        }
        g.players[0].hand = vec!["T-FACT-GREY".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut e = Engine::new(g, &reg);
        let mut step = e.act(action);
        let mut changed = false;
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step =
                match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        let index = options
                            .iter()
                            .position(|o| o.card == "T-FACT-GREY")
                            .unwrap();
                        changed = true;
                        e.answer_choice(Answer::Number(index as i32))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert!(changed);
                        let stack = e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap()
                            .stack();
                        assert_eq!(stack.len(), if same_level { 1 } else { 2 });
                        assert!(
                            e.game().players[0].trash.iter().any(|card| card.number()
                                == if same_level { "T-FACT5" } else { "T-AGU" })
                        );
                        let saved = serde_json::to_string(&e.snapshot()).unwrap();
                        let mut restored =
                            Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                        assert_eq!(restored.decision(), e.decision());
                        let invalid = restored.answer_choice(Answer::Iids(vec![999]));
                        assert_eq!(invalid, StepResult::AwaitDecision);
                        assert_eq!(restored.decision(), e.decision());
                        let expected = e.answer_choice(Answer::Bool(true));
                        let actual = restored.answer_choice(Answer::Bool(true));
                        assert_eq!(actual, expected);
                        assert_eq!(
                            serde_json::to_value(restored.snapshot()).unwrap(),
                            serde_json::to_value(e.snapshot()).unwrap()
                        );
                        e = restored;
                        actual
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
        }
        assert_eq!(step, StepResult::Idle);
        assert!(changed);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 2), 11000);
        assert_eq!(
            crate::collect_modifiers(e.committed(), &reg, 2)
                .contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
            same_level,
            "the actual digivolution's levels survive later source removal or replacement"
        );
    }

    #[test]
    fn same_level_digivolution_still_grants_immunity_after_its_source_is_trashed() {
        level_change_receipt_survives_an_earlier_effect(true);
    }

    #[test]
    fn adding_a_same_level_source_does_not_rewrite_the_actual_digivolution() {
        level_change_receipt_survives_an_earlier_effect(false);
    }

    #[test]
    fn security_plays_yuuya_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT11-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-093")),
            "Yuuya played from security for free"
        );
    }
}
