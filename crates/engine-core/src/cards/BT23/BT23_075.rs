//! BT23-075 Eater EDEN（イーター・EDEN） — Digimon / White / (no level) / DP 12000 / play 10 / Eater / [CS].
//! [Special Digivolution Condition]
//!   [Digivolve] [Eater Legion]: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] Return 1 of your opponent's play cost 6 or lower Digimon or
//!     Tamers to the bottom of the deck. For each of your [Mother Eater]'s digivolution cards in
//!     the breeding area, add 1 to this effect's play cost maximum.
//!   [All Turns] When this Digimon would leave the battle area other than by your effects, you may
//!     play 1 [Eater] trait Digimon card from your hand without paying the cost.
//!   [End of Opponent's Turn] [Once Per Turn] Delete 1 of your opponent's lowest play cost Digimon.
//! [Inherited] (none) / [Security] (none)
//!
//! References: Q5352, §15-8-5.

use crate::card_query::catalog::bt23_075 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_075::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_075::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_075::RETURN_PICK;

/// An [Eater]-trait Digimon card (the would-leave free-play pool).
fn eater_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt23_075::TRAIT_EXACT_1.matches(&d)
}

/// The digivolution-card count of your breeding [Mother Eater] (0 without one). Face-up
/// under-cards + face-down digivolution cards; the first ME-topped breeding instance.
fn breeding_mother_eater_dv_count(ctx: &Ctx) -> i32 {
    {
        ctx.game.breeding(ctx.controller).find(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        })
    }
    .map(|i| i.digivolution_len() as i32)
    .unwrap_or(0)
}

/// `[On Play]`/`[When Digivolving]`: return 1 opponent Digimon/Tamer with play cost ≤ (6 + your
/// breeding [Mother Eater]'s digivolution-card count) to the bottom of the deck.
fn return_low_cost_to_deck_bottom(ctx: &Ctx) -> RunResult {
    let cap = 6 + breeding_mother_eater_dv_count(ctx);
    let opp = 1 - ctx.controller;
    let pool: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        // Q843: a card with NO play cost is outside the play-cost order, so it
        // never satisfies a "play cost N or less" bound.
        .filter(|i| {
            ctx.game
                .effective_play_cost(ctx.registry, &i.iid())
                .matches(|c| c <= cap)
        })
        .map(|i| i.iid())
        .collect();
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

/// `[All Turns]` (`When::WouldLeaveSelf`, non-preventing): leaving other than by YOUR effects →
/// you may play 1 hand [Eater] Digimon for free.
fn would_leave_play_eater(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing); // "other than by your effects"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], eater_digimon_card, &PLAY_GATE)
}

