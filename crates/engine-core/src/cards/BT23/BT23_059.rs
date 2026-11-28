//! BT23-059 Justimon: Blitz Arm（ジャスティモン：ブリッツアーム） — Digimon / Black / Lv.6 / DP 11000 / play 11 / Mega / Vaccine /
//!   [Cyborg]/[Hudie]/[CS].
//! Digivolve: Black Lv.5: Cost 3. [Special Digivolution Condition] [Digivolve]
//!   [Justimon: Accel Arm]/[Justimon: Critical Arm]: Cost 1. [Digivolve] Lv.5 w/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 Option card in
//!     the battle area, delete 1 of your opponent's Digimon with the lowest play cost.
//!   [All Turns] [Once Per Turn] When Option cards in the battle area are trashed, this Digimon
//!     unsuspends. Then, your opponent's Digimon's effects don't affect this Digimon for the turn.
//! [Security] (none)
//!
//! References: Q5323, Q5324-Q5329, §15-14-1, §15-5, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_059::COST_GATE;
use crate::decision::prompt::catalog::bt23_059::COST_PICK;
use crate::decision::prompt::catalog::bt23_059::DELETE_PICK;

/// "Delete 1 of your opponent's Digimon with the lowest play cost" — a forced pick among the tied
/// minimum `effective_play_cost` (the BT21-098 idiom). `Ok(None)` with no opponent Digimon.
fn pick_lowest_delete(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let opp = 1 - ctx.controller;
    let field: Vec<(Iid, CardNumber<i32>)> = ctx
        .game
        .battle(opp)
        .filter_map(|i| {
            let def = top_card_def(ctx.game, ctx.registry, i.iid())?;
            // Ruling 56: only a Digimon that HAS a play cost enters the comparison — a
            // cost-less one is outside the play-cost order (Q843), so it can neither be
            // the extreme nor drag it (Q6025 / Q5796).
            let cost = ctx.game.effective_play_cost(ctx.registry, &i.iid());
            def.is_digimon().then_some((i.iid(), cost))
        })
        .collect();
    let min_cost = CardNumber::lowest(field.iter().map(|(_, c)| *c));
    if !min_cost.exists() {
        return Ok(None);
    };
    let lowest: Vec<Iid> = field
        .into_iter()
        .filter(|(_, c)| *c == min_cost)
        .map(|(iid, _)| iid)
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(lowest, 1, 1, &DELETE_PICK)?
        .into_iter()
        .next()
        .map(|iid| Op::Delete { iid }))
}

/// The triple `[On Play]/[When Digivolving]/[When Attacking] [OPT]` box: by trashing 1 battle-area
/// Option (either side), delete 1 lowest-cost opponent Digimon.
const TRASH_OPTION_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashBattleOptions {
        count: 1,
        candidates: |ctx| {
            // Cost candidates: battle-area Option instances of EITHER side (Q5323; the text has no "your").
            let mut cands: Vec<Iid> = Vec::new();
            for __seat in 0..2usize {
                for i in ctx.game.battle(__seat) {
                    if ctx.game.is_battle_option(ctx.registry, &i.iid()) {
                        cands.push(i.iid());
                    }
                }
            }
            if cands.is_empty() {
                return Vec::new(); // cost unpayable / declined
            }
            cands
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // §15-5 do-what-you-can: the paid cost stands even with no opponent Digimon to delete.
        if let Some(op) = pick_lowest_delete(ctx)? {
            ops.push(op);
        }
        Ok(ops_or_nothing(ops))
    }),
});

