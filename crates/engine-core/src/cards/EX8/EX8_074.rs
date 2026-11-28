//! EX8-074 MedievalGallantmon（メディーバルデュークモン） — digimon / green·red / Lv.6 / DP 11000 / play 11 / Mega / Data / [Warrior]·[Witchelny]·[Vortex Warriors].
//! Digivolve: colors green·red; cost 3; level 5.
//! Effect: このカードが登場するとき、デジモン2体をレストさせることで、支払う登場コスト-4。≪連携≫≪ヴォルテクス≫【進化時】デジモン1体をレストできる。その後、DP8000以下の相手のデジモン1体を消滅できる。レスト状態の他のデジモン1体ごとに、このDP消滅効果の上限+3000。【お互いのターン】[ターンに1回]デジモンが登場したとき、このデジモンの【進化時】効果1つを発揮できる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_074::ACTIVATE_GATE;
use crate::decision::prompt::catalog::ex8_074::DELETE_PICK;
use crate::decision::prompt::catalog::ex8_074::REDUCE_GATE;
use crate::decision::prompt::catalog::ex8_074::REDUCE_PICK;
use crate::decision::prompt::catalog::ex8_074::SUSPEND_PICK;

/// `When::WouldBePlayed` @ `ActiveAt::Hand`: by suspending EXACTLY 2 Digimon (either side), reduce this
/// card's play cost by 4 (all-or-nothing, Q3986/Q6721).
static REDUCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&REDUCE_GATE),
    payment: CostPlan::One(CostPart::SuspendCards {
        candidates: |ctx| ctx.all_digimons(Filter::any_digimon()),
        count: CostCardCount::Exact(2),
        prompt: &REDUCE_PICK,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(4)),
});

/// `[When Digivolving]`: (1) you may suspend 1 Digimon (either side); (2) you may delete 1 opponent
/// Digimon with DP ≤ 8000 + 3000 per OTHER suspended Digimon.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let susp_cands = ctx.all_digimons(Filter::any_digimon());
    if !susp_cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(susp_cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            move |ctx, _| delete_with_actual_suspends(ctx, me),
        ));
    }
    delete_with_actual_suspends(ctx, me)
}

fn delete_with_actual_suspends(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // The cap reads the actual board after the optional suspend. 「レスト状態の他のデジモン」 is
    // every suspended Digimon other than THIS one (the P-166 / BT5-053 / BT11-043 / EX3-045
    // wording: "other" relative to the card, so a suspended target counts, a suspended self does not).
    let opp_cands = ctx.all_digimons(Filter::opponent_digimon());
    let others = ctx
        .all_digimons(Filter::any_digimon().suspended(true))
        .into_iter()
        .filter(|s| *s != me)
        .count() as i32;
    let cap = CardNumber::new(8000_i32).plus(CardNumber::new(others).times(3000));
    let eligible: Vec<Iid> = opp_cands
        .into_iter()
        .filter(|target| ctx.dp(target) <= cap.plus(ctx.dp_deletion_cap_bonus()))
        .collect();
    if eligible.is_empty() {
        return Ok(finish(ops));
    }
    if let Some(target) = ctx
        .pick_from_iids_prompt(eligible, 0, 1, &DELETE_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Delete { iid: target });
    }
    Ok(finish(ops))
}

/// Collapse the op accumulator into an `Outcome` (empty → `Nothing`).
fn finish(ops: Vec<Op>) -> Outcome {
    if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    }
}

