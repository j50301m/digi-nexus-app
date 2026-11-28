//! BT16-081 MaloMyotismon（ベリアルヴァンデモン） — Digimon / Purple / Lv.6 / DP 13000 / play 13 / Mega / Virus / [Demon Lord].
//! Digivolve: Purple Lv.5: Cost 5.
//! Effect: [When Digivolving] [When Attacking] By deleting 1 of your Digimon or Tamers, delete 1 of
//!           your opponent's unsuspended Digimon. If this effect didn't delete an opponent's Digimon,
//!           delete 1 of their Tamers.
//!         [All Turns] [Once Per Turn] When an effect deletes one of your other Digimon or Tamers,
//!           trash the top card of your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7, §15-7-2, §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_081::COST_GATE;
use crate::decision::prompt::catalog::bt16_081::COST_PICK;
use crate::decision::prompt::catalog::bt16_081::DELETE_DIGIMON;
use crate::decision::prompt::catalog::bt16_081::DELETE_TAMER;

/// The controller's own field Digimon-or-Tamer instances (the §15-7 self-delete cost candidates).
fn own_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// The opponent's Tamer instances.
fn opponent_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
            .map(|i| i.iid())
            .collect()
    }
}

const DELETE_COST_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // §15-7-4: paying "by deleting 1 of your Digimon or Tamers" is the player's choice, so the gate
            // is the run's first question. §15-7-5: what the opponent has on the other side belongs to the
            // benefit and is read in the continuation.
            let cost_cands = own_digimon_or_tamer(ctx);
            if cost_cands.is_empty() {
                return Vec::new(); // can't pay the "by deleting 1 of yours" cost / declined
            }
            cost_cands
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "delete 1 of your opponent's unsuspended Digimon" — re-read on the post-cost board.
        let unsusp = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
        let target = match unsusp.is_empty() {
            true => None,
            false => ctx
                .pick_from_iids_prompt(unsusp, 1, 1, &DELETE_DIGIMON)?
                .first()
                .cloned(),
        };
        // "If this effect didn't delete an opponent's Digimon, delete 1 of their Tamers."
        delete_or_else(ctx, target, |ctx| {
            let tamers = opponent_tamers(ctx);
            if tamers.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(
                match ctx
                    .pick_from_iids_prompt(tamers, 1, 1, &DELETE_TAMER)?
                    .first()
                {
                    Some(iid) => Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }]),
                    None => Outcome::Nothing,
                },
            )
        })
    }),
});

