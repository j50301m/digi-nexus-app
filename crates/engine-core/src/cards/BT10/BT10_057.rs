//! BT10-057 Bloomlordmon（ブルムロードモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, [Fairy], Vaccine.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [When Digivolving] You may suspend 1 of your Digimon. Then, gain 1 memory for each
//!           suspended Digimon with [Vegetation], [Plant], or [Fairy] in one of their traits you have
//!           in play. If you gain 2 or more memory by this effect, unsuspend this Digimon and it gains
//!           ＜Piercing＞ for the turn.
//!         [Your Turn] For every 2 suspended Digimon you have in play, this Digimon gets +2000 DP and
//!           gains ＜Security Attack +1＞.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1980, Q1981, Q1982.

use crate::card_query::catalog::bt10_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_057::SUSPEND_PICK;

/// Whether the field instance `iid`'s top card prints 「特徴に「植物型」か「妖精型」を含む」.
fn is_veg_plant_fairy(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
            || d.matches_trait(&query::TRAIT_CONTAINS_FAIRY)
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "You may suspend 1 of your Digimon" (incl. self, Q1980). Optional → labeled gate then pick.
    let suspend_cands = ctx.all_digimons(Filter::your_digimon());
    let mut suspend_choice: Option<Iid> = None;
    if !suspend_cands.is_empty() {
        suspend_choice = ctx
            .pick_from_iids_prompt(suspend_cands, 0, 1, &SUSPEND_PICK)?
            .into_iter()
            .next();
    }
    let first: Vec<Op> = suspend_choice
        .into_iter()
        .map(|iid| Op::Suspend { iid })
        .collect();
    if first.is_empty() {
        gain_after_suspend(ctx, me)
    } else {
        Ok(Outcome::then_sequence(first, move |ctx, _| {
            gain_after_suspend(ctx, me)
        }))
    }
}

