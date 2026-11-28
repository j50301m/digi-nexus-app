//! EX12-064 Megadramon.
//! digimon; purple, black; play cost 7; level 5; DP 7000.
//! Traits: Cyborg, ME.
//! Form: Ultimate. Attribute: Virus.
//! Digivolve:
//! purple/black Lv.4: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Machine]/[ME] trait: Cost 3
//! [On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. If this effect didn't delete, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.[All Turns] [Once Per Turn] When any of your [Machine], [Cyborg] or [ME] trait Digimon are played, you may activate 1 of this Digimon's [When Digivolving] effects.
//! [Special Play Condition] Assembly -2: Lv.4 or lower [Machine]/[Cyborg]/[ME] trait card
//! Inherited:
//! [End of Attack] [Once Per Turn] By unsuspending this Digimon, delete 1 of your Digimon with the lowest play cost.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_064::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex12_064::DELETE_PICK;
use crate::decision::prompt::catalog::ex12_064::REACT_GATE;
use crate::decision::prompt::catalog::ex12_064::SAC_PICK;
use crate::decision::prompt::catalog::ex12_064::UNSUSPEND_GATE;

/// The Assembly slot: a Lv.≤4 [Machine]/[Cyborg]/[ME]-trait card.
fn assembly_lv4_mcme(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::ex12_064::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_064::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex12_064::TRAIT_EXACT_3.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Lv.≤4 Digimon (mandatory when possible,
/// Q6862); if this effect didn't ACTUALLY delete (Q6863 — no candidate, or the chosen one was
/// not deleted) ⇒ ＜De-Digivolve 1＞ 1 opponent Digimon.
fn delete_or_dedigivolve(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    let target = if cands.is_empty() {
        None
    } else {
        ctx.pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
    };
    delete_or_else(ctx, target, |ctx| {
        // Only targets ＜De-Digivolve 1＞ can affect: none ⇒ the pick auto-skips and the branch
        // resolves to nothing.
        Ok(
            match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
                Some(t) => Outcome::Sequence(vec![Op::DeDigivolve { iid: t, max: 1 }]),
                None => Outcome::Nothing,
            },
        )
    })
}

/// box2 `[All Turns][OPT]`: one of YOUR [Machine]/[Cyborg]/[ME] Digimon was played (self-play
/// included, Q6864) → may activate 1 of this Digimon's [When Digivolving] effects.
fn on_mcme_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            iid: ref subject,
            player,
            ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        let qualifies = top_card_def(ctx.game, ctx.registry, subject).is_some_and(|d| {
            d.is_digimon()
                && (crate::card_query::catalog::ex12_064::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::ex12_064::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::ex12_064::TRAIT_EXACT_3.matches(&d))
        });
        if !qualifies {
            return false;
        }
        true
    })
}

fn on_mcme_played(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.has_invocable_held_effect(&me, When::WhenDigivolving) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REACT_GATE)? {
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
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}

