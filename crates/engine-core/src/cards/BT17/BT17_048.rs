//! BT17-048 Argomon（アルゴモン） — Digimon / Green·Purple / Lv.5 / DP 7000 / play 8 / digivolve Green·Purple 5
//!   from Lv.4 / Ultimate / Virus / [Mutant].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 [Argomon]: Cost 4
//!         When this card would be digivolved into, by suspending up to 5 Tamers, reduce the
//!           digivolution cost by 1 for each Tamer this effect suspended.
//!         [Opponent's Turn] None of your opponent's Tamers can unsuspend.
//!         [On Deletion] If you have 4 or more [Argomon] in your trash, you may play 1 level 6
//!           [Argomon] from your hand without paying the cost.
//! Inherited: [When Attacking] [Once Per Turn] By suspending 1 of your [Rhythm], unsuspend this
//!           Digimon.
//! Security: (none)
//! Q&A:
//!   Q2799 — the "when this card would be digivolved into" cost may suspend Tamers from among BOTH
//!     your own AND your opponent's Tamers (the candidate pool is "Tamers", not "your Tamers").
//!   Q2800 — the `[On Deletion]` "4 or more [Argomon] in your trash" is judged AFTER this card / its
//!     digivolution-card [Argomon]s are sent to the trash (so 3 in trash + this Argomon → 4 → fires).
//!
//! Q&A references: Q2965.

use crate::card_query::catalog::bt17_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_048::EOA_RHYTHM_PICK;
use crate::decision::prompt::catalog::bt17_048::EOA_UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt17_048::PLAY_LV6_GATE;
use crate::decision::prompt::catalog::bt17_048::SUSPEND_TAMERS_PICK;

/// "[Argomon]" — a card whose name contains "Argomon" (alias-aware, §A7).
fn argomon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_ARGOMON.matches(&d)
}
/// "level 6 [Argomon]" Digimon.
fn lv6_argomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(6) && argomon(d)
}

/// `When::WouldDigivolve` into THIS card: by suspending up to 5 Tamers (own + opp, Q2799), reduce the
/// digivolution cost by 1 for each Tamer suspended.
static WOULD_DIGIVOLVE_REDUCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::SuspendCards {
        candidates: |ctx| {
            (0..2)
                .flat_map(|player| ctx.game.battle(player))
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid())
                .collect()
        },
        count: CostCardCount::UpTo(5),
        prompt: &SUSPEND_TAMERS_PICK,
    }),
    benefit: &EffectStage::Replace(|_, input| {
        Replace::ReduceDigivolveCost(
            input
                .paid()
                .map(|paid| paid.applied().count(0) as i32)
                .unwrap_or(0),
        )
    }),
});

/// `[On Deletion]`: if ≥4 [Argomon] in your trash, you may play 1 Lv.6 [Argomon] from hand free.
fn on_deletion_play_lv6(ctx: &ActivationCtx) -> RunResult {
    let argomon_in_trash = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(argomon))
        .count();
    if argomon_in_trash < 4 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lv6_argomon, &PLAY_LV6_GATE)
}
/// Opponent recipient: a Tamer top.
fn opponent_tamer(def: &FieldCard<'_>, _: crate::CardInstanceRead<'_>) -> bool {
    def.is_tamer()
}