fn gain_after_suspend(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;
    let count = ctx
        .all_digimons(Filter::your_digimon().suspended(true))
        .into_iter()
        .filter(|iid| is_veg_plant_fairy(ctx, iid.clone()))
        .count() as i32;
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::GainMemory {
            player: p,
            delta: count,
        }],
        move |_, applied| {
            if applied.count(0) >= 2 {
                Ok(Outcome::Sequence(vec![
                    Op::Unsuspend { iid: me.clone() },
                    Op::GrantKeyword {
                        targets: vec![me],
                        keyword: Kw::Piercing,
                        duration: Duration::ThisTurn,
                    },
                ]))
            } else {
                Ok(Outcome::Nothing)
            }
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT10-057",
    name: "ブルムロードモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(InstanceFilter::your_digimon().suspended(true))
                    .pairs()
                    .nonzero()
            },
            grants: &[
                CountedModifier::Dp(2000),
                CountedModifier::SecurityAttack(1),
            ],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may suspend 1 of your Digimon. Then, gain 1 memory for each suspended Digimon with [Vegetation], [Plant], or [Fairy] in one of their traits you have in play. If you gain 2 or more memory by this effect, unsuspend this Digimon and it gains ＜Piercing＞ for the turn.",
            "【進化時】自分のデジモン1体をレストできる。その後、特徴に「植物型」か「妖精型」を含むレスト状態の自分のデジモン1体ごとにメモリー+1。この効果でメモリー+2以上したとき、このデジモンをアクティブにし、このターンの間、このデジモンは≪貫通≫を得る。",
            "【進化時】我方1隻數碼寶貝可以休息。之後，我方每有1隻含有「植物型」或「妖精型」特徵休息狀態的數碼寶貝記憶體+1。使用此效果記憶體+2以上時，此數碼寶貝置為活動狀態，並在這個回合，此數碼寶貝獲得《貫通》。",
            "【进化时】可以将我方的1只数码宝贝转换为休息状态。此后，我方场上每存在1只特征中包含“植物型”或“妖精型”且处于休息状态的数码宝贝，内存值+1。当通过此效果内存值+2或更多时，将此数码宝贝转换为活跃状态，且本回合中，此数码宝贝获得《贯通》效果。",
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

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    static VEG: CardDef = CardDef {
        number: "T-VEG",
        name: "Vegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: with one already-suspended [Vegetation] ally, suspend Bloomlordmon itself
    // (a [Fairy], Q1980) → 2 suspended Veg/Plant/Fairy → gain 2 memory → unsuspend self + Piercing.
    #[test]
    fn digivolve_gains_two_then_unsuspends_self_with_piercing() {
        let reg = Registry::new(vec![&CARD, &SRC, &VEG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4; // exactly the Green-Lv.5 digivolve cost, so it nets to 0 before the effect gain
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // the source (becomes Bloomlordmon)
        g.players[0].battle.push(inst(2, &["T-VEG"], true)); // an already-suspended Vegetation ally
        g.players[0].hand = vec!["BT10-057".into()];
        g.players[0].deck = vec!["T-VEG".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    e.answer_choice(Answer::Iids(vec![1])) // suspend Bloomlordmon itself (Q1980)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // 4 (start) - 4 (Green-Lv.5 digivolve cost, paid from the same pool) + 2 (the effect gain:
        // one pre-suspended Veg ally + the just-suspended Bloomlordmon, a Fairy) = 2.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "gained 2 memory (2 suspended Veg/Plant/Fairy)"
        );
        // ≥2 → unsuspended self + Piercing.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "self unsuspended"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "self gained ＜Piercing＞"
        );
    }

    #[test]
    fn blocked_suspend_counts_only_the_existing_suspended_ally() {
        let reg = Registry::new(vec![&CARD, &SRC, &VEG]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 4;
        let mut source = inst(1, &[SRC.number], false);
        source.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        game.players[0].battle.push(source);
        game.players[0].battle.push(inst(2, &[VEG.number], true));
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].deck = vec![VEG.number.into(); 2];
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(&game, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut engine = Engine::new(game, &reg);
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![1])),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().memory,
            1,
            "only the already suspended Vegetation counts"
        );
        assert!(!crate::has_keyword(
            engine.committed(),
            &reg,
            1,
            Property::Piercing
        ));
    }

    // [Your Turn] per-2-suspended: 4 suspended friendly Digimon → +4000 DP and ＜Sec A.+2＞ (Q1981/82).
    #[test]
    fn your_turn_scales_per_two_suspended() {
        let reg = Registry::new(vec![&CARD, &VEG]);
        let mut g = Game::new();
        g.turn = 0;
        // Bloomlordmon (suspended, counts itself Q1982) + 3 suspended allies = 4 suspended → k=2.
        g.players[0].battle.push(inst(1, &["BT10-057"], true));
        g.players[0].battle.push(inst(2, &["T-VEG"], true));
        g.players[0].battle.push(inst(3, &["T-VEG"], true));
        g.players[0].battle.push(inst(4, &["T-VEG"], true));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000 + 4000,
            "k=2 → +4000 DP"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(2)),
            "＜Sec A.+2＞"
        );
    }

    // Synthetic Main wrapper isolates this real handler's actual GainMemory report at the bound.
    #[test]
    fn declined_suspend_uses_actual_memory_quantity_at_the_bound() {
        static INVOKER: CardDef = CardDef {
            number: "T-INVOKER",
            name: "Invoker",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            effects: &[Effect::new(
                When::Main,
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
        let reg = Registry::new(vec![&INVOKER, &VEG]);
        for memory in [8, 9, 10] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = memory;
            g.players[0].battle = vec![
                inst(1, &[INVOKER.number], false),
                inst(2, &[VEG.number], true),
                inst(3, &[VEG.number], true),
            ];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            assert_eq!(crate::memory_from(e.committed(), 0), 10);
            assert_eq!(
                crate::has_keyword(e.committed(), &reg, 1, Property::Piercing),
                memory == 8
            );
        }
    }
    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_accepts_rested_own_target_and_keeps_actual_counts()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for target in [Some(2), Some(3), None] {
            // Trusted snapshot: Lillymon is a green Lv.5 Fairy; Palmon is Vegetation.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].battle = vec![
                inst(1, &["ST4-10"], false),
                inst(2, &["ST4-04"], true),
                inst(3, &["ST4-04"], false),
                inst(4, &["ST4-04"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec!["ST1-03".into(); 4];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&game, &registry)
                    .map_err(|fault| format!("{fault:?}"))?
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                crate::state_selection_test_support::input(&mut engine, &registry, Ok(action)),
                StepResult::AwaitDecision
            );
            let decision = engine.decision().ok_or("suspend choice")?;
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = decision.kind.selection_kind()
            else {
                return Err("expected optional own selection".into());
            };
            assert_eq!(options, &vec![1, 2, 3, 4]);
            assert_eq!((*min, *max), (0, 1));
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    Answer::Iids(target.into_iter().collect())
                )?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().memory,
                if target == Some(3) { 9 } else { 8 }
            );
            assert!(crate::has_keyword(
                engine.committed(),
                &registry,
                1,
                Property::Piercing
            ));
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 14000);
            for (iid, suspended) in [(1, false), (2, true), (3, target == Some(3)), (4, true)] {
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(suspended)
                );
            }
        }
        Ok(())
    }
}
