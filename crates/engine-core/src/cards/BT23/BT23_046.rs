//! BT23-046 Rosemon（ロゼモン） — Digimon / Green / Lv.6 / DP 11000 / play 11 / Mega / Data / [Fairy]·[CS].
//! Digivolve: Green Lv.5: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   ＜Fortitude＞
//!   [On Play] [When Digivolving] By suspending 1 Digimon or Tamer, until your opponent's turn ends,
//!     1 of their Digimon or Tamers can't unsuspend.
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change
//!     the attack target to 1 of your suspended Digimon with [Vegetation], [Plant] or [Fairy] in any
//!     of its traits or the [CS] trait.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5311 — the "by suspending 1 Digimon or Tamer" cost may suspend EITHER side's Digimon or
//!   Tamer. Q5312 — the switch candidates are your suspended Digimon with [Vegetation]/[Plant]/
//!   [Fairy] in any trait OR with the [CS] trait.
//!
//! References: §16-27.

use crate::card_query::catalog::bt23_046 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_046::LOCK_PICK;
use crate::decision::prompt::catalog::bt23_046::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt23_046::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt23_046::SWITCH_GATE;
use crate::decision::prompt::catalog::bt23_046::SWITCH_PICK;

/// 「特徴に「植物型」/「妖精型」を含むか特徴に「CS」を持つ」 (Q5312).
fn veg_plant_fairy_or_cs(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
        || d.matches_trait(&query::TRAIT_CONTAINS_FAIRY)
        || d.matches_trait(&query::TRAIT_EXACT_CS)
}

/// `player`'s battle-area Digimon AND Tamers (Tamers have no `Filter` constructor — BT16-046 idiom).
fn digimon_or_tamers_of(ctx: &Ctx, player: Pid) -> Vec<Iid> {
    ctx.game
        .battle(player)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: "By suspending 1 Digimon or Tamer, until your opponent's turn
/// ends, 1 of their Digimon or Tamers can't unsuspend."
const SUSPEND_COST_THEN_LOCK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let p = ctx.controller;
            // Cost candidates: EITHER side's unsuspended Digimon/Tamers (Q5311), minus suspend-locked ones.
            let mut cost_cands = digimon_or_tamers_of(ctx, p);
            cost_cands.extend(digimon_or_tamers_of(ctx, 1 - p));
            let cost_cands: Vec<Iid> = cost_cands
                .into_iter()
                .filter(|iid| {
                    !is_suspended(ctx.game, iid) && !ctx.restricted(iid, Restriction::Suspend)
                })
                .collect();
            if cost_cands.is_empty() {
                return Vec::new(); // "by" — unpayable / declined
            }
            cost_cands
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;

        let mut ops: Vec<Op> = Vec::new();
        // "1 of their Digimon or Tamers can't unsuspend" — any opponent Digimon/Tamer (do-what-you-can).
        let lock_cands = digimon_or_tamers_of(ctx, 1 - p);
        if !lock_cands.is_empty()
            && let Some(target) = ctx
                .pick_from_iids_prompt(lock_cands, 1, 1, &LOCK_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Restrict {
                iid: target,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});

/// `[Opponent's Turn][Once Per Turn]`: when an opponent Digimon attacks, you may switch the attack
/// target to 1 of your suspended [Vegetation]/[Plant]/[Fairy]/[CS] Digimon (Q5312).
fn opponent_attacks_switch(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { target, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let current = match target {
        AttackTarget::Digimon(iid) => Some(iid.clone()),
        _ => None,
    };
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().suspended(true))
        .into_iter()
        .filter(|iid| Some(iid) != current.as_ref()) // switching to the current target is not a change
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| veg_plant_fairy_or_cs(&d))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SWITCH_GATE, |ctx| {
        let Some(new_target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(new_target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-046",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::CS],
    properties: &[Property::Fortitude],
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
                "[On Play] [When Digivolving] By suspending 1 Digimon or Tamer, until your opponent's turn ends, 1 of their Digimon or Tamers can't unsuspend.",
                "【登場時】【進化時】デジモン/テイマー1体をレストさせることで、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使1隻數碼寶貝/馴獸師休息，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】可将1只数码宝贝/驯兽师转换为休息状态，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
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
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to 1 of your suspended Digimon with [Vegetation], [Plant] or [Fairy] in any of its traits or the [CS] trait.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をレスト状態の、特徴に「植物型」/「妖精型」を含むか特徴に「CS」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為我方1隻休息狀態、含有「植物型」/「妖精型」特徵或擁有「CS」特徵的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只休息状态的，且特征中包含“植物型”/“妖精型”或拥有“CS”特征的数码宝贝。",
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
                stages: &SUSPEND_COST_THEN_LOCK_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SUSPEND_COST_THEN_LOCK_STAGES,
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_attacks_switch(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A suspended [Fairy] ally — the Q5312 switch candidate.
    static FAIRY: CardDef = CardDef {
        number: "T-FAIRY",
        name: "Fairymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    // A suspended NON-matching ally: must not be a switch candidate.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: suspend an OPPONENT's Digimon as the cost (Q5311) → lock an opponent Tamer's
    // unsuspend until their turn ends.
    #[test]
    fn on_play_suspends_either_side_and_locks_unsuspend() {
        let reg = Registry::new(vec![&CARD, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 15; // keep memory positive after the cost-11 play (a flip would unsuspend)
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-046".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(20, &["T-TAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut first_pick = true;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if first_pick {
                        // The cost pick offers the opponent's Digimon AND Tamer (Q5311).
                        assert!(options.contains(&10) && options.contains(&20));
                        first_pick = false;
                        e.answer_choice(Answer::Iids(vec![10])) // suspend the opponent's Digimon
                    } else {
                        e.answer_choice(Answer::Iids(vec![20])) // lock the opponent's Tamer
                    }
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended as the cost (Q5311)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opponent's Tamer carries the Unsuspend lock"
        );
    }

    // [When Digivolving]: the identical suspend-cost-then-lock body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_suspends_either_side_and_locks_unsuspend() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 16;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT23-046".into()];
        g.players[0].deck = vec!["T-FOE".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(20, &["T-TAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut first_pick = true;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    if first_pick {
                        first_pick = false;
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![20]))
                    }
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended as the cost"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opponent's Tamer carries the Unsuspend lock"
        );
    }

    // [Opponent's Turn][OPT]: an opponent Digimon attacks the player → switch the target to the
    // suspended [Fairy] (which fights and loses the battle); security stays untouched.
    #[test]
    fn switches_opponent_attack_to_suspended_fairy() {
        let reg = Registry::new(vec![&CARD, &FOE, &FAIRY, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // p0-view axis: p1 acts
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-046"], false));
        g.players[0].battle.push(inst(2, &["T-FAIRY"], true)); // suspended [Fairy]
        g.players[0].battle.push(inst(3, &["T-PLAIN"], true)); // suspended, wrong traits
        g.players[0].security = vec![SecCard::down("T-FOE".into())];
        g.players[1].battle.push(inst(9, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2), "the suspended [Fairy] is a candidate");
                    assert!(
                        !options.contains(&3),
                        "wrong-trait allies are excluded (Q5312)"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the switched-to Fairy fought the 5000-DP attacker and was deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the attack no longer hits the player — security untouched"
        );
    }
}
