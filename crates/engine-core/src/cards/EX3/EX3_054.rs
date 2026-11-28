//! EX3-054 Darkdramon（ダークドラモン） — Digimon / Black / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Cyborg]/[D-Brigade].
//! Digivolve: Black Lv.5: Cost 5.
//! [Effect]
//!   When you would digivolve into this card, by returning up to 5 cards with [D-Brigade] in their
//!     traits from your trash to the top of your deck, reduce the digivolution cost by 1 for each
//!     returned card.
//!   [Your Turn][Once Per Turn] When you play another Digimon with [D-Brigade] in its traits, delete
//!     1 of your opponent's Digimon with a play cost less than or equal to the Digimon you played, and
//!     unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3423 — the "when you would digivolve into this card" window is entered once you reveal this
//!   card from hand and declare the digivolution; once you return cards you can't cancel (the digivolve
//!   proceeds — the reduction is not a "may un-digivolve"). Returning 0 is allowed ("up to 5").
//!
//! References: §16-10.

use crate::card_query::catalog::ex3_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_054::DELETE_PICK;
use crate::decision::prompt::catalog::ex3_054::RETURN_PICK;

/// `[D-Brigade]` in the (effective) traits.
fn d_brigade(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_054::PRINTED_1.matches(&d)
}

/// `When::WouldDigivolve` into this card: return up to 5 [D-Brigade] from trash to the deck top,
/// reducing the digivolve cost by 1 per returned card.
static WOULD_DIGIVOLVE_REDUCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        opponent: false,
        accept: |d| d_brigade(&d),
        count: CostCardCount::UpTo(5),
        position: CostPlacementPosition::Top,
        prompt: &RETURN_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Replace(|_, input| {
        Replace::ReduceDigivolveCost(
            input
                .paid()
                .map_or(0, |paid| paid.applied().count(0) as i32),
        )
    }),
});

/// `[Your Turn][OPT]` `When::WhenPlayed`: when you play another [D-Brigade] Digimon, delete 1
/// opponent Digimon with play cost ≤ the played card's, and unsuspend this Digimon.
fn when_other_brigade_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        player == ctx.controller
            && ctx.game.turn() == ctx.controller
            && ctx.self_iid.clone() != Some(iid.clone())
            && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|played| d_brigade(&played))
    })
}