/// inherited `[End of Attack][OPT]`: by unsuspending the (suspended) host, delete 1 of YOUR
/// Digimon with the lowest play cost (mandatory once paid).
const INHERITED_UNSUSPEND_SACRIFICE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let host_suspended = crate::find_instance(ctx.game, &me)
            .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
            .is_some_and(|i| i.suspended());
        if !host_suspended || ctx.restricted(&me, Restriction::Unsuspend) {
            return false; // the "by unsuspending" cost is unpayable (§15-7-2)
        }

        // §15-7-5: "the player may choose to execute the content regardless of whether the
        // post-condition processing can be executed" — the unsuspend is paid even when nothing of yours
        // has a play cost, so the lowest-cost set is read on the board the cost left.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::UnsuspendSelf),
        benefit: &EffectStage::Process(|ctx, _input| {
            let yours = ctx.all_digimons(Filter::your_digimon());
            // Ruling 56 / Q843: only a Digimon that HAS a play cost is in the comparison — an
            // `i32::MAX` sentinel gets this right only while a priced rival exists, and ties every
            // cost-less Digimon at the "minimum" when none does.
            let cost_of = |iid: Iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.play_cost())
            };
            let min = CardNumber::lowest(yours.iter().map(|i| cost_of(i.clone())));
            if !min.exists() {
                return Ok(Outcome::Nothing); // no Digimon of yours has a play cost → no lowest
            };
            let tied: Vec<Iid> = yours
                .into_iter()
                .filter(|i| cost_of(i.clone()) == min)
                .collect();
            // §15-7-2: which of your Digimon dies is asked only once the unsuspend really happened.
            let target = match tied.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(tied, 1, 1, &SAC_PICK)?
                    .into_iter()
                    .next(),
            };
            let mut ops: Vec<Op> = Vec::new();
            if let Some(t) = target {
                ops.push(Op::Delete { iid: t });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-064",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::ME],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Machine]/[ME] trait: Cost 3 (one line per
        // trait alternative).
        DigivolveReq {
            traits: &["マシーン型"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ME"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: assembly_lv4_mcme,
            count: 1,
        }]),
        distinct_names: false,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. If this effect didn't delete, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のデジモン1体を≪退化1≫。",
                "【登場時】【進化時】消滅對方1隻Lv.4以下的數碼寶貝。若以此效果沒有消滅，將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。若通过此效果没有消灭，则将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターン1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] By unsuspending this Digimon, delete 1 of your Digimon with the lowest play cost.",
                "【アタック終了時】[ターン1回]このデジモンをアクティブにすることで、最も登場コストの低い自分のデジモン1体を消滅させる。",
                "【攻擊結束時】［每回合1次］將此數碼寶貝置為活動狀態，並消滅我方1隻登場消耗值最低的數碼寶貝。",
                "【攻击结束时】[每回合1次]可将此数码宝贝转换为活跃状态，并消灭我方1只登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Machine], [Cyborg] or [ME] trait Digimon are played, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【お互いのターン】[ターン1回]特徴「マシーン型」/「サイボーグ型」/「ME」を持つ自分のデジモンが登場したとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【雙方回合】［每回合1次］我方擁有「機械型」/「生化型」/「ME」特徵的數碼寶貝登場時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【双方的回合】[每回合1次]当我方拥有“机械型”/“改造型”/“ME”特征的数码宝贝登场时，可以发动此数码宝贝的1个【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_mcme_played_trigger)),
                run: |ctx| on_mcme_played(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_UNSUSPEND_SACRIFICE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static LV4: CardDef = CardDef {
        number: "T-LV464",
        name: "T-LV464",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV564",
        name: "T-LV564",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A cost-3 [ME] — box2's subject AND the lowest-cost sacrifice.
    static ME3: CardDef = CardDef {
        number: "T-ME364",
        name: "T-ME364",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    // A big cost-9 host for the inherited box.
    static HOST: CardDef = CardDef {
        number: "T-HOST64",
        name: "T-HOST64",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &LV4, &LV5, &ME3, &HOST])
    }

    // Q6862: a Lv.≤4 target exists → the delete pick is mandatory (no else branch). Playing 064
    // itself also fires box2 (Q6864 — it is [Cyborg]/[ME]); decline its gate.
    #[test]
    fn on_play_deletes_a_lv4_or_lower_opponent() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-064".into()];
        g.players[1].battle.push(inst(10, &["T-LV464"]));
        g.players[1].battle.push(inst(11, &["T-LV564"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        r = e.answer_choice(Answer::Iids(vec![10])); // the sole Lv.≤4 — mandatory delete
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // box2 gate (self-play, Q6864) — decline
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 is untouchable"
        );
        assert_eq!(c.memory, 8 - 7, "hard play pays 7");
    }

    // No Lv.≤4 opponent Digimon at all → "didn't delete" → the ＜De-Digivolve 1＞ branch.
    #[test]
    fn without_lv4_targets_it_dedigivolves_instead() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-064".into()];
        g.players[1].battle.push(inst(10, &["T-LV464", "T-LV564"])); // a Lv.5 STACK
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        r = e.answer_choice(Answer::Iids(vec![10])); // the De-Digivolve pick
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // box2 gate — decline
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-LV464"],
            "＜De-Digivolve 1＞ trashed the Lv.5 top instead of deleting"
        );
    }

    #[test]
    fn empty_opposing_field_keeps_the_choice_to_invoke_a_held_box() {
        // The ordinary shallow probe sees the invocation, not the child's future benefit.
        for accept in [false, true] {
            let reg = registry();
            let mut g = game();
            g.players[0].battle.push(inst(1, &["EX12-064"]));
            g.players[0].hand = vec![("T-ME364".to_string()).into()];
            g.memory = 5;
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref().unwrap().en,
                REACT_GATE.en
            );
            assert_eq!(e.answer_choice(Answer::Bool(accept)), StepResult::Idle);
            let done = e.committed();
            assert!(done.players[1].battle.is_empty());
            assert!(done.players[1].trash.is_empty());
            assert_eq!(done.players[0].battle.len(), 2);
            assert!(done.players[0].hand.is_empty());
            assert!(done.players[0].trash.is_empty());
            assert_eq!(done.memory, 2);
        }
    }

    // The other side of that line: a sourceless Lv.5 is a target the delete branch cannot take
    // and ＜De-Digivolve 1＞ cannot peel — and the gate IS now asked, because naming it is a
    // legal play the rules leave to the player (§15-15-5). Revert filter removal →
    // the pick has no candidates, the body is a provable no-op again → Idle → this fails.
    #[test]
    fn me_play_gate_asks_when_the_only_target_is_one_the_body_cannot_affect() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-064"]));
        g.players[1].battle.push(inst(10, &["T-LV564"]));
        g.players[0].hand = vec![("T-ME364".to_string()).into()];
        g.memory = 5;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::YesNo)
        ));
    }

    #[test]
    fn me_play_reactivates_the_when_digivolving_body() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX12-064"]));
        g.players[0].hand = vec![("T-ME364".to_string()).into()];
        g.players[1].battle.push(inst(10, &["T-LV464"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "box2's gate pauses");
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the re-activated body's delete pick"
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the re-activated [When Digivolving] body deleted the Lv.4"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-ME364")),
            "the played [ME] subject is on the field"
        );
    }

    #[test]
    fn empty_opposing_field_does_not_hide_a_granted_digivolving_draw() {
        static GRANTER: CardDef = CardDef {
            number: "T-464-ME-GRANTER",
            card_type: CardType::Tamer,
            effects: &[
                Effect::new(
                    When::Main,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GrantEffect {
                                    targets: vec![ctx.game.test_reference(1)],
                                    source: "T-464-ME-GRANTER".into(),
                                    effect_idx: 1,
                                    expires: crate::DurationData::ThisTurn,
                                },
                            ]))
                        },
                    },
                ),
                Effect::new(
                    When::WhenDigivolving,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Granted,
                        uses_per_turn: 1,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }]))
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ME3, &GRANTER]);
        let mut g = game();
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &[GRANTER.number])];
        g.players[0].hand = vec![ME3.number.into()];
        g.players[0].deck = vec![ME3.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(REACT_GATE.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMode { labels, .. } = &e.decision().unwrap().kind else {
            panic!("expected held effect selection");
        };
        let choice = labels
            .iter()
            .position(|l| l.en.as_ref() == GRANTER.number)
            .unwrap();
        assert_eq!(
            e.answer_choice(Answer::Number(choice as i32)),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand, [ME3.number]);
        assert!(e.committed().players[1].battle.is_empty());
    }

    // inherited [End of Attack][OPT]: unsuspend the attacker host, then delete YOUR lowest-cost
    // Digimon (the cost-3 ally, unique minimum → no tie pick).
    #[test]
    fn end_of_attack_unsuspends_host_and_deletes_own_lowest_cost() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX12-064", "T-HOST64"]));
        g.players[0].battle.push(inst(2, &["T-ME364"]));
        let mut tgt = inst(10, &["T-LV464"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the by-unsuspend gate pauses");
        r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 10, "unexpected decision loop");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the host unsuspended (the cost was paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the lowest-play-cost Digimon (cost 3) was deleted"
        );
        assert_eq!(CARD.digivolve.len(), 4, "two colour + two trait SDC lines");
        assert_eq!(CARD.assembly.as_ref().map(|a| a.discount), Some(2));
    }

    // Regression: "your Digimon with the lowest play cost" compares CURRENT play costs
    // (N2, Q2647 — a `Modifier::PlayCost` on the instance folds in). The printed-9 host under a −7
    // buff costs 2 NOW, below the printed-3 [ME]: the host itself is the sole lowest and is
    // deleted. (The printed read deleted the [ME].)
    #[test]
    fn end_of_attack_deletes_the_digimon_whose_current_cost_is_lowest() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        let mut host = inst(1, &["EX12-064", "T-HOST64"]); // printed 9
        host.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-7),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(host);
        g.players[0].battle.push(inst(2, &["T-ME364"])); // printed 3
        let mut tgt = inst(10, &["T-LV464"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the by-unsuspend gate pauses");
        r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 10, "unexpected decision loop");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host costs 9 − 7 = 2 NOW ⇒ it is the lowest ⇒ deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the printed-3 [ME] is no longer the lowest ⇒ survives"
        );
    }

    // Q6863: the only Lv.≤4 opponent Digimon can't be deleted by effects — choosing
    // it is mandatory (Q6862), the deletion is prevented, and "this effect didn't delete" is read
    // from the applied report ⇒ the ＜De-Digivolve 1＞ branch fires on the post-op board.
    #[test]
    fn choosing_a_deletion_immune_lv4_takes_the_dedigivolve_branch() {
        static IMM4: CardDef = CardDef {
            number: "T-IMM464",
            name: "T-IMM464",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV4, &IMM4]);
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-064".into()];
        g.players[1].battle.push(inst(10, &["T-LV464", "T-IMM464"])); // immune Lv.4 on a Lv.4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the mandatory delete pick");
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "not deleted ⇒ the ＜De-Digivolve 1＞ pick"
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // box2 gate (self-play, Q6864) — decline
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-LV464"],
            "the immune top survived the delete and was de-digivolved instead"
        );
    }

    // A "can't unsuspend" restriction makes the By cost unpayable, so its activation is absent.
    #[test]
    fn a_blocked_unsuspend_is_not_offered() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        let mut host = inst(1, &["EX12-064", "T-HOST64"]);
        host.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Unsuspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(host);
        // TWO of your Digimon tie for the lowest play cost, so the sacrifice really is a question.
        g.players[0].battle.push(inst(2, &["T-ME364"]));
        g.players[0].battle.push(inst(3, &["T-ME364"]));
        let mut tgt = inst(10, &["T-LV464"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut labels: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.as_ref().map(|l| l.en.to_string());
            let kind = d.kind.selection_kind().clone();
            if let Some(l) = label {
                labels.push(l);
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            !labels.iter().any(|l| l == UNSUSPEND_GATE.en.as_ref()),
            "the unpayable unsuspend cost is not offered: {labels:?}"
        );
        assert!(
            !labels.iter().any(|l| l == SAC_PICK.en.as_ref()),
            "no sacrifice pick when the unsuspend cost cannot be paid: {labels:?}"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2)
                && c.players[0].battle.iter().any(|i| i.iid == 3),
            "nothing of yours was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the host stayed suspended (the cost was refused)"
        );
    }

    // BT7-055 grants a hand-trash tax, so the optional By-cost remains a private choice.
    #[test]
    fn an_unsuspend_tax_keeps_the_hand_payment_choice() {
        let tax_source = crate::cards::card("BT7-055").expect("BT7-055 tax source");
        let reg = Registry::new(vec![&CARD, &LV4, &LV5, &ME3, &HOST, tax_source]);
        let mut g = game();
        g.turn = 1; // BT7-055's [Opponent's Turn] taxes player 1's Digimon.
        g.players[0].battle.push(inst(20, &["BT7-055"]));
        let mut target = inst(10, &["T-LV464"]);
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[1].battle.push(inst(1, &["EX12-064", "T-HOST64"]));
        // Two cards keep the shared tax picker visible; a sole legal tax card auto-resolves.
        g.players[1].hand = vec![
            ("T-ME364".to_string()).into(),
            ("T-LV564".to_string()).into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_cost_gate = false;
        for _ in 0..12 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&UNSUSPEND_GATE) {
                saw_cost_gate = true;
            }
            match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    r = e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    r = e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards {
                    options,
                    min: 1,
                    max: 1,
                    ..
                } => {
                    assert!(saw_cost_gate, "the card's By-cost gate came first");
                    assert_eq!(options, vec!["T-ME364".to_string(), "T-LV564".to_string()]);
                    assert_eq!(
                        e.game().players[1].hand,
                        vec!["T-ME364".to_string(), "T-LV564".to_string()],
                    );
                    return; // the shared tax executor, not this card, owns the hidden-hand choice.
                }
                other => panic!("unexpected decision {other:?}"),
            }
        }
        panic!("the taxed unsuspend never asked which hand card to trash");
    }
}
