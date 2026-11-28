//! BT24-012 Dimetromon（ディメトロモン） — Digimon / Red / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Reptile]/[LIBERATOR].
//! Digivolve: Red Lv.3: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [All Turns] When any of your other Digimon with the [Reptile] or [Dragonkin] trait would
//!   leave the battle area by your opponent's effects, by returning this Digimon to the hand,
//!   they don't leave.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1
//!   memory.
//! [Security] (none)
//!
//! References: Q5580, Q5581, §15-16, §15-4, §15-7, §15-8-5.

use crate::card_query::catalog::bt24_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_012::PREVENT_GATE;

/// `[All Turns]` (`When::WouldLeaveBoard`): when another of your [Reptile]/[Dragonkin] Digimon
/// would leave by the opponent's effects, by returning this Digimon to the hand, it doesn't leave.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (m.by_player == Some(1 - ctx.controller)
                    && Some(m.iid.clone()) != ctx.self_iid.clone())
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon
                                && (d.matches_trait(&query::TRAIT_EXACT_REPTILE)
                                    || d.matches_trait(&query::TRAIT_EXACT_2)))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToHand),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

/// Inherited `[Your Turn][OPT]`: opponent's security removed → gain 1 memory (mandatory).
fn inherited_on_opp_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-012",
    name: "ディメトロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your other Digimon with the [Reptile] or [Dragonkin] trait would leave the battle area by your opponent's effects, by returning this Digimon to the hand, they don't leave.",
                "【お互いのターン】特徴に「爬虫類型」/「竜人型」を持つ他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンを手札に戻すことで、離れない。",
                "【雙方回合】我方其他擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝因對方的效果即將離開戰鬥區時，將此數碼寶貝放回手牌，即不會離開。",
                "【双方的回合】当我方其它拥有“爬虫类型”/“龙人型”特征的数码宝贝因对方效果将要离开战斗区时，可将此数码宝贝放回到手牌中，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REPTILE: CardDef = CardDef {
        number: "T-REPT",
        name: "Reptmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 [Main] driver DELETING the fixed iid 2 by effect.
    static DELETER2: CardDef = CardDef {
        number: "T-DELETER2",
        name: "Delete2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A big attacker to drive a BATTLE deletion (must never offer the prevent).
    static WINNER: CardDef = CardDef {
        number: "T-WIN",
        name: "Winmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A p0 [Main] driver removing p1's security top by effect (box coverage: the
    // inherited [Your Turn][OPT] gain-memory box, effect[1]).
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: 1 - c.controller,
                            n: 1,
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

    fn opp_turn_game() -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g
    }

    // Opponent's effect deletes your [Reptile] → accept: Dimetromon bounces to hand, the
    // Reptile stays.
    #[test]
    fn prevents_opponent_effect_leave_by_self_bounce() {
        let reg = Registry::new(vec![&CARD, &REPTILE, &DELETER2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT24-012"], false));
        g.players[0].battle.push(inst(2, &["T-REPT"], false));
        g.players[1].battle.push(inst(10, &["T-DELETER2"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Reptile] Digimon didn't leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Dimetromon left the field (the cost)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT24-012"),
            "…returned to the hand"
        );
    }

    // Declining the gate lets the deletion land.
    #[test]
    fn declined_gate_lets_the_leave_happen() {
        let reg = Registry::new(vec![&CARD, &REPTILE, &DELETER2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT24-012"], false));
        g.players[0].battle.push(inst(2, &["T-REPT"], false));
        g.players[1].battle.push(inst(10, &["T-DELETER2"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-REPT"),
            "declined → deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Dimetromon stays (no cost)"
        );
    }

    // A BATTLE deletion is not "by your opponent's effects" — the prevent is never offered.
    #[test]
    fn battle_deletion_not_offered() {
        let reg = Registry::new(vec![&CARD, &REPTILE, &WINNER]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT24-012"], false));
        g.players[0].battle.push(inst(2, &["T-REPT"], true)); // suspended attack target
        g.players[1].battle.push(inst(10, &["T-WIN"], false));
        g.players[1].deck = vec!["T-WIN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            // The only pause may be p0's block offer (Dimetromon is a ＜Blocker＞) — decline it;
            // a YesNo here would be the (wrong) prevent gate.
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no prevent gate for a battle deletion"
            );
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-REPT"),
            "battle loss → deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Dimetromon stays"
        );
    }

    // A non-[Reptile]/[Dragonkin] leaver never offers the gate.
    #[test]
    fn plain_digimon_not_protected() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &DELETER2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT24-012"], false));
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false));
        g.players[1].battle.push(inst(10, &["T-DELETER2"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no gate for a traitless leaver"
            );
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "the plain Digimon was deleted"
        );
    }

    // Box coverage: inherited [Your Turn][OPT] — opponent security removed → +1 memory.
    #[test]
    fn inherited_gains_memory_on_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-012", "T-PLAIN"], false)); // Dimetromon buried under a host
        g.players[0].battle.push(inst(2, &["T-TRSH"], false));
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory,
            3,
            "+1 memory on the opponent's security removal"
        );
    }
}
