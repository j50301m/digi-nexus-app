//! BT21-045 ShineGreymon（シャイングレイモン） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Light Dragon]·[Hero].
//! Digivolve: Yellow·Red Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5 w/[RizeGreymon]
//!   in name or w/[Hero] trait: Cost 3.
//! [Effect]
//!   ＜Raid＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may delete 1 of your opponent's Digimon
//!     with 9000 DP or less.
//!   [When Attacking] [Once Per Turn] By suspending 1 of your yellow or red Tamers, this Digimon gains
//!     ＜Security A. +1＞ and +3000 DP for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_045::DELETE_GATE;
use crate::decision::prompt::catalog::bt21_045::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_045::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_045::SUSPEND_PICK;

/// `[When Digivolving]`/`[When Attacking][OPT]`: you may delete 1 opponent Digimon with ≤9000 DP.
fn delete_le_9000(ctx: &ActivationCtx) -> RunResult {
    let cap = CardNumber::new(9000_i32).plus(ctx.dp_deletion_cap_bonus());
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_dp(cap));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(cap),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The controller's battle-area face-up yellow/red Tamers that can be suspended (unsuspended +
/// not `Restriction::Suspend`-locked).
fn suspendable_yr_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| !i.suspended())
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Yellow) || d.has_color(Color::Red))
            })
        })
        .filter(|i| !ctx.restricted(&i.iid(), Restriction::Suspend))
        .map(|i| i.iid())
        .collect()
}

/// `[When Attacking][OPT]`: by suspending 1 yellow/red Tamer, this Digimon gains ＜Security A. +1＞ and
/// +3000 DP for the turn.
const SUSPEND_TAMER_BUFF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let tamers = suspendable_yr_tamers(ctx);
            // §15-7-2 fail-closed: no suspendable yellow/red Tamer → no benefit; gate offered only when payable.
            if tamers.is_empty() {
                return Vec::new();
            }
            tamers
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            },
            Op::ModifyDp {
                iid: me,
                delta: 3000,
                duration: Duration::ThisTurn,
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT21-045",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Yellow/Red Lv.5 cost 4 = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[RizeGreymon] in name: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ライズグレイモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Hero] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON, crate::TypeTrait::HERO],
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may delete 1 of your opponent's Digimon with 9000 DP or less.",
                "【進化時】【アタック時】[ターンに1回]DP9000以下の相手のデジモン1体を消滅できる。",
                "【進化時】【攻擊時】［每回合1次］可以消滅對方1隻DP值9000以下的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]可以消灭对方1只DP不高于9000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By suspending 1 of your yellow or red Tamers, this Digimon gains ＜Security A. +1＞ and +3000 DP for the turn.",
                "【アタック時】[ターンに1回]黄/赤の自分のテイマー1体をレストさせることで、ターン終了まで、このデジモンは≪Sアタック+1≫を得て、DP+3000。",
                "【攻擊時】［每回合1次］使我方1隻黃色/紅色馴獸師休息，在回合結束前，此數碼寶貝獲得《S攻擊+1》、DP值+3000。",
                "【攻击时】[每回合1次]可将我方的1张黄色/红色驯兽师转换为休息状态，直到回合结束为止，此数码宝贝获得《安防攻击+1》效果，且DP+3000。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_le_9000(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::staged(
                When::WhenAttacking,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    stages: &SUSPEND_TAMER_BUFF_STAGES,
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 source for the digivolve. YELLOW only (no [Hero]) so it matches ONLY the Yellow Lv.5 cost-4
    // line (a [Hero] source would also hit the colourless Hero Lv.5 cost-3 line → two distinct costs →
    // a ChooseMode prompt this test doesn't drive).
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_9K: CardDef = CardDef {
        number: "T-9K",
        name: "Nine",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_10K: CardDef = CardDef {
        number: "T-10K",
        name: "Ten",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static YR_TAMER: CardDef = CardDef {
        number: "T-YRT",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: opt-in delete of a ≤9000 opponent (the 9000, not the 10000).
    #[test]
    fn when_digivolving_deletes_le_9000() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_9K, &OPP_10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // Lv.5 [Hero] source
        g.players[0].hand = vec!["BT21-045".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-9K"], false)); // 9000 → deletable
        g.players[1].battle.push(inst(11, &["T-10K"], false)); // 10000 → not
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤9000 offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 10000 survives"
        );
    }

    // [When Attacking] box A (effect[1]): opt-in delete of a ≤9000 opponent, driven via an actual
    // attack (separate effect slot from [When Digivolving]'s identical body).
    #[test]
    fn when_attacking_deletes_le_9000() {
        let reg = Registry::new(vec![&CARD, &OPP_9K, &OPP_10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        let mut shine = inst(1, &["BT21-045"], false);
        shine.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(shine);
        g.players[1].battle.push(inst(10, &["T-9K"], false)); // 9000 → deletable
        g.players[1].battle.push(inst(11, &["T-10K"], true)); // 10000 → not; also the attack target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤9000 offered for box A's delete"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000 was deleted on attack"
        );
    }

    // [When Attacking] box B: by suspending a yellow/red Tamer, ShineGreymon gains ＜Sec A.+1＞ + +3000.
    // Attack the player with NO opponent Digimon (box A's delete finds no target → no gate; ＜Raid＞ has
    // no unsuspended opponent to re-target) so the ONLY decision is box B's suspend gate + Tamer pick.
    #[test]
    fn when_attacking_suspend_tamer_buffs_self() {
        let reg = Registry::new(vec![&CARD, &YR_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        let mut shine = inst(1, &["BT21-045"], false);
        shine.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(shine);
        g.players[0].battle.push(inst(2, &["T-YRT"], false)); // a yellow/red Tamer to suspend
        g.players[1].security = vec!["T-YRT".into()]; // 1 security card (a Tamer → trashed, no battle)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // box B suspend gate
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    // the Tamer (iid 2)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.suspended,
            "the yellow/red Tamer was suspended (the §15-7 cost paid)"
        );
    }

    // Regression: "1 of your yellow or red Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) can pay the cost. (The
    // printed read answered "blue": unpayable, no gate.)
    #[test]
    fn a_tamer_that_is_red_only_by_effect_can_pay_the_suspend_cost() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &YR_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        let mut shine = inst(1, &["BT21-045"], false);
        shine.entered_turn = 1;
        g.players[0].battle.push(shine);
        let mut tamer = inst(2, &["T-BT"], false); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].security = vec!["T-YRT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("Tamer")
                .suspended,
            "the Tamer is red NOW ⇒ it paid the §15-7 cost"
        );
    }
}