/// inherited `[When Attacking][OPT]`: by suspending 1 of your [Rhythm], unsuspend this Digimon.
const INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&EOA_UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7-5: the suspend cost is the whole offer test — an already-unsuspended carrier only means
            // the BENEFIT (unsuspend this Digimon) has nothing to do, which does not withhold the gate.
            // §15-7 cost candidates: the controller's unsuspended [Rhythm] (a [Rhythm] already suspended
            // can't pay the suspend cost). [Rhythm] is a Tamer — scan the battle area by name.
            let rhythm_cands: Vec<Iid> = ctx
                .game
                .battle(ctx.controller)
                .filter(|i| !i.suspended() && !ctx.restricted(&i.iid(), Restriction::Suspend))
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid())
                        .is_some_and(|d| d.matches_name(&query::NAME_EXACT_2))
                })
                .map(|i| i.iid())
                .collect();
            if rhythm_cands.is_empty() {
                return Vec::new();
            }
            rhythm_cands
        },
        prompt: &EOA_RHYTHM_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-048",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 [Argomon]: Cost 4
        DigivolveReq {
            level: Some(4),
            cost: 4,
            name_exact: Some("アルゴモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you have 4 or more [Argomon] in your trash, you may play 1 level 6 [Argomon] from your hand without paying the cost.",
                "【消滅時】自分のトラッシュに「アルゴモン」が4枚以上あるなら、自分の手札から、Lv.6の「アルゴモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】若我方廢卡區的「阿爾戈獸」有4張以上，從我方手牌中，1張Lv.6的「阿爾戈獸」不需耗費消耗值即可登場。",
                "【消灭时】若我方的废弃区中有4张或更多“阿耳戈兽”，则可以从我方的手牌中，不支付费用登场1张Lv.6的“阿耳戈兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By suspending 1 of your [Rhythm], unsuspend this Digimon.",
                "【アタック時】[ターンに1回]自分の「リズム」1体をレストさせることで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］使我方1隻「莉茲姆」休息，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可将我方的1只“莉兹姆”转换为休息状态，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be digivolved into, by suspending up to 5 Tamers, reduce the digivolution cost by 1 for each Tamer this effect suspended.",
                "このカードに進化するとき、テイマー5体までをレストさせることで、この効果でレストした1体ごとに、支払う進化コスト-1。",
                "進化成這張卡片時，使至多5隻馴獸師休息，每有1隻以此效果休息的馴獸師，耗費進化消耗值-1。",
                "当将要进化成此卡牌时，可将最多5张驯兽师转换为休息状态，通过此效果每有1张转换为休息状态的驯兽师，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged_incoming_digivolution(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &WOULD_DIGIVOLVE_REDUCE_STAGES,
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_lv6(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &INHERITED_WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(opponent_tamer),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Unsuspend)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARGO_LV4: CardDef = CardDef {
        number: "T-ARG4",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ARGO_LV6: CardDef = CardDef {
        number: "T-ARG6",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RHYTHM_T: CardDef = CardDef {
        number: "T-RHY",
        name: "リズム",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // When-would-digivolve-into: suspend 2 Tamers → cost reduced by 2 (5 − 2 = 3 paid).
    #[test]
    fn would_digivolve_suspends_tamers_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV4, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ARG4"], false)); // Lv.4 Argomon source (cost-4 line)
        g.players[0].battle.push(inst(2, &["T-TAM"], false)); // own Tamer #1
        g.players[0].battle.push(inst(3, &["T-TAM"], false)); // own Tamer #2
        g.players[0].hand = vec!["BT17-048".into()];
        g.players[0].deck = vec!["T-ARG4".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // The cheapest line is the special "Lv.4 [Argomon]: cost 4". Suspend 2 Tamers → 4 − 2 = 2.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Two digivolve lines (special cost-4 + dual-colour cost-5) → ChooseMode over the
                // original requirement groups; index 0 = the cheaper cost-4 special line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // the "up to 5 Tamers" suspend pick (pick_from_iids → ChooseDigimon) — both own Tamers
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick: Vec<crate::Iid> =
                        options.into_iter().filter(|i| *i == 2 || *i == 3).collect();
                    e.answer_choice(Answer::Iids(pick))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-048")),
            "digivolved into BT17-048"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("t2")
                .suspended,
            "Tamer 2 suspended (cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .expect("t3")
                .suspended,
            "Tamer 3 suspended (cost)"
        );
        // 10 − (4 − 2) = 8.
        assert_eq!(crate::memory_from(c, 0), 8, "cost 4 reduced by 2 = 2 paid");
    }

    // [Opponent's Turn] aura: opponent Tamers can't unsuspend.
    #[test]
    fn opp_tamers_cant_unsuspend_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p0's Argomon's aura is live)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-048"], false)); // the aura source
        g.players[1].battle.push(inst(10, &["T-TAM"], true)); // an opponent Tamer
        crate::persistent_test_support::assert_unsuspend_allowed(&g, &reg, 10, false);
        let locked = |g: &Game, iid| {
            crate::collect_modifiers(g, &reg, iid)
                .contains(&Modifier::Restrict(Restriction::Unsuspend))
        };
        assert!(
            locked(&g, 10),
            "opponent Tamer is locked on the opponent's turn"
        );
        // On the controller's own turn the [Opponent's Turn] aura is OFF.
        g.turn = 0;
        assert!(
            !locked(&g, 10),
            "aura inactive on the controller's own turn"
        );
    }

    // [On Deletion]: ≥4 [Argomon] in trash (including this one) → may play a Lv.6 [Argomon] from hand.
    #[test]
    fn on_deletion_plays_lv6_argomon() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ARGO_LV4, &ARGO_LV6, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent attacks and deletes p0's Argomon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p1's turn → memory on the turn player's side so the turn doesn't auto-end
        g.next_iid = 30;
        // The BT17-048 stack: top BT17-048 (an Argomon) + 3 Lv.4 Argomon under it = 4 Argomon → trash.
        g.players[0]
            .battle
            .push(inst(1, &["T-ARG4", "T-ARG4", "T-ARG4", "BT17-048"], true));
        g.players[0].hand = vec!["T-ARG6".into()];
        g.players[1].battle.push(inst(2, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Argomon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ARG6")),
            "played a Lv.6 [Argomon] from hand for free (Q2800 — 4 Argomon in trash after deletion)"
        );
    }

    // §15-7-5: the [Rhythm] suspend cost is payable, so the gate is offered even when the carrier
    // is already unsuspended and the benefit (unsuspend it) has nothing to do. Driven by an attack
    // that does NOT suspend the attacker, so the carrier is unsuspended when the box runs.
    #[test]
    fn the_rhythm_gate_is_offered_when_the_carrier_is_already_unsuspended() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        // Its [Main] makes iid 1 attack the player WITHOUT suspending.
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ForceAttack {
                                attacker: ctx.game.test_reference(1),
                                end_of_turn: false,
                                suspend: false,
                                digimon_only: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &RHYTHM_T, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-048", "T-CAR"], false));
        g.players[0].battle.push(inst(2, &["T-RHY"], false)); // the [Rhythm] cost
        g.players[0].battle.push(inst(3, &["T-DRV"], false));
        g.players[1].security = vec![SecCard::down("T-RHY".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&EOA_UNSUSPEND_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&EOA_UNSUSPEND_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — a [Rhythm] can pay");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("rhythm")
                .suspended,
            "the [Rhythm] cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // inherited [When Attacking][OPT]: suspend a [Rhythm] → unsuspend the (suspended) carrier.
    #[test]
    fn inherited_unsuspends_self_by_suspending_rhythm() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &RHYTHM_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // BT17-048 buried under an 11000 carrier (inherited box live); it attacks the player (the
        // attack declaration suspends the carrier), then the inherited box may unsuspend it.
        g.players[0]
            .battle
            .push(inst(1, &["BT17-048", "T-CAR"], false));
        g.players[0].battle.push(inst(2, &["T-RHY"], false)); // an unsuspended [Rhythm] (the cost)
        g.players[1].security = vec![SecCard::down("T-RHY".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
                .find(|i| i.iid == 2)
                .expect("rhythm")
                .suspended,
            "[Rhythm] suspended (cost)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended,
            "the carrier unsuspended itself via the inherited box"
        );
    }
    #[test]
    fn would_pick_excludes_unpayable_tamers_and_keeps_both_players() {
        for pay in [false, true] {
            let reg = Registry::new(vec![&CARD, &ARGO_LV4, &TAMER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 10;
            g.players[0].battle = vec![
                inst(1, &["T-ARG4"], false),
                inst(2, &["T-TAM"], false),
                inst(3, &["T-TAM"], true),
            ];
            let mut locked = inst(4, &["T-TAM"], false);
            locked.buffs_mut().push(Buff::rule(
                BuffKind::Restrict(Restriction::Suspend),
                crate::DurationData::Permanent,
            ));
            g.players[1].battle = vec![locked, inst(5, &["T-TAM"], false)];
            g.players[0].hand = vec!["BT17-048".into()];
            g.players[0].deck = vec!["T-ARG4".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_cost = false;
            for _ in 0..8 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                let answer = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseMode { .. }
                        if d.prompt.intent == PickIntent::DigivolveCost =>
                    {
                        Answer::Number(0)
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        saw_cost = true;
                        assert_eq!(min, 0);
                        assert_eq!(options, vec![2, 5]);
                        Answer::Iids(if pay { vec![2, 5] } else { vec![] })
                    }
                    kind => panic!("unexpected decision: {kind:?}"),
                };
                r = e.answer_choice(answer);
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_cost);
            let c = e.committed();
            assert_eq!(c.memory, if pay { 8 } else { 6 });
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .suspended,
                pay
            );
            assert_eq!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 5)
                    .unwrap()
                    .suspended,
                pay
            );
            assert!(
                !c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 4)
                    .unwrap()
                    .suspended
            );
        }
    }
}
