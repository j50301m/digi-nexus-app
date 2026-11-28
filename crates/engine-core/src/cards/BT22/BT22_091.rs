//! BT22-091 Arata Sanada（真田アラタ） — Tamer / Black / play cost 4 / [CS] / SR.
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Opponent's Turn] When one of your opponent's Digimon attacks, by suspending this Tamer, change the
//!     attack target to 1 of your Digimon with the [Unidentified] or [CS] trait.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, if this Digimon is
//!     [Eater Adam], you may change the attack target to 1 of your [Unidentified] or [CS] trait Digimon.
//! [Security] (embedded in the [Effect] box above — see effect[0])
//! Q&A: (no official Q&A)
//!
//! References: §15-7-2, §15-7-5.

use crate::card_query::catalog::bt22_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_091::INH_SWITCH_GATE;
use crate::decision::prompt::catalog::bt22_091::SWITCH_GATE;
use crate::decision::prompt::catalog::bt22_091::SWITCH_PICK;

/// A [Unidentified]- or [CS]-trait field Digimon (the switch target).
fn unidentified_or_cs(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::bt22_091::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt22_091::TRAIT_EXACT_2.matches(&d))
}

/// The controller's [Unidentified]/[CS] field Digimon (the candidate switch targets).
fn switch_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| unidentified_or_cs(&d))
        })
        .collect()
}

/// `[Start of Your Turn]`: if memory ≤2, set it to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[Opponent's Turn]` (`When::WhenOpponentAttacks`): by suspending this Tamer, switch the attack target
/// to 1 of your [Unidentified]/[CS] Digimon.
const ON_OPPONENT_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() == ctx.controller {
            return false; // [Opponent's Turn]
        }
        let Event::Attacking { .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending this Tamer" cost needs an unsuspended, un-locked Tamer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether you field a [Unidentified]/[CS] Digimon to take the hit is the benefit's
        // business — it is read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SWITCH_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the new target is read, and chosen, on the post-cost board.
            let cands = switch_targets(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(iid) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                target: AttackTarget::Digimon(iid),
            }]))
        }),
    }),
};

/// inherited `[Opponent's Turn][OPT]`: if the carrying Digimon is [Eater Adam], you may switch the
/// attack target to 1 of your [Unidentified]/[CS] Digimon (no suspend cost).
fn inherited_switch(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon is [Eater Adam]" — the carrier's effective name.
    if !ctx.matches_name(&me, &query::NAME_EXACT_1) {
        return Ok(Outcome::Nothing);
    }
    let cands = switch_targets(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&INH_SWITCH_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(iid),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-091",
    name: "真田アラタ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When one of your opponent's Digimon attacks, by suspending this Tamer, change the attack target to 1 of your Digimon with the [Unidentified] or [CS] trait.",
                "【相手のターン】相手のデジモンがアタックしたとき、このテイマーをレストさせることで、アタックの対象を特徴に「種族不明」/「CS」を持つ自分のデジモン1体に変更する。",
                "【對方回合】對方的數碼寶貝攻擊時，使此馴獸師休息，並將攻擊對象變更為我方1隻擁有「種族不明」/「CS」特徵的數碼寶貝 。",
                "【对方的回合】当对方的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将攻击对象变更为我方1只拥有“种族不明”/“CS”特征的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, if this Digimon is [Eater Adam], you may change the attack target to 1 of your [Unidentified] or [CS] trait Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、このデジモンが「イーター・アダム」なら、アタックの対象を特徴に「種族不明」/「CS」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，若此數碼寶貝是「侵蝕者・亞當」，可將攻擊對象變更為我方1隻擁有「種族不明」/「CS」特徵的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，若此数码宝贝为“侵食者亚当”，则可以将攻击对象变更为我方1只拥有“种族不明”/“CS”特征的数码宝贝。",
            ),
        },
    ],
    effects: &[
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
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPPONENT_ATTACKS_STAGES,
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_switch(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A Digimon carrying Arata as its inherited box, named [Eater Adam].
    static EATER_ADAM: CardDef = CardDef {
        number: "T-EA",
        name: "イーター・アダム",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Opponent's Turn]: opponent attacks the player → suspend Arata, switch the attack onto a [CS] Digimon.
    #[test]
    fn switches_attack_to_cs_digimon() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-091"], false)); // Arata, unsuspended
        let mut cs = inst(2, &["T-CSD"], false);
        cs.entered_turn = 0;
        g.players[0].battle.push(cs);
        let mut atk = inst(10, &["T-ATK"], false);
        atk.entered_turn = 1;
        g.players[1].battle.push(atk);
        // p0 is the DEFENDER; give p0 security so "no security check" is observable (redirect keeps it).
        g.players[0].security = vec!["T-CSD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut switched = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    switched = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(switched, "the switch-target pick offered the [CS] Digimon");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Arata suspended as the cost"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no security check (attack redirected to a Digimon)"
        );
    }

    // §15-7-5: with no [Unidentified]/[CS] Digimon to redirect onto, the suspend is still offered —
    // suspending this Tamer is itself worth doing.
    #[test]
    fn the_switch_gate_is_offered_with_no_redirect_target() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-091"], false)); // the Tamer, and no Digimon at all
        let mut atk = inst(10, &["T-ATK"], false);
        atk.entered_turn = 1;
        g.players[1].battle.push(atk);
        g.players[0].security = vec!["T-CSD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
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
                    == Some(&SWITCH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SWITCH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the gate was offered with nothing to redirect onto"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Arata suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // inherited [Eater Adam]: when opponent attacks, an [Eater Adam] carrier may switch the target.
    #[test]
    fn inherited_eater_adam_switches() {
        let reg = Registry::new(vec![&CARD, &EATER_ADAM, &CS_DIGI, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        // Eater Adam over an Arata inherited box (susp so it isn't itself the redirect target concern).
        let mut ea = inst(1, &["BT22-091", "T-EA"], false);
        ea.entered_turn = 0;
        g.players[0].battle.push(ea);
        let mut atk = inst(10, &["T-ATK"], false);
        atk.entered_turn = 1;
        g.players[1].battle.push(atk);
        // p0 is the DEFENDER; give p0 security so "no security check" is observable (redirect keeps it).
        g.players[0].security = vec!["T-CSD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut switched = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    switched = true;
                    e.answer_choice(Answer::Iids(vec![1])) // Eater Adam ([Unidentified]) is itself a valid target
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            switched,
            "the inherited [Eater Adam] box offered the switch"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no security check (attack redirected)"
        );
    }

    // [Security] (effect index 0): a checked Arata is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false)); // attacker
        g.players[0].security = vec!["BT22-091".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-091".to_string()]),
            "Arata entered the field as a Tamer from security"
        );
    }

    // [Start of Your Turn] (effect index 1) with low memory: set to 3.
    #[test]
    fn start_of_turn_sets_memory_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-091"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3);
    }
}