fn when_other_brigade_played(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "delete 1 of your opponent's Digimon with a play cost ≤ the Digimon you played" (mandatory
    // when a target exists). The cap = the played card's current play cost.
    let cap = CardNumber::highest(
        ctx.event
            .digimon_plays()
            .filter(|play| {
                play.player == ctx.controller
                    && Some(play.iid.clone()) != ctx.self_iid.clone()
                    && play
                        .facts
                        .as_ref()
                        .is_some_and(|facts| facts.matches_trait(&query::PRINTED_1))
            })
            .filter_map(|play| top_card_def(ctx.game, ctx.registry, play.iid.clone()))
            .map(|d| d.play_cost()),
    );
    if cap.exists()
        && let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(cap),
            false,
            &DELETE_PICK,
        )?
    {
        ops.push(Op::Delete { iid: target });
    }
    // "and unsuspend this Digimon" (unconditional).
    if let Some(me) = ctx.self_iid.clone() {
        ops.push(Op::Unsuspend { iid: me });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-054",
    name: "ダークドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play another Digimon with [D-Brigade] in its traits, delete 1 of your opponent's Digimon with a play cost less than or equal to the Digimon you played, and unsuspend this Digimon.",
                "【自分のターン】［ターンに1回］特徴に「D-ブリガード」を持つ他の自分のデジモンが登場したとき、そのデジモンの登場コスト以下の相手のデジモン1体を消滅させ、このデジモンをアクティブにする。",
                "【我方回合】［每回合1次］我方其他擁有「D-旅團」特徵的數碼寶貝登場時，消滅對方1隻登場消耗值低於該數碼寶貝的數碼寶貝，此數碼寶貝置為活動狀態。",
                "【我方的回合】[每回合1次]当我方拥有“D-旅团”特征的其它数码宝贝登场时，消灭对方1只登场费用不高于该数码宝贝的数码宝贝，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would digivolve into this card, by returning up to 5 cards with [D-Brigade] in their traits from your trash to the top of your deck, reduce the digivolution cost by 1 for each returned card.",
                "このカードに進化するとき、自分のトラッシュから、特徴に「D-ブリガード」を持つカード5枚までをデッキの上に戻すことで、戻した1枚ごとに、支払う進化コスト-1。",
                "進化成這張卡片時，從我方廢卡區中，將至多5張擁有「D-旅團」特徵的卡片放回卡組上面，每放回1張，耗費進化消耗值-1。",
                "当将要进化成此卡牌时，可从我方的废弃区中，将最多5张拥有“D-旅团”特征的卡牌放回到卡组最上方，每放回1张，需支付的进化费用-1。",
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
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    when_other_brigade_played_trigger,
                )),
                run: |ctx| when_other_brigade_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Black Lv.5 base to digivolve Darkdramon from.
    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static BRIG: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6), // the played card's cost = the delete cap
        traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5), // ≤ 6 → deletable
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(9), // > 6 → survives
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // WouldDigivolve: returning 2 [D-Brigade] from trash to the deck top reduces the digivolve cost
    // by 2 (5 → 3).
    #[test]
    fn would_digivolve_returns_brigade_and_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &BRIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5; // cost 5, −2 → 3
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BLK5"], false)); // the Lv.5 base
        g.players[0].hand = vec!["EX3-054".into()];
        g.players[0].trash = vec!["T-BRIG".into(), "T-BRIG".into()]; // 2 [D-Brigade] in trash
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        // cost 5 − 2 = 3: memory 5 → 2.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "the −2 digivolve reduction applied"
        );
        // The 2 [D-Brigade] left the trash for the deck top.
        assert!(
            c.players[0].trash.is_empty(),
            "both [D-Brigade] returned to the deck"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "EX3-054")),
            "Darkdramon digivolved onto the base"
        );
    }

    // [Your Turn][OPT]: playing another [D-Brigade] Digimon (cost 6) deletes an opp with cost ≤6 and
    // unsuspends this Darkdramon; the cost-9 opp survives.
    #[test]
    fn playing_brigade_deletes_le_cost_and_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &BRIG, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        // Darkdramon is on the field, SUSPENDED (to observe the unsuspend).
        g.players[0].battle.push(inst(1, &["EX3-054"], true));
        g.players[0].hand = vec!["T-BRIG".into()];
        g.players[1].battle.push(inst(10, &["T-OLO"], false)); // cost 5 ≤ 6 → deletable
        g.players[1].battle.push(inst(11, &["T-OHI"], false)); // cost 9 > 6 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤6 opp is offered"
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-9 opp survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Darkdramon unsuspended itself"
        );
    }

    // An aura that raises every friendly battle-area card's play cost by 3 (N2, the
    // grantable `Modifier::PlayCost` — a current fact the print cannot see).
    static COST_AURA: CardDef = CardDef {
        number: "T-AURA-C",
        name: "Cost Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::PlayCost(3)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "a play cost ≤ the Digimon you played" reads the played Digimon's
    // CURRENT play cost. Printed 6, +3 from the board ⇒ cap 9 ⇒ the cost-9 foe is deletable. (The
    // printed read capped at 6 and offered nothing.)
    #[test]
    fn delete_cap_is_the_played_digimons_current_play_cost() {
        let reg = Registry::new(vec![&CARD, &BRIG, &OPP_HIGH, &COST_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-054"], true));
        g.players[0].battle.push(inst(2, &["T-AURA-C"], false));
        g.players[0].hand = vec!["T-BRIG".into()]; // printed 6
        g.players[1].battle.push(inst(11, &["T-OHI"], false)); // cost 9
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![11])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the played Digimon costs 6 + 3 = 9 NOW ⇒ cap 9 ⇒ the cost-9 foe was deleted"
        );
    }

    // Playing Darkdramon ITSELF does not fire the box ("another" Digimon).
    #[test]
    fn own_play_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-054".into()];
        g.players[1].battle.push(inst(10, &["T-OLO"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                panic!("Darkdramon's own play must not fire its [Your Turn] box (\"another\")");
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Digimon survives (the box never fired off the self play)"
        );
    }
}
