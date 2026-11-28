//! EX10-021 Belphemon: Sleep Mode（ベルフェモン：スリープモード） — Digimon / Green·Purple / Lv.6 / DP 11000 / play cost 11 /
//!   Mega / Virus / [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Special Digivolution Condition]
//!   [Digivolve] [Belphemon: Rage Mode]: Cost 1
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 [Belphemon: Rage Mode] from your trash as this
//!     Digimon's top digivolution card, until your opponent's turn ends, this Digimon can't attack
//!     and your opponent's effects don't affect it.
//!   [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon suspend, by trashing 2
//!     cards in your hand, suspend 2 of their Digimon or Tamers.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5065, Q5066, Q5067.

use crate::cards::prelude::*;

const RAGE_MODE: &str = "ベルフェモン：レイジモード";

use crate::decision::prompt::catalog::ex10_021::HAND_TRASH_PICK;
use crate::decision::prompt::catalog::ex10_021::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_021::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex10_021::SUSPEND_PICK;

/// The opponent's non-facedown Digimon/Tamer instances (the card-type union `Filter` can't express).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: by placing 1 [Rage Mode] from trash as the top digivolution
/// card, until the opponent's turn ends this can't attack and their effects don't affect it.
use crate::decision::prompt::catalog::ex10_021::PLACE_PICK;

static ON_PLAY_PLACE_RAGE_MODE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: |d| crate::card_query::catalog::ex10_021::NAME_EXACT_1.matches(&d),
        count: CostCardCount::Exact(1),
        auto_all: true,
        prompt: &PLACE_PICK,
        below_top: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let dur = until_their_turn_end(ctx);
        {
            Ok(Outcome::Sequence(vec![
                Op::Restrict {
                    iid: me.clone(),
                    restriction: Restriction::Attack,
                    duration: dur.clone(),
                },
                Op::GrantImmunity {
                    targets: vec![me],
                    immunity: Immunity::OpponentAllEffects,
                    duration: dur,
                },
            ]))
        }
    }),
});