/// effect[2] `[All Turns][OPT]` `When::OnAnyDeletion`: an EFFECT deleted one of YOUR OTHER Digimon/
/// Tamers → trash the top card of the OPPONENT's security stack.
fn on_own_other_deleted(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.cause.is_effect()
            && m.facts.as_ref().is_some_and(|f| f.is_digimon || f.is_tamer)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-081",
    name: "ベリアルヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON_LORD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By deleting 1 of your Digimon or Tamers, delete 1 of your opponent's unsuspended Digimon. If this effect didn't delete an opponent's Digimon, delete 1 of their Tamers.",
                "【進化時】【アタック時】自分のデジモン/テイマー1体を消滅させることで、アクティブ状態の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったなら、相手のテイマー1体を消滅させる。",
                "【進化時】【攻擊時】消滅我方1隻數碼寶貝/馴獸師，並消滅對方1隻活動狀態的數碼寶貝。若以此效果沒有消滅對方的數碼寶貝，消滅對方1隻馴獸師。",
                "【进化时】【攻击时】可消灭我方的1只数码宝贝/驯兽师，并消灭对方1只活跃状态的数码宝贝。若通过此效果没有消灭对方的数码宝贝，则消灭对方的1张驯兽师。",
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
                "[All Turns] [Once Per Turn] When an effect deletes one of your other Digimon or Tamers, trash the top card of your opponent's security stack.",
                "【お互いのターン】[ターンに1回]効果で他の自分のデジモン/テイマーが消滅したとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方其他的數碼寶貝/馴獸師因效果消滅時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝/驯兽师因效果被消灭时，丢弃对方安防区最上方的1张卡牌。",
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
                stages: &DELETE_COST_THEN_DELETE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_COST_THEN_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_own_other_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: delete own Digimon (cost) → delete opp unsuspended Digimon. The self-delete
    // also fires the [All Turns] box (trash opp sec top).
    #[test]
    fn cost_deletes_own_then_opp_digimon_and_trashes_sec() {
        let reg = Registry::new(vec![&CARD, &SRC5, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // the digivolve source (becomes MaloMyotismon top)
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // own Digimon = cost fodder
        g.players[0].hand = vec!["BT16-081".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended opp Digimon
        g.players[1].security = vec!["T-FOE".into()]; // sec to trash via [All Turns]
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    // cost pick offers own iid 2; opp delete offers opp iid 10.
                    let pick = if options.contains(&2) { 2 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Digimon deleted (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp unsuspended Digimon deleted"
        );
        assert!(
            c.players[1].security.is_empty(),
            "[All Turns] trashed opp sec top on the own-delete"
        );
    }

    // §15-7-5: an opponent with neither an unsuspended Digimon nor a Tamer is the benefit being
    // empty — the cost's gate is still offered, the sacrifice really happens, and no "processing
    // condition unmet" is reported.
    #[test]
    fn the_cost_gate_is_offered_with_no_opponent_target() {
        let reg = Registry::new(vec![&CARD, &SRC5, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // the cost fodder
        g.players[0].hand = vec!["BT16-081".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // SUSPENDED — not a target, and no Tamer
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the fodder, not MaloMyotismon itself
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the cost gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was really paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended opponent Digimon was never a target"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4: declining the gate deletes nothing on either side.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC5, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false));
        g.players[0].hand = vec!["BT16-081".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        // Without the gate the first question would be the cost PICK, which a `Bool` cannot answer —
        // the run would never settle. Settling is what proves the gate is what was declined.
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost fodder survived"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's Digimon survived"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no self-delete, so the [All Turns] box never fired"
        );
    }

    // Fallback: no unsuspended opp Digimon (only a Tamer) → delete the opp Tamer instead.
    #[test]
    fn deletes_opp_tamer_when_no_unsuspended_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC5, &MINE, &OPP_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false));
        g.players[0].hand = vec!["BT16-081".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // SUSPENDED opp Digimon — not a target
        g.players[1].battle.push(inst(11, &["T-OT"], false)); // opp Tamer — the fallback target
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) { 2 } else { 11 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Digimon deleted (cost)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "suspended opp Digimon untouched"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Tamer deleted (fallback)"
        );
    }

    // (Q1814's family): the only unsuspended opponent Digimon can't be deleted by effects.
    // It is still the mandatory pick, survives, and "this effect didn't delete an opponent's
    // Digimon" is read from the applied report ⇒ the Tamer fallback fires.
    #[test]
    fn prevented_digimon_deletion_falls_back_to_the_tamer() {
        static IMMUNE_FOE: CardDef = CardDef {
            number: "T-IMF",
            name: "Immunefoemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
        let reg = Registry::new(vec![&CARD, &SRC5, &MINE, &IMMUNE_FOE, &OPP_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // the cost
        g.players[0].hand = vec!["BT16-081".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-IMF"], false)); // unsuspended but delete-immune
        g.players[1].battle.push(inst(11, &["T-OT"], false)); // the Tamer fallback target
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) {
                        2
                    } else if options.contains(&10) {
                        10
                    } else {
                        11
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Digimon deleted (cost)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune Digimon survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "nothing was deleted among their Digimon ⇒ the Tamer is deleted"
        );
    }

    // box1 [When Attacking]: attacking with MaloMyotismon also pays the self-delete and deletes an
    // opp unsuspended Digimon.
    #[test]
    fn when_attacking_cost_deletes_own_then_opp_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-081"], false)); // unsuspended attacker
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // own Digimon = cost fodder
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended opp Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) { 2 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Digimon deleted (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp unsuspended Digimon deleted"
        );
    }
}