/// `[All Turns][Once Per Turn]` `When::WhenPlayed`: when a Digimon is played (either side, Q3988), you
/// may activate 1 of this Digimon's own [When Digivolving] effects.
fn all_turns_reactivate(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { .. } = play.receipt();
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&ACTIVATE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me,
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: false, // only THIS card's own printed [When Digivolving] box
        only_bottom: false,
        only_top_under: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-074",
    name: "メディーバルデュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // §4-24: the printed Green/Red Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WARRIOR,
        crate::TypeTrait::WITCHELNY,
        crate::TypeTrait::VORTEX_WARRIORS,
    ],
    properties: &[Property::Alliance, Property::Vortex],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may suspend 1 Digimon. Then, you may delete 1 of your opponent's 8000 DP or lower Digimon. For each other suspended Digimon, add 3000 to this DP deletion effect's maximum.",
                "【進化時】デジモン1体をレストできる。その後、DP8000以下の相手のデジモン1体を消滅できる。レスト状態の他のデジモン1体ごとに、このDP消滅効果の上限+3000。",
                "【進化時】1隻數碼寶貝可以休息。之後，可以消滅對方1隻DP值8000以下的數碼寶貝。每有1隻其他休息狀態的數碼寶貝，此DP消滅效果的上限+3000。",
                "【进化时】可以将1只数码宝贝转换为休息状态。此后，可以消灭对方1只DP不高于8000的数码宝贝。场上每存在1只休息状态的其它数码宝贝，此DP消灭效果的上限+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Digimon are played, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【お互いのターン】[ターンに1回]デジモンが登場したとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【雙方回合】［每回合1次］數碼寶貝登場時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【双方的回合】[每回合1次]当数码宝贝登场时，可以发动此数码宝贝的1个【进化时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by suspending 2 Digimon, reduce the play cost by 4.",
                "このカードが登場するとき、デジモン2体をレストさせることで、支払う登場コスト-4。",
                "這張卡片登場時，使2隻數碼寶貝休息，並耗費登場消耗值-4。",
                "当此卡牌将要登场时，可将2只数码宝贝转换为休息状态，并使需支付的登场费用-4。",
            ),
        },
    ],
    effects: &[
        // effect[0] "When this card would be played, by suspending 2 Digimon, reduce the play cost by 4."
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &REDUCE_STAGES,
            },
        ),
        // effect[1] [When Digivolving] suspend + capped delete.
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
        // effect[2] [All Turns][Once Per Turn] re-activate a [When Digivolving] box on any Digimon play.
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| all_turns_reactivate(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Lv.5 base to digivolve MedievalGallantmon from.
    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MINE3: CardDef = CardDef {
        number: "T-M3",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_8000: CardDef = CardDef {
        number: "T-F8",
        name: "Foeeightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_11000: CardDef = CardDef {
        number: "T-F11",
        name: "Foeelevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // effect[0]: playing MedievalGallantmon and suspending 2 Digimon → play cost 11 − 4 = 7.
    #[test]
    fn would_be_played_reduces_cost_by_4_suspending_two() {
        let reg = Registry::new(vec![&CARD, &MINE3]);
        let mut g = base_game();
        g.memory = 0;
        g.players[0].hand = vec!["EX8-074".into()];
        g.players[0].battle.push(inst(1, &["T-M3"], false));
        g.players[0].battle.push(inst(2, &["T-M3"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the reduce yes/no gate");
        assert_eq!(
            e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind
            )),
            StepResult::AwaitDecision,
            "pick 2 to suspend"
        );
        // The [When Digivolving] box does NOT fire on a play-from-hand (only on a digivolve), so the
        // only remaining decisions are the suspend pick. Answer with 2 iids; then the play resolves.
        let mut r = e.answer_choice(Answer::Iids(vec![1, 2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), -7, "11 − 4 = 7 paid");
        assert!(
            c.players[0].battle.iter().filter(|i| i.suspended).count() >= 2,
            "the 2 chosen Digimon were suspended as the cost"
        );
    }

    // effect[0] REVERT-PROOF: with only 1 Digimon on the board, the reduction is never offered (need 2
    // to suspend, Q6721) → the full cost 11 is paid.
    #[test]
    fn no_reduction_without_two_suspendable() {
        let reg = Registry::new(vec![&CARD, &MINE3]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX8-074".into()];
        g.players[0].battle.push(inst(1, &["T-M3"], false)); // only ONE Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 11,
            "full cost 11 paid (couldn't suspend 2)"
        );
    }

    // effect[1] cap: with NO other suspended Digimon, only a ≤8000 DP opponent is deletable (an 11000
    // DP foe is not). Drive the pure handler; decline the suspend, then delete the 8000.
    #[test]
    fn when_digivolving_cap_is_8000_without_other_suspends() {
        let reg = Registry::new(vec![&CARD, &FOE_8000, &FOE_11000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-074"], false));
        g.players[1].battle.push(inst(10, &["T-F8"], false)); // 8000 DP → within cap
        g.players[1].battle.push(inst(11, &["T-F11"], false)); // 11000 DP → over cap
        let answers = [
            Answer::Iids(vec![]), // decline the optional suspend
            Answer::Iids(vec![10]),
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-074".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        match when_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::Delete {
                            iid: expected_instance_0
                        } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                    "the 8000 DP foe is deletable within the base cap, got {ops:?}"
                );
                assert!(
                    !ops.iter().any(|o| matches!(&(o), crate::OpData::Delete {
                            iid: expected_instance_0
                        } if expected_instance_0.eq(&ctx.game.test_reference(11)))),
                    "the 11000 DP foe is over the 8000 cap"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // effect[1] cap: with ONE OTHER suspended Digimon on the board, the cap rises to 11000 → the 11000
    // DP foe becomes deletable. REVERT-PROOF for the +3000-per-other-suspended computation.
    fn when_digivolving_ops(g: &Game, reg: &Registry, answers: &[Answer]) -> Vec<Op> {
        let ctx = Ctx::test_new(
            g,
            reg,
            Some(1),
            Some("EX8-074".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            answers,
            0,
        );
        match when_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => ops,
            crate::OutcomeData::Nothing => Vec::new(),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // "Other" is relative to THIS Digimon: a suspended TARGET counts toward its own cap.
    #[test]
    fn a_suspended_target_counts_as_another_suspended_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE_11000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-074"], false));
        g.players[1].battle.push(inst(11, &["T-F11"], true)); // the 11000 DP target, suspended
        let ops = when_digivolving_ops(&g, &reg, &[Answer::Iids(vec![]), Answer::Iids(vec![11])]);
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Delete { iid } if iid == &crate::CardBoard::test_full(&g, 0).test_reference(11))),
            "8000 + 3000 (the suspended target is another Digimon) reaches 11000, got {ops:?}"
        );
    }

    // …and a suspended SELF does not.
    #[test]
    fn a_suspended_self_does_not_raise_the_cap() {
        let reg = Registry::new(vec![&CARD, &FOE_11000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-074"], true)); // digivolved from a suspended source
        g.players[1].battle.push(inst(11, &["T-F11"], false));
        let ops = when_digivolving_ops(&g, &reg, &[Answer::Iids(vec![])]);
        assert!(
            ops.is_empty(),
            "the cap stays 8000: this Digimon is not one of the OTHER suspended Digimon, got {ops:?}"
        );
    }

    #[test]
    fn when_digivolving_cap_rises_with_other_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE_11000, &MINE3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-074"], false));
        g.players[0].battle.push(inst(2, &["T-M3"], true)); // a SEPARATE already-suspended Digimon
        g.players[1].battle.push(inst(11, &["T-F11"], false)); // 11000 DP
        let answers = [
            Answer::Iids(vec![]), // decline the optional suspend (still 1 other suspended → cap 11000)
            Answer::Iids(vec![11]),
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-074".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        match when_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::Delete {
                        iid: expected_instance_0
                    } if expected_instance_0.eq(&ctx.game.test_reference(11)))),
                "cap 8000 + 3000 = 11000 makes the 11000 DP foe deletable, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: effect[1] `[When Digivolving]` driven through `Engine` — the siblings
    // build a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn when_digivolving_through_engine_deletes_within_cap() {
        let reg = Registry::new(vec![&CARD, &G5, &FOE_8000, &FOE_11000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].hand = vec!["EX8-074".into()];
        g.players[0].deck = vec!["T-G5".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F8"], false)); // 8000 → within the base cap
        g.players[1].battle.push(inst(11, &["T-F11"], false)); // 11000 → over it
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![]),   // decline the optional suspend
                Answer::Iids(vec![10]), // the only foe within the 8000 cap
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 8000 DP foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 DP foe was over the cap"
        );
        assert_eq!(c.memory, 10 - 3, "the Green Lv.5 line cost 3");
    }

    // Box coverage: effect[2] `[All Turns][OPT]` driven through `Engine` — playing a
    // Digimon re-activates MedievalGallantmon's own [When Digivolving] box, which then deletes.
    #[test]
    fn all_turns_reactivation_through_engine_deletes() {
        let reg = Registry::new(vec![&CARD, &MINE3, &FOE_8000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-074"], false));
        g.players[0].hand = vec!["T-M3".into()]; // play cost 3
        g.players[1].battle.push(inst(10, &["T-F8"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),     // yes, re-activate the [When Digivolving] box
                Answer::Iids(vec![]),   // decline its optional suspend
                Answer::Iids(vec![10]), // the 8000 DP foe
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the re-activated [When Digivolving] box deleted the 8000 DP foe"
        );
    }

    // effect[2]: when a Digimon is played (broadcast), MedievalGallantmon may re-activate its own
    // [When Digivolving] box.
    #[test]
    fn all_turns_offers_reactivation_on_any_play() {
        let reg = Registry::new(vec![&CARD]);
        let answers = [Answer::Bool(true)];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-074"], false));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-074".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 9,
                    player: 1,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayed,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match all_turns_reactivate(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::ActivateEffectBox {
                        target_iid: expected_instance_0,
                        when: When::WhenDigivolving,
                        include_under: false,
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(1)))),
                "re-activates this Digimon's own [When Digivolving] box, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
