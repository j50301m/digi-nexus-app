//! BT22-083 Yuuko Kamishiro（神代悠子） — Tamer / Red·Black / play cost 4 / [CS].
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When attack targets change, by suspending this Tamer, for the turn, your opponent's
//!     Digimon's effects don't affect 1 of your Digimon with [Greymon] in its name or the [CS] trait
//!     and it gets +3000 DP.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When attack targets change, if this Digimon is [Eater Eve], 1 of
//!     your Digimon gets +3000 DP for the turn.
//! [Security] (the [Security] box above)
//!
//! References: Q4950, Q4950-Q4955, §15-1-3, §15-7.

use crate::card_query::catalog::bt22_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_083::INH_PICK;
use crate::decision::prompt::catalog::bt22_083::PROTECT_GATE;
use crate::decision::prompt::catalog::bt22_083::PROTECT_PICK;

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// A friendly Digimon "with [Greymon] in its name or the [CS] trait" (instance-aware name read).
fn greymon_or_cs(ctx: &Ctx, iid: Iid) -> bool {
    ctx.matches_name(&iid, &query::NAME_CONTAINS_GREYMON)
        || top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| crate::card_query::catalog::bt22_083::TRAIT_EXACT_1.matches(&d))
}

/// The controller's Digimon with [Greymon] in the name or the [CS] trait.
fn greymon_or_cs_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| greymon_or_cs(ctx, iid.clone()))
        .collect()
}

/// `[All Turns]` (`When::TargetSwitched`): by suspending this Tamer, protect + buff 1 friendly
/// [Greymon]/[CS] Digimon for the turn.
const ON_TARGET_SWITCHED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::TargetSwitched { .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4 "by suspending this Tamer" (optional; fail-closed when suspended / restricted).
        // §15-7-5: whether you field a [Greymon]/[CS] Digimon to protect is the benefit's business and
        // is read in the continuation.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PROTECT_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let cands = greymon_or_cs_targets(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &PROTECT_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::GrantImmunity {
                    targets: vec![target.clone()],
                    immunity: Immunity::OpponentDigimonEffects,
                    duration: Duration::ThisTurn,
                },
                Op::ModifyDp {
                    iid: target,
                    delta: 3000,
                    duration: Duration::ThisTurn,
                },
            ]))
        }),
    }),
};

/// Inherited `[All Turns][OPT]` (`When::TargetSwitched`): if the carrier is [Eater Eve], 1 of your
/// Digimon gets +3000 DP for the turn.
fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.matches_name(&host, &query::NAME_EXACT_2) {
        return Ok(Outcome::Nothing); // "if this Digimon is [Eater Eve]"
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &INH_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-083",
    name: "神代悠子",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When attack targets change, by suspending this Tamer, for the turn, your opponent's Digimon's effects don't affect 1 of your Digimon with [Greymon] in its name or the [CS] trait and it gets +3000 DP.",
                "【お互いのターン】アタックの対象が変更されたとき、このテイマーをレストさせることで、ターン終了まで、名称に「グレイモン」を含むか特徴に「CS」を持つ自分のデジモン1体は相手のデジモンの効果を受けず、DP+3000。",
                "【雙方回合】攻擊對象變更時，使此馴獸師休息，在回合結束前，我方1隻名稱包含「暴龍獸」或擁有「CS」特徵的數碼寶貝不受對方數碼寶貝的效果影響、DP值+3000。",
                "【双方的回合】当攻击对象被变更时，可将此驯兽师转换为休息状态，直到回合结束为止，我方1只名称中包含“暴龙兽”或拥有“CS”特征的数码宝贝不受到对方数码宝贝的效果影响，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, if this Digimon is [Eater Eve], 1 of your Digimon gets +3000 DP for the turn.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、このデジモンが「イーター・イヴ」なら、ターン終了まで、自分のデジモン1体をDP+3000。",
                "【雙方回合】［每回合1次］攻擊對象變更時，若此數碼寶貝是「侵蝕者・夏娃」，在回合結束前，我方1隻數碼寶貝的DP值+3000。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，若此数码宝贝为“侵食者夏娃”，则直到回合结束为止，我方1只数码宝贝的DP+3000。",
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
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::TargetSwitched,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_TARGET_SWITCHED_STAGES,
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_target_switched(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GRY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [All Turns] on target switch: suspend the Tamer → a Greymon gets +3000 DP + opponent-effect immunity.
    #[test]
    fn target_switch_protects_and_buffs_greymon() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &ATTACKER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-083"], false)); // Yuuko (unsuspended)
        g.players[0].battle.push(inst(2, &["T-GRY"], false)); // a Greymon (the protect target)
        g.players[0].battle.push(inst(3, &["T-ATK"], false)); // a friendly attacker to be blocked
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // the blocker
        let dp_before = crate::effective_dp(&g, &reg, 2);
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 3,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // block → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            dp_before + 3000,
            "Greymon got +3000 DP"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // §15-7-5: with no [Greymon]/[CS] Digimon to protect, the suspend is still offered — suspending
    // this Tamer is itself worth doing (it is what other cards read).
    #[test]
    fn the_protect_gate_is_offered_with_no_greymon_or_cs() {
        // A friendly attacker with neither [Greymon] in its name nor the [CS] trait.
        let reg = Registry::new(vec![&CARD, &ATTACKER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-083"], false));
        g.players[0].battle.push(inst(3, &["T-ATK"], false));
        g.players[1].battle.push(inst(10, &["T-BLK"], false));
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 3,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // block → target switch
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PROTECT_GATE)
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
                        == Some(&PROTECT_GATE)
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
        assert!(saw_gate, "the gate was offered with nothing to protect");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — the Tamer suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security] (effect index 0): a checked Yuuko is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false)); // attacker
        g.players[0].security = vec!["BT22-083".into()];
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
                .any(|i| i.stack() == vec!["BT22-083".to_string()]),
            "Yuuko entered the field as a Tamer from security"
        );
    }

    // [Start of Your Main Phase] (effect index 1): the opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main triggers [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-083"], false));
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory (opponent has a Digimon)");
    }

    // Inherited [All Turns][OPT] `TargetSwitched` (effect index 3): with Yuuko named [Eater Eve]
    // and buried, a friendly Digimon gets +3000 DP for the turn.
    #[test]
    fn inherited_target_switch_buffs_when_eater_eve() {
        static EATER_EVE_HOST: CardDef = CardDef {
            number: "T-EEV",
            name: "イーター・イヴ",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EATER_EVE_HOST, &GREYMON, &ATTACKER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        // Yuuko buried under an [Eater Eve]-named Tamer top — its inherited box reads the TOP's name.
        g.players[0]
            .battle
            .push(inst(1, &["BT22-083", "T-EEV"], false));
        g.players[0].battle.push(inst(2, &["T-GRY"], false)); // the +3000 target
        g.players[0].battle.push(inst(3, &["T-ATK"], false)); // a friendly attacker to be blocked
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // the blocker
        let dp_before = crate::effective_dp(&g, &reg, 2);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            dp_before + 3000,
            "the Greymon got +3000 DP for the turn"
        );
    }
}
