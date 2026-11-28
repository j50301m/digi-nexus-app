//! BT17-037 RizeGreymon（ライズグレイモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / digivolve Yellow 3 from Lv.4
//!   / Ultimate / Vaccine / [Cyborg].
//! Effect: [Your Turn] While you have a suspended Tamer, this Digimon gets +3000 DP and gains
//!           ＜Piercing＞.
//!         [When Digivolving] [When Attacking] By suspending 1 of your yellow Tamers, 1 of your
//!           opponent's Digimon gets -3000 DP for the turn.
//! Inherited: [All Turns] [Once Per Turn] When one of your yellow or red Tamers is deleted, place 1
//!           [Marcus Damon] from your trash on top of your security stack.
//! Security: (none)
//! Q&A: Q2786 — "would leave" definition (not directly used here — wording reference only).
//!   Q2787 — when a red/yellow [Marcus Damon] is itself deleted, you MAY place THAT just-deleted
//!   [Marcus Damon] from the trash onto your security (it is in the trash by the time the trigger
//!   resolves).

use crate::card_query::catalog::bt17_037 as query;
use crate::cards::card_bt17_029::unsuspended_yellow_tamers;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_037::COST_GATE;

use crate::decision::prompt::catalog::bt17_037::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt17_037::PLACE_SEC_PICK;
use crate::decision::prompt::catalog::bt17_037::SUSPEND_TAMER;

/// `[Your Turn]` persistent: +3000 DP + ＜Piercing＞ while the CONTROLLER has a suspended Tamer.
fn suspended_tamer_buff_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        i.suspended()
            && top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
    })
}

// [When Digivolving][When Attacking]: by suspending 1 yellow Tamer, 1 opp Digimon gets -3000 DP.
const SUSPEND_THEN_DEBUFF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let cands = unsuspended_yellow_tamers(ctx);
            if cands.is_empty() {
                return Vec::new(); // §15-7-2 cost unpayable ⇒ no benefit
            }
            cands
        },
        prompt: &SUSPEND_TAMER,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let mut ops: Vec<Op> = Vec::new();
        // The benefit: 1 opponent Digimon gets -3000 DP this turn (none → cost still paid, no debuff).
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
        {
            ops.push(Op::ModifyDp {
                iid: target,
                delta: -3000,
                duration: Duration::ThisTurn,
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});

// Inherited [All Turns][OPT]: when one of your red/yellow Tamers is deleted, place 1 [Marcus
// Damon] from your trash on the security top (BT13-015 shape; Q2787 — the just-deleted Marcus
// counts).
fn on_red_yellow_tamer_deleted(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.as_ref().is_some_and(|f| {
                f.is_tamer && (f.colors.contains(&Color::Red) || f.colors.contains(&Color::Yellow))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let marcus: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if marcus.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = marcus
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &PLACE_SEC_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&index) = marcus.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: true,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-037",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By suspending 1 of your yellow Tamers, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【進化時】【アタック時】黄の自分のテイマー1体をレストさせることで、ターン終了まで、相手のデジモン1体をDP-3000。",
                "【進化時】【攻擊時】使我方1隻黃色馴獸師休息，在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【进化时】【攻击时】可将我方的1张黄色驯兽师转换为休息状态，直到回合结束为止，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your yellow or red Tamers is deleted, place 1 [Marcus Damon] from your trash on top of your security stack.",
                "【お互いのターン】[ターンに1回]黄/赤の自分のテイマーが消滅したとき、自分のトラッシュから、「大門大」1枚を自分のセキュリティの上に置く。",
                "【雙方回合】［每回合1次］我方黃色/紅色馴獸師消滅時，從我方廢卡區中，將1張「大門大」放置在我方安全區上面。",
                "【双方的回合】[每回合1次]当我方的黄色/红色驯兽师被消灭时，从我方的废弃区中，将1张“大门大”置于我方的安防区最上方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SUSPEND_THEN_DEBUFF_STAGES,
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_red_yellow_tamer_deleted(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: suspended_tamer_buff_condition,
            grants: &[Modifier::Dp(3000), Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YT: CardDef = CardDef {
        number: "T-YT",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn] persistent: a suspended Tamer in play gives +3000 DP and ＜Piercing＞.
    #[test]
    fn suspended_tamer_grants_dp_and_piercing() {
        let reg = Registry::new(vec![&CARD, &YT]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-037"], false));
        g.players[0].battle.push(inst(2, &["T-YT"], true)); // a SUSPENDED Tamer
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000 + 3000,
            "+3000 with a suspended Tamer"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "gained ＜Piercing＞"
        );
        // With the Tamer UNSUSPENDED the buff is gone.
        g.players[0].battle[1].suspended = false;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "no buff without a suspended Tamer"
        );
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    // [When Attacking]: suspend a yellow Tamer → 1 opp Digimon gets -3000 this turn.
    #[test]
    fn when_attacking_suspends_tamer_debuffs_opp() {
        let reg = Registry::new(vec![&CARD, &YT, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-037"], false));
        g.players[0].battle.push(inst(2, &["T-YT"], false)); // unsuspended yellow Tamer
        g.players[1].battle.push(inst(9, &["T-OPP"], true)); // suspended 8000 to attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the suspend-cost pick (your Tamer)
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])), // debuff target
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
                .expect("tamer")
                .suspended,
            "yellow Tamer suspended as cost"
        );
        // The -3000 made the 8000 a 5000 — the 7000 attacker wins, opp Digimon trashed.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "opp Digimon was debuffed then lost"
        );
    }

    // Inherited [All Turns][OPT]: deleting your yellow/red Tamer places a [Marcus Damon] from
    // trash to the security top (Q2787 — the just-deleted Marcus counts).
    #[test]
    fn tamer_deleted_places_marcus_to_security() {
        // A test-only Option that deletes a chosen field Tamer.
        fn delete_first_tamer(ctx: &Ctx) -> RunResult {
            let p = ctx.controller;
            let iid = ctx.game.battle(p).find_map(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .filter(|d| d.is_tamer())
                    .map(|_| i.iid())
            });
            Ok(match iid {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }]),
                None => crate::OutcomeData::Nothing,
            })
        }
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killer",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_first_tamer(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS, &KILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // RizeGreymon buried under a Digimon top → its INHERITED [All Turns] reactor is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT17-037", "T-OPP"], false));
        g.players[0].battle.push(inst(2, &["T-MARC"], false)); // the yellow/red Tamer to delete
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].trash = vec!["T-MARC".into()]; // a [Marcus Damon] in the trash to place
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-MARC"),
            "a [Marcus Damon] placed on the security top"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "security grew by 1"
        );
    }
}
