//! EX10-052 Lucemon: Chaos Mode（ルーチェモン：フォールダウンモード） — Digimon / Purple·Yellow / Lv.5 / DP 13000 / play cost 13 /
//!   Ultimate / Virus / [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple/Yellow Lv.4: Cost 7 (§4-24 colour OR → two single-colour lines).
//!   [Special Digivolution Condition] [Digivolve] [Lucemon]: Cost 5 (name-exact, §2-3-1-2).
//! [Effect]
//!   [When Digivolving] [When Attacking] By trashing 1 card in your hand, your opponent may delete 1
//!     of their Digimon or Tamers. If this effect didn't delete, ＜Recovery +1 ≪Deck≫＞.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, your opponent may
//!     delete 1 of their Digimon or Tamers. If this effect didn't delete, it doesn't leave.
//! [Inherited] (none)   [Security] (none)
//!
//! References: Q5135, §15-7, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_052::OPP_DELETE_OR_RECOVERY;
use crate::decision::prompt::catalog::ex10_052::OPP_DELETE_OR_STAYS;
use crate::decision::prompt::catalog::ex10_052::TRASH_COST_GATE;
use crate::decision::prompt::catalog::ex10_052::TRASH_COST_PICK;

/// The opponent's own battle-area Digimon/Tamer iids (the delete-choice pool).
fn opp_own_targets(ctx: &Ctx, opp: Pid) -> Vec<Iid> {
    ctx.game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[When Digivolving]`/`[When Attacking]` shared body.
const WHEN_DIG_OR_ATT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let opp = 1 - p;

            // "your opponent may delete 1 of their Digimon or Tamers" (0-or-1 opponent chooser).
            let opts = opp_own_targets(ctx, opp);
            let chosen = if opts.is_empty() {
                Vec::new()
            } else {
                ctx.pick_from_iids_for_prompt(opp, opts, 0, 1, &OPP_DELETE_OR_RECOVERY)?
            };
            let recovery = Op::ToSecurityFromDeck { player: p, n: 1 };
            let Some(victim) = chosen.first().cloned() else {
                // "If this effect didn't delete" (declined / no candidate) ⇒ the ACTIVATOR
                // ＜Recovery +1＞.
                return Ok(Outcome::Sequence(vec![recovery]));
            };
            // "didn't delete" is the ACTUAL deletion of the opponent's chosen card.
            Ok(Outcome::then_sequence(
                vec![Op::Delete {
                    iid: victim.clone(),
                }],
                move |_ctx, applied| {
                    Ok(if applied.deleted(victim) {
                        Outcome::Nothing
                    } else {
                        Outcome::Sequence(vec![recovery])
                    })
                },
            ))
        }),
    }),
};

/// `[All Turns][Once Per Turn]` would-leave: opponent may delete 1 of theirs; if they didn't, the
/// leave is prevented. The opponent's own-delete is the optional §15-7 processing condition.
fn when_would_leave(ctx: &Ctx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let opts = opp_own_targets(ctx, opp);
    // The opponent may delete 1 of their own (0-or-1); an empty pool ⇒ they can't ⇒ prevent.
    let chosen = if opts.is_empty() {
        Vec::new()
    } else {
        ctx.pick_from_iids_for_prompt(opp, opts, 0, 1, &OPP_DELETE_OR_STAYS)?
    };
    let Some(victim) = chosen.first().cloned() else {
        // "If this effect didn't delete, it doesn't leave." (declined / no candidate)
        return Ok(Outcome::replace(Replace::PreventLeave));
    };
    // The opponent chose one of theirs: step 1 deletes it; the continuation reads whether it was
    // ACTUALLY deleted (Q5135 — an effect-immune choice survives) — deleted ⇒ this Digimon leaves;
    // not deleted ⇒ it doesn't leave.
    Ok(Outcome::then_sequence(
        vec![Op::Delete {
            iid: victim.clone(),
        }],
        move |_ctx, applied| {
            Ok(if applied.deleted(victim) {
                Outcome::Nothing
            } else {
                Outcome::replace(Replace::PreventLeave)
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-052",
    name: "ルーチェモン：フォールダウンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Lucemon]: Cost 5 (name-exact, §2-3-1-2).
        DigivolveReq {
            cost: 5,
            name_exact: Some("ルーチェモン"),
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
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By trashing 1 card in your hand, your opponent may delete 1 of their Digimon or Tamers. If this effect didn't delete, ＜Recovery +1 ≪Deck≫＞.",
                "【進化時】【アタック時】自分の手札1枚を破棄することで、相手は自身のデジモン/テイマー1体を消滅できる。この効果で消滅しなかったなら、≪リカバリー+1《デッキ》≫。",
                "【進化時】【攻擊時】廢除我方手牌1張，對方可以消滅自身1隻數碼寶貝/馴獸師。若以此效果沒有消滅，《復活+1《卡組》》。",
                "【进化时】【攻击时】可丢弃我方的1张手牌，且对方可以消灭其1只数码宝贝/驯兽师。若通过此效果没有消灭，则《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, your opponent may delete 1 of their Digimon or Tamers. If this effect didn't delete, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、相手は自身のデジモン/テイマー1体を消滅できる。この効果で消滅しなかったなら、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，對方可以消滅自身1隻數碼寶貝/馴獸師。若以此效果沒有消滅，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，对方可以消灭其1只数码宝贝/驯兽师。若通过此效果没有消灭，则此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIG_OR_ATT_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIG_OR_ATT_STAGES,
            },
        ),
        // `When::WouldLeave` (subject-keyed, immediate-type → CAN prevent), NOT `When::WouldLeaveSelf`
        // (a run-ops-only observer whose `Outcome::Prevent` is ignored). This box PREVENTS the leave
        // ("if this effect didn't delete, it doesn't leave"), so it must ride the prevent poll
        // (`try_prevent_general_leave`) — the EX7-061/EX6-042 self-prevent-leave idiom, guarded by
        // `iid == self_iid` in the handler.
        Effect::new(
            When::WouldLeave,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| when_would_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer to force a self-delete for the [Main] deleter used in the would-leave test.
    static DELETER: CardDef = CardDef {
        number: "T-DELETER",
        name: "Deletetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 13;
        g.next_iid = 60;
        g
    }

    // [When Digivolving] else: trash 1 hand, opponent DECLINES ⇒ the activator ＜Recovery +1＞.
    #[test]
    fn when_dig_recovers_when_opp_declines() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LUCE"]));
        g.players[0].hand = vec!["EX10-052".into(), "T-SEC".into()]; // digivolve card + a hand card to trash
        // The normal digivolve draws 1 (§8-1-3) before the effect resolves, so the deck needs 2 cards:
        // one for that draw and one left for the ＜Recovery +1＞.
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // §15-7-4 activation gate
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash-cost hand card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])), // opp declines
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Digimon survives (declined)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the activator ＜Recovery +1＞'d their own security"
        );
    }

    // [When Digivolving]: opponent DELETES one of theirs ⇒ no ＜Recovery＞.
    #[test]
    fn when_dig_opponent_deletes_skips_recovery() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LUCE"]));
        g.players[0].hand = vec!["EX10-052".into(), "T-SEC".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // §15-7-4 activation gate
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash-cost hand card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp deleted their own"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no ＜Recovery＞ (the delete happened)"
        );
    }

    // box #1 [When Attacking] (real drive): declaring an attack pays the hand-trash cost; the
    // opponent DELETES one of theirs, so the "didn't delete" ＜Recovery +1＞ branch is skipped.
    #[test]
    fn when_attacking_real_opponent_deletes_skips_recovery() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base_game();
        let mut atk = inst(1, &["EX10-052"]);
        atk.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-SEC".into()]; // the §15-7 trash cost
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]), // §15-7-4 activation gate
                Answer::Indices(vec![0]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty() && c.players[0].trash.iter().any(|x| x == "T-SEC"),
            "the hand card was trashed as the cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent deleted their own Digimon"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the effect DID delete, so no ＜Recovery +1＞"
        );
    }

    // §15-7-4: the "by trashing 1 card in your hand" cost is offered as a labeled gate, and
    // declining it trashes nothing, asks the opponent nothing and recovers nothing.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base_game();
        let mut atk = inst(1, &["EX10-052"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-SEC".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_COST_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH_COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-SEC".to_string()],
            "declined — the hand card stayed"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "declined — no ＜Recovery +1＞"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined — the opponent was never asked to delete"
        );
    }

    // [All Turns] would-leave: an opponent effect deletes this Lucemon; the opponent declines to
    // delete one of theirs ⇒ the leave is prevented. REVERT-PROOF: if the opponent instead deletes,
    // Lucemon leaves.
    #[test]
    fn would_leave_prevented_when_opp_declines() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP, &DELETER]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3; // p1 (opponent of Lucemon's controller p0) acts
        g.players[1].battle.push(inst(2, &["T-DELETER"])); // deletes iid 1 (Lucemon)
        g.players[0].battle.push(inst(1, &["T-LUCE", "EX10-052"])); // Lucemon on p0's field
        g.players[1].battle.push(inst(10, &["T-OPP"])); // opponent's own delete candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])), // opp declines
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Lucemon did NOT leave (opponent declined to delete)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent's Digimon untouched"
        );
    }

    /// The Q5135 board piece: an opponent Digimon that "isn't affected by your opponent's effects".
    static IMMUNE_OPP: CardDef = CardDef {
        number: "T-IMMOPP",
        name: "Immuneoppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentAllEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    // Q5135: the opponent chooses their effect-immune Digimon for the would-leave box —
    // it is not deleted, "this effect didn't delete" is read from the applied report ⇒ Lucemon
    // does NOT leave.
    #[test]
    fn would_leave_prevented_when_opp_chooses_an_effect_immune_digimon() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &IMMUNE_OPP, &DELETER]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(2, &["T-DELETER"]));
        g.players[0].battle.push(inst(1, &["T-LUCE", "EX10-052"]));
        g.players[1].battle.push(inst(10, &["T-IMMOPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        let mut chose = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2, 10], "their Tamer and their immune Digimon");
                    chose = true;
                    e.answer_choice(Answer::Iids(vec![10])) // the opponent chooses their immune Digimon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(chose);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune Digimon was chosen but not deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "this effect didn't delete ⇒ Lucemon did NOT leave (Q5135)"
        );
    }

    // (Q5135's family) on box #1: the opponent chooses their effect-immune Digimon — it
    // survives, so the activator ＜Recovery +1＞s even though a card was chosen.
    #[test]
    fn when_attacking_recovers_when_opp_chooses_an_effect_immune_digimon() {
        let reg = Registry::new(vec![&CARD, &IMMUNE_OPP, &SEC]);
        let mut g = base_game();
        let mut atk = inst(1, &["EX10-052"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-SEC".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-IMMOPP"]));
        g.players[1].security = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]), // §15-7-4 activation gate
                Answer::Indices(vec![0]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "chosen but not deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "this effect didn't delete ⇒ ＜Recovery +1＞"
        );
    }

    // [All Turns] would-leave: the opponent deletes one of theirs ⇒ Lucemon leaves.
    #[test]
    fn would_leave_proceeds_when_opp_deletes() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP, &DELETER]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(2, &["T-DELETER"]));
        g.players[0].battle.push(inst(1, &["T-LUCE", "EX10-052"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // opp deletes theirs
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Lucemon left (opponent deleted theirs)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent deleted their own Digimon"
        );
    }
}