/// `[Opponent's Turn][Once Per Turn]` `When::WhenSuspended`: when an OPPONENT's Digimon suspends, by
/// trashing 2 hand cards (Q5065), suspend 2 of their Digimon or Tamers.
static OPP_SUSPEND_TRASH_TWO_SUSPEND_TWO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() == ctx.controller {
            return false; // [Opponent's Turn]
        }
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members
            .iter()
            .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
        {
            return false;
        }
        if ctx.game.own_hand().len() < 2 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(2),
            auto_single: false,
            prompt: &HAND_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the pool is read on the post-cost board.
            // Choose two as far as possible (§1-3-2, §15-10-2-1), including resting/immune cards.
            let targets = opponent_digimon_or_tamers(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let n = targets.len().min(2) as u8;
            let targets = ctx.pick_from_iids_prompt(targets, n, n, &SUSPEND_PICK)?;
            Ok(ops_or_nothing(Simultaneous::Suspend { targets }.into_ops()))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-021",
    name: "ベルフェモン：スリープモード",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // Printed Purple Lv.5 cost 3.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Belphemon: Rage Mode]: Cost 1 — a
        // bare-bracket name reference = exact name (`name_exact`, §2-3-1-2).
        DigivolveReq {
            cost: 1,
            name_exact: Some(RAGE_MODE),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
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
                "[On Play] [When Digivolving] By placing 1 [Belphemon: Rage Mode] from your trash as this Digimon's top digivolution card, until your opponent's turn ends, this Digimon can't attack and your opponent's effects don't affect it.",
                "【登場時】【進化時】自分のトラッシュから、「ベルフェモン：レイジモード」1枚をこのデジモンの進化元の上に置くことで、相手のターン終了まで、このデジモンはアタックできず、相手の効果を受けない。",
                "【登場時】【進化時】從我方廢卡區中，將1張「貝爾菲獸：憤怒型態」放置在此數碼寶貝的進化元上面，在對方回合結束前，此數碼寶貝無法攻擊，也不受對方的效果影響。",
                "【登场时】【进化时】可从我方的废弃区中，将1张“贝尔菲兽：愤怒形态”置于此数码宝贝的进化源最上方，直到对方的回合结束为止，此数码宝贝无法攻击，且不受到对方的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon suspend, by trashing 2 cards in your hand, suspend 2 of their Digimon or Tamers.",
                "【相手のターン】[ターンに1回]相手のデジモンがレストしたとき、自分の手札2枚を破棄することで、相手のデジモン/テイマー2体をレストさせる。",
                "【對方回合】［每回合1次］對方的數碼寶貝休息時，廢除我方手牌2張，並使對方2隻數碼寶貝/馴獸師休息。",
                "【对方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，可丢弃我方的2张手牌，并将对方的2只数码宝贝/驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_PLACE_RAGE_MODE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_PLACE_RAGE_MODE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &OPP_SUSPEND_TRASH_TWO_SUSPEND_TWO_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RAGE: CardDef = CardDef {
        number: "T-RAGE",
        name: "ベルフェモン：レイジモード",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "T-OPP",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Option that suspends p1's own iid 30 (fires the [Opponent's Turn] reactor for p0).
    static OPP_SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "T-SUSP",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(30),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some(RAGE_MODE) && r.cost == 1),
            "the SDC [Digivolve] [Belphemon: Rage Mode]: Cost 1 name-line"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"七大魔王")
        );
    }

    // [On Play]: place [Rage Mode] from trash as the top digivolution card; the placed Belphemon
    // can't attack and gains immunity to all opposing effects until the opponent's turn ends.
    #[test]
    fn on_play_places_rage_mode_and_grants_riders() {
        let reg = Registry::new(vec![&CARD, &RAGE, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX10-021".into()];
        g.players[0].trash = vec!["T-RAGE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX10-021"))
            .expect("Belphemon in play");
        // [Rage Mode] placed directly below the active top (the top digivolution card).
        assert_eq!(
            me.stack(),
            vec!["T-RAGE".to_string(), "EX10-021".to_string()],
            "[Rage Mode] placed as the top digivolution card (below the active top)"
        );
        assert!(
            crate::state::restriction_active(c, &reg, me.iid, Restriction::Attack),
            "the placed Belphemon can't attack"
        );
        assert!(
            me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::OpponentAllEffects))),
            "the opponent's effects don't affect it"
        );
    }

    // box #1 [When Digivolving]: digivolving into Belphemon: Sleep Mode places [Rage Mode] from trash
    // as the top digivolution card, with the same riders.
    #[test]
    fn when_digivolving_places_rage_mode_and_grants_riders() {
        static PUR5: CardDef = CardDef {
            number: "T-PUR5",
            name: "Pur5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUR5, &RAGE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-PUR5"])); // the digivolve source
        g.players[0].hand = vec!["EX10-021".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-RAGE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Belphemon in play");
        assert_eq!(
            me.stack(),
            vec![
                "T-PUR5".to_string(),
                "T-RAGE".to_string(),
                "EX10-021".to_string()
            ],
            "[Rage Mode] placed as the top digivolution card (below the active top)"
        );
        assert!(
            crate::state::restriction_active(c, &reg, me.iid, Restriction::Attack),
            "the digivolved Belphemon can't attack"
        );
        assert!(
            me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::OpponentAllEffects))),
            "the opponent's effects don't affect it"
        );
    }

    // REVERT-PROOF: with no [Rage Mode] in trash, the cost is unpayable → no placement, no riders.
    #[test]
    fn no_rage_mode_no_effect() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-021"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-021".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[0].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [Opponent's Turn][OPT]: an opponent Digimon suspends → by trashing 2 hand cards, suspend 2
    // opponent Digimon/Tamers.
    #[test]
    fn opp_suspend_trashes_two_suspends_two() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER, &OPP_SUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -1;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-021"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()]; // 2 hand cards to pay
        g.players[1].battle.push(inst(30, &["T-OPP"])); // suspended by T-SUSP → fires the reactor
        g.players[1].battle.push(inst(31, &["T-OPP"]));
        g.players[1].battle.push(inst(32, &["T-OPP"]));
        g.players[1].hand = vec!["T-SUSP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&SUSPEND_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Suspend 2 of p1's other Digimon (31, 32).
                    let pick: Vec<crate::Iid> =
                        options.into_iter().filter(|&x| x != 30).take(2).collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                // Default queue order asks each optional gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the trash-2 gate was offered on the opponent's suspend"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "2 hand cards were trashed as the cost"
        );
        let suspended = c.players[1]
            .battle
            .iter()
            .filter(|i| i.suspended && i.iid != 30)
            .count();
        assert_eq!(suspended, 2, "2 of the opponent's Digimon were suspended");
    }

    // §15-7-5: the opponent's board is empty by the time the reactor resolves, yet the trash-2 gate
    // is still offered and answering yes really pays it.
    #[test]
    fn the_gate_is_offered_with_no_suspend_target_left() {
        // A p1 [Main] Option that suspends its own iid 30 and then deletes it: the reactor fires,
        // but the opponent has nothing left to suspend.
        static SUSPEND_THEN_DELETE: CardDef = CardDef {
            number: "T-SUSPD",
            name: "T-SUSPD",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Suspend {
                            iid: ctx.game.test_reference(30),
                        },
                        crate::OpData::Delete {
                            iid: ctx.game.test_reference(30),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER, &SUSPEND_THEN_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // [Opponent's Turn]
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -1;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-021"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(30, &["T-OPP"])); // p1's ONLY Digimon
        g.players[1].hand = vec!["T-SUSPD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the trash-2 gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the cost really was paid — both hand cards are gone"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "the opponent had nothing left to suspend"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    fn finish_immunity_case<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                let restored = Engine::restore(
                    serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap())
                        .unwrap(),
                    registry,
                );
                for viewer in [0, 1] {
                    assert_eq!(
                        serde_json::to_value(
                            crate::player_view(engine.game(), viewer, registry).unwrap()
                        )
                        .unwrap(),
                        serde_json::to_value(
                            crate::player_view(restored.game(), viewer, registry).unwrap()
                        )
                        .unwrap(),
                    );
                }
                return;
            }
            let decision = engine.decision().unwrap();
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(i32::try_from(options.len()).unwrap())
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    Answer::Iids(vec![1])
                }
                _ => crate::card_test_choices::first_complete_selection(&decision.kind),
            };
            step = crate::card_deadline_test_support::answer(engine, registry, answer);
        }
        panic!("public immunity scenario did not finish");
    }

    fn protected_sleep_security_case(card: &str) {
        use crate::card_deadline_test_support as witness;
        let registry = crate::card_registry();
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].battle = vec![
                witness::instance(1, &["ST6-11"]),
                witness::instance(2, &["ST5-02"]),
            ];
            game.players[owner].hand = vec![card.into()];
            game.players[owner].trash = vec!["BT13-091".into()];
            game.players[1 - owner].security = vec![SecCard::down("ST1-16".into())];
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            assert_eq!(
                engine.game().players[owner].battle[0].stack(),
                vec!["ST6-11", "BT13-091", card]
            );
            assert!(crate::state::restriction_active(
                engine.game(),
                &registry,
                1,
                Restriction::Attack
            ));
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 1
                        && instance.stack_top().is_some_and(|number| number == card)),
                "all opposing effects includes Gaia Force security, not only Digimon effects"
            );
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 2)
            );
            assert!(
                !engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|number| number == card)
            );
        }
    }

    #[test]
    fn sleep_mode_blocks_option_security_on_own_turn() {
        protected_sleep_security_case("EX10-021");
    }

    #[test]
    fn existing_sleep_mode_keeps_all_opposing_effect_protection() {
        protected_sleep_security_case("BT13-088");
    }

    fn sleep_suspension_game(owner: Pid, targets: &[&str]) -> Game {
        use crate::card_deadline_test_support as witness;
        let mut game = witness::game(1 - owner);
        game.players[owner].battle = vec![witness::instance(1, &["BT4-084", "EX10-021"])];
        game.players[owner].hand = vec!["ST1-03".into(), "ST2-03".into()];
        game.players[owner].security = vec![SecCard::down("ST1-03".into()); 3];
        game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
        for (index, card) in targets.iter().enumerate() {
            game.players[1 - owner]
                .battle
                .push(witness::instance(11 + index as crate::Iid, &[*card]));
        }
        game
    }

    fn resolve_sleep_suspension<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        targets: &[crate::Iid],
        pay: bool,
    ) -> (usize, usize) {
        use crate::card_deadline_test_support as witness;
        let owner = 1 - engine.game().turn;
        let mut result = witness::act(
            engine,
            registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        let (mut offers, mut picks) = (0, 0);
        for _ in 0..64 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let question = engine.decision().expect("public selection").clone();
            let is_offer = question.prompt.intent == PickIntent::MayActivate
                && question
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(question.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE);
            if is_offer {
                offers += 1;
                assert_eq!(question.chooser, owner);
            }
            let answer = if is_offer && !pay {
                Answer::Bool(false)
            } else if question.prompt.label.as_ref() == Some(&SUSPEND_PICK) {
                picks += 1;
                assert_eq!(question.chooser, owner);
                assert!(engine.game().players[owner].hand.is_empty());
                assert_eq!(engine.game().players[owner].trash.len(), 2);
                for card in ["ST1-03", "ST2-03"] {
                    assert!(
                        engine.game().players[owner]
                            .trash
                            .iter()
                            .any(|paid| paid == card)
                    );
                }
                let DecisionKind::ChooseDigimon {
                    options,
                    min,
                    max,
                    allow_none,
                } = question.kind.selection_kind()
                else {
                    panic!("expected the printed suspension selection");
                };
                assert_eq!((*min, *max), (targets.len() as u8, targets.len() as u8));
                assert!(!allow_none);
                assert!(targets.iter().all(|target| options.contains(target)));
                Answer::Iids(targets.to_vec())
            } else {
                match question.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => crate::card_test_choices::first_complete_selection(&question.kind),
                }
            };
            result = witness::answer(engine, registry, answer);
        }
        assert_eq!(result, StepResult::Idle);
        (offers, picks)
    }

    #[test]
    fn real_tamers_suspend_together_and_neodevimon_gains_once() {
        // Only the immunity control is synthetic; actor, observer and ordinary targets are real.
        static IMMUNE: CardDef = CardDef {
            number: "T-SLEEP-IMMUNE",
            name: "Immune Tamer control",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
                },
            }],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&IMMUNE);
        let registry = Registry::new(cards);
        for owner in [0, 1] {
            for (targets, resting, gain) in [
                (["ST1-12", "ST2-12"], 0, 1),
                (["ST1-12", "ST2-12"], 1, 1),
                (["ST1-12", "ST2-12"], 2, 0),
                (["T-SLEEP-IMMUNE", "ST2-12"], 0, 1),
            ] {
                let mut game = sleep_suspension_game(owner, &targets);
                for target in game.players[1 - owner]
                    .battle
                    .iter_mut()
                    .skip(1)
                    .take(resting)
                {
                    target.suspended = true;
                }
                let memory = game.memory;
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    resolve_sleep_suspension(&mut engine, &registry, &[11, 12], true),
                    (1, 1)
                );
                assert!(engine.game().players[owner].hand.is_empty());
                assert_eq!(engine.game().players[owner].trash.len(), 3);
                assert_eq!(
                    engine.game().memory,
                    memory + if owner == 0 { gain } else { -gain }
                );
                for (index, card) in targets.iter().enumerate() {
                    let target = engine.game().players[1 - owner]
                        .battle
                        .iter()
                        .find(|target| target.iid == 11 + index as crate::Iid)
                        .unwrap();
                    assert_eq!(target.suspended, *card != IMMUNE.number);
                }
                let activations = engine
                    .events()
                    .iter()
                    .filter(|event| {
                        matches!(
                            event, ClientEvent::EffectActivated { inherited_from: Some(card), .. }
                                if card.card.as_deref() == Some("BT4-084")
                        )
                    })
                    .count();
                assert_eq!(activations, gain as usize, "Q1230: one simultaneous timing");
                let changed = engine
                    .events()
                    .iter()
                    .filter(|event| {
                        matches!(
                            event, ClientEvent::SuspendChanged { card, suspended: true }
                                if card.iid.is_some_and(|iid| [11, 12].contains(&iid))
                        )
                    })
                    .count();
                assert_eq!(
                    changed,
                    if resting == 2 {
                        0
                    } else if resting == 1 || targets[0] == IMMUNE.number {
                        1
                    } else {
                        2
                    }
                );
                if targets[0] == IMMUNE.number {
                    assert!(engine.events().iter().any(|event| matches!(
                        event, ClientEvent::EffectUnaffected { card, .. } if card.iid == Some(11)
                    )));
                }
            }
        }
    }

    #[test]
    fn real_digimon_and_mixed_targets_preserve_both_observer_qualifications() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for (targets, gain) in [(["ST1-03", "ST2-03"], 2), (["ST1-03", "ST1-12"], 3)] {
                let mut game = sleep_suspension_game(owner, &targets);
                game.players[owner]
                    .battle
                    .push(witness::instance(2, &["BT2-079"]));
                let memory = game.memory;
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    resolve_sleep_suspension(&mut engine, &registry, &[11, 12], true),
                    (1, 1)
                );
                assert_eq!(
                    engine.game().memory,
                    memory + if owner == 0 { gain } else { -gain }
                );
                assert_eq!(engine.events().iter().filter(|event| matches!(
                    event, ClientEvent::EffectActivated { source, .. } if source.iid == Some(2)
                )).count(), 2, "attack suspension and one subsequent batch");
                assert!(
                    engine.game().players[1 - owner]
                        .battle
                        .iter()
                        .filter(|card| [11, 12].contains(&card.iid))
                        .all(|card| card.suspended)
                );
                assert!(engine.game().players[owner].hand.is_empty());
            }
        }
    }

    #[test]
    fn declined_or_unpayable_cost_does_not_suspend_targets() {
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for (hand_size, pay) in [(0, true), (1, true), (2, false)] {
                let mut game = sleep_suspension_game(owner, &["ST1-12", "ST2-12"]);
                game.players[owner].hand.truncate(hand_size);
                let memory = game.memory;
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    resolve_sleep_suspension(&mut engine, &registry, &[11, 12], pay),
                    (usize::from(hand_size == 2), 0)
                );
                assert_eq!(engine.game().players[owner].hand.len(), hand_size);
                assert_eq!(engine.game().players[owner].trash.len(), 1);
                assert_eq!(engine.game().memory, memory);
                assert!(
                    engine.game().players[1 - owner]
                        .battle
                        .iter()
                        .filter(|card| [11, 12].contains(&card.iid))
                        .all(|card| !card.suspended)
                );
            }
        }
    }

    #[test]
    fn one_already_suspended_target_still_pays_and_selects_what_exists() {
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let game = sleep_suspension_game(owner, &[]);
            let memory = game.memory;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                resolve_sleep_suspension(&mut engine, &registry, &[10], true),
                (1, 1)
            );
            assert!(engine.game().players[owner].hand.is_empty());
            assert_eq!(engine.game().players[owner].trash.len(), 3);
            assert_eq!(engine.game().memory, memory);
            assert!(engine.events().iter().any(|event| matches!(
                event, ClientEvent::PaidForNothing { source, .. } if source.iid == Some(1)
            )));
        }
    }
}