/// `[End of Opponent's Turn][OPT]`: delete 1 opponent Digimon tied at the lowest effective play cost.
fn end_of_opp_turn_delete_lowest(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let costs: Vec<(Iid, CardNumber<i32>)> = ctx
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
    let min = CardNumber::lowest(costs.iter().map(|(_, c)| *c));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    };
    let pool: Vec<Iid> = costs
        .iter()
        .filter(|(_, c)| *c == min)
        .map(|(i, _)| i.clone())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-075",
    name: "イーター・EDEN",
    card_type: CardType::Digimon,
    form: Form::Eater,
    colors: &[Color::White],
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        name_exact: Some("イーター・レギオン"),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn] Delete 1 of your opponent's lowest play cost Digimon.",
                "【相手のターン終了時】[ターンに1回]最も登場コストの低い相手のデジモン1体を消滅させる。",
                "【對方回合結束時】［每回合1次］消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【对方的回合结束时】[每回合1次]消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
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
                "[On Play] [When Digivolving] Return 1 of your opponent's play cost 6 or lower Digimon or Tamers to the bottom of the deck. For each of your [Mother Eater]'s digivolution cards in the breeding area, add 1 to this effect's play cost maximum.",
                "【登場時】【進化時】登場コスト6以下の相手のデジモン/テイマー1体をデッキの下に戻す。育成エリアの自分の「マザー・イーター」の進化元枚数1枚ごとに、この効果の登場コスト上限+1。",
                "【登場時】【進化時】將對方1隻登場消耗值6以下的數碼寶貝/馴獸師放回卡組下面。我方育成區的「母體・侵蝕者」每有1張進化元卡，此效果的登場消耗值上限+1。",
                "【登场时】【进化时】将对方1只登场费用不高于6的数码宝贝/驯兽师放回到其卡组最下方。我方养成区中的“侵食者母体”的进化源张数每有1张，此效果的登场费用上限+1。",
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
                "[All Turns] When this Digimon would leave the battle area other than by your effects, you may play 1 [Eater] trait Digimon card from your hand without paying the cost.",
                "【お互いのターン】このデジモンが自分の効果以外でバトルエリアを離れるとき、自分の手札から、特徴に「イーター」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝因我方效果以外的原因離開戰鬥區時，從我方手牌中，1張擁有「侵蝕者」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从我方的手牌中，不支付费用登场1张拥有“侵食者”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_low_cost_to_deck_bottom(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_low_cost_to_deck_bottom(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_play_eater(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_opp_turn_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ME_EGG: CardDef = CardDef {
        number: "T-ME",
        name: "マザー・イーター",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static EATER3: CardDef = CardDef {
        number: "T-E3",
        name: "Eateramon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static OPP8: CardDef = CardDef {
        number: "T-O8",
        name: "Oppeightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPPT9: CardDef = CardDef {
        number: "T-OT9",
        name: "Oppninetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP2: CardDef = CardDef {
        number: "T-O2",
        name: "Opptwomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p1 Main driver deleting the fixed iid 1 (drives the WouldLeaveSelf observer).
    static DEL1: CardDef = CardDef {
        number: "T-DEL1",
        name: "Del1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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

    // [On Play]: with a 2-digivolution-card breeding [Mother Eater] the cap is 6 + 2 = 8 — the
    // cost-8 Digimon is returnable, the cost-9 Tamer is over the cap.
    #[test]
    fn on_play_returns_within_dynamic_cap() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &EATER3, &OPP8, &OPPT9]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 12;
        g.next_iid = 40;
        // Breeding [Mother Eater] with 2 digivolution cards under its top.
        g.players[0]
            .breeding
            .push(inst(1, &["T-E3", "T-E3", "T-ME"]));
        g.players[0].hand = vec!["BT23-075".into()];
        g.players[1].battle.push(inst(10, &["T-O8"]));
        g.players[1].battle.push(inst(11, &["T-OT9"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "cap 8: the cost-8 in, the cost-9 Tamer out"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-8 Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-O8"),
            "returned to the BOTTOM of the deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Tamer stayed"
        );
    }

    // [When Digivolving]: the identical dynamic-cap return, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_returns_within_dynamic_cap() {
        static ELEGION: CardDef = CardDef {
            number: "T-ELG",
            name: "イーター・レギオン",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(3),
            traits: &[],
            form: Form::Eater,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ELEGION, &EATER3, &ME_EGG, &OPP8, &OPPT9]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-ELG"])); // the "Eater Legion" digivolve source
        g.players[0]
            .breeding
            .push(inst(2, &["T-E3", "T-E3", "T-ME"]));
        g.players[0].hand = vec!["BT23-075".into()];
        g.players[0].deck = vec!["T-E3".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-O8"]));
        g.players[1].battle.push(inst(11, &["T-OT9"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-8 Digimon left the battle area"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Tamer stayed"
        );
    }

    // [All Turns]: an OPPONENT effect deletes this Digimon → you may play a hand [Eater] for free;
    // the leave itself still happens (non-preventing).
    #[test]
    fn would_leave_by_opponent_plays_hand_eater() {
        let reg = Registry::new(vec![&CARD, &EATER3, &DEL1]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-075"]));
        g.players[0].hand = vec!["T-E3".into()];
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the leave was NOT prevented — Eater EDEN left"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-E3".to_string()]),
            "a hand [Eater] was played for free"
        );
        assert!(c.players[0].hand.is_empty());
    }

    // "other than by your effects": a leave caused by YOUR OWN effect never offers the play.
    #[test]
    fn would_leave_by_own_effect_is_silent() {
        // The same driver on YOUR side: your own effect deletes iid 1.
        let reg = Registry::new(vec![&CARD, &EATER3, &DEL1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-075"]));
        g.players[0].battle.push(inst(9, &["T-DEL1"]));
        g.players[0].hand = vec!["T-E3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
            StepResult::Idle,
            "no gate — an own-effect leave is out of scope"
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "deleted");
        assert_eq!(c.players[0].hand.len(), 1, "the hand [Eater] stayed");
    }

    // [End of Opponent's Turn][OPT]: at the opponent's turn end, delete 1 of the tied-lowest play
    // cost opponent Digimon (§6-6-4 postponed end — AdvancePhase with memory on p1's side).
    #[test]
    fn end_of_opponent_turn_deletes_a_lowest_cost_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP2, &OPP5]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn is ending
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-075"]));
        g.players[1].battle.push(inst(10, &["T-O2"]));
        g.players[1].battle.push(inst(11, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the lowest (cost 2) is offered");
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
            "the lowest play cost Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 stayed"
        );
    }
}