/// `[All Turns][OPT]` `When::OptionTrashedFromBattle`: this Digimon unsuspends, then the
/// opponent's Digimon effects don't affect it for the turn (mandatory).
fn on_option_trashed(ctx: &Ctx) -> RunResult {
    let Event::OptionTrashedFromBattle { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Unsuspend { iid: me.clone() },
        Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::OpponentDigimonEffects,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-059",
    name: "ジャスティモン：ブリッツアーム",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] bare-bracket exact names: Cost 1 each.
        DigivolveReq {
            name_exact: Some("ジャスティモン：アクセルアーム"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ジャスティモン：クリティカルアーム"),
            cost: 1,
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
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 Option card in the battle area, delete 1 of your opponent's Digimon with the lowest play cost.",
                "【登場時】【進化時】【アタック時】[ターンに1回]バトルエリアのオプションカード1枚を破棄することで、最も登場コストの低い相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］廢除1張戰鬥區的行動卡，並消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【登场时】【进化时】【攻击时】[每回合1次]可丢弃战斗区中的1张选项卡牌，并消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Option cards in the battle area are trashed, this Digimon unsuspends. Then, your opponent's Digimon's effects don't affect this Digimon for the turn.",
                "【お互いのターン】[ターンに1回]バトルエリアのオプションカードが破棄されたとき、このデジモンをアクティブにする。その後、ターン終了まで、このデジモンは相手のデジモンの効果を受けない。",
                "【雙方回合】［每回合1次］戰鬥區的行動卡被廢除時，將此數碼寶貝置為活動狀態。之後，在回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "【双方的回合】[每回合1次]当战斗区中的选项卡牌被丢弃时，将此数码宝贝转换为活跃状态。此后，直到回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
    ],
    effects: &[
        // ST22-05 N5: one box, one OPT key across [On Play]/[When Digivolving]/[When Attacking].
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_OPTION_THEN_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_option_trashed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon Cannon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE_C3: CardDef = CardDef {
        number: "T-F3",
        name: "Foethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_C5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An own Main driver that trashes the fixed battle-Option iid 5 (feeds box 2 alone).
    static TRASH5: CardDef = CardDef {
        number: "T-TR5",
        name: "Trashfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                        crate::OpData::TrashOptionInBattle {
                            iid: ctx.game.test_reference(5),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 50;
        g
    }

    #[test]
    fn digivolve_lines_use_exact_arm_names() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ジャスティモン：アクセルアーム") && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ジャスティモン：クリティカルアーム") && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [On Play]: pay a battle Option → the LOWEST-cost opponent Digimon dies; the trash chains
    // into box 2 (self immunity for the turn).
    #[test]
    fn on_play_trashes_option_deletes_lowest_and_chains_box2() {
        let reg = Registry::new(vec![&CARD, &OPT, &FOE_C3, &FOE_C5]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(5, &["T-OPT"], false).with_effect_placement()); // your battle Option
        g.players[0].hand = vec!["BT23-059".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // cost 3 = the minimum
        g.players[1].battle.push(inst(11, &["T-F5"], false)); // cost 5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&5) => {
                    e.answer_choice(Answer::Iids(vec![5])) // the Option cost pick
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the tied-minimum cost 3 is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Option left the battle area"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "…to the trash (the cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-cost Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 Digimon survives"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT23-059"))
            .expect("Justimon on the field");
        assert!(
            me.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Immune(Immunity::OpponentDigimonEffects)),
            "box 2 chained off the cost trash: immunity for the turn"
        );
    }

    // Box 2 alone: ANY battle Option trashed (here by another of your effects) unsuspends this
    // Digimon and grants the immunity.
    #[test]
    fn box2_unsuspends_on_any_battle_option_trash() {
        let reg = Registry::new(vec![&CARD, &OPT, &TRASH5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-059"], true)); // suspended Justimon
        g.players[0]
            .battle
            .push(inst(5, &["T-OPT"], false).with_effect_placement());
        g.players[0].battle.push(inst(6, &["T-TR5"], false)); // the trash driver
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 6 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Justimon present");
        assert!(!me.suspended, "box 2 unsuspended this Digimon");
        assert!(
            me.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Immune(Immunity::OpponentDigimonEffects)),
            "…and granted the opponent-Digimon-effect immunity for the turn"
        );
    }

    // The cost pool is unpayable with no battle-area Option → the box is never offered.
    #[test]
    fn no_battle_option_no_offer() {
        let reg = Registry::new(vec![&CARD, &FOE_C3]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-059".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no Option in the battle area → no gate"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "nothing was deleted"
        );
    }
}
