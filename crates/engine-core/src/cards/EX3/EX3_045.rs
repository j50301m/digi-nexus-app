//! EX3-045 Hydramon（ヒュドラモン） — Digimon / Green / Lv.6 / DP 13000 / play cost 13 / Mega / Virus / [Vegetation].
//! Digivolve: Green Lv.5: Cost 5.
//! [Effect]
//!   [When Digivolving] You may suspend 1 Digimon.
//!   [All Turns][Once Per Turn] When an opponent's Digimon becomes suspended, for each other suspended
//!     Digimon with [Vegetation], [Plant], or [Fairy] in one of its traits you have in play, gain 1 memory.
//!   [End of Your Turn][Once Per Turn] If you have 2 or more suspended Digimon with [Vegetation],
//!     [Plant], or [Fairy] in one of their traits, return 1 of your opponent's suspended Digimon at the
//!     bottom of its owner's deck.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §1-3-3.

use crate::card_query::catalog::ex3_045 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_045::RETURN_PICK;
use crate::decision::prompt::catalog::ex3_045::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex3_045::SUSPEND_PICK;

/// 「特徴に「植物型」か「妖精型」を含む」.
fn veg_plant_fairy(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::PRINTED_1) || d.matches_trait(&query::PRINTED_2)
}

/// Count the controller's SUSPENDED field Digimon whose traits include [Vegetation]/[Plant]/[Fairy].
/// `exclude_self` drops Hydramon (the box-2 "other"; box 3 includes self).
fn count_suspended_vpf(ctx: &Ctx, exclude_self: bool) -> i32 {
    let host = ctx.self_iid.clone();
    ctx.all_digimons(Filter::your_digimon().suspended(true))
        .into_iter()
        .filter(|iid| !(exclude_self && Some(iid) == host.as_ref()))
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| veg_plant_fairy(&d))
        })
        .count() as i32
}

/// `[When Digivolving]`: you may suspend 1 Digimon (either side).
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::any_digimon().suspended(false), false, &SUSPEND_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]`: when an opponent's Digimon becomes suspended, gain 1 memory per OTHER suspended
/// [Vegetation]/[Plant]/[Fairy] Digimon you have in play.
fn on_opponent_suspended(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let n = count_suspended_vpf(ctx, true);
    if n <= 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: n,
    }]))
}

/// `[End of Your Turn][OPT]`: with 2+ suspended [Vegetation]/[Plant]/[Fairy] Digimon, return 1 of the
/// opponent's suspended Digimon to the bottom of its owner's deck.
fn end_of_turn_return(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    if count_suspended_vpf(ctx, false) < 2 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-045",
    name: "ヒュドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may suspend 1 Digimon.",
                "【進化時】自分か相手のデジモン1体をレストできる。",
                "【進化時】我方或對方1隻數碼寶貝可以休息。",
                "【进化时】可以将我方或对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per turn]",
                "【自分のターン終了時】［ターンに1回］",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per turn] If you have 2 or more suspended Digimon with [Vegetation], [Plant], or [Fairy] in one of their traits, return 1 of your opponent's suspended Digimon at the bottom of its owner's deck.",
                "【自分のターン終了時】［ターンに1回］特徴に「植物型」か「妖精型」を含むレスト状態の自分のデジモンが2体以上いるとき、レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【我方回合結束時】［每回合1次］場上存在我方含有「植物型」或「妖精型」特徵休息狀態的數碼寶貝2隻以上時，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【我方的回合结束时】[每回合1次]当我方场上存在2只或更多特征中包含“植物型”或“妖精型”且处于休息状态的数码宝贝时，将对方1只处于休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon becomes suspended, for each other suspended Digimon with [Vegetation], [Plant],or [Fairy] in one of its traits you have in play, gain 1 memory.",
                "【お互いのターン】［ターンに1回］相手のデジモンがレストしたとき、特徴に「植物型」か「妖精型」を含むレスト状態の他の自分のデジモン1体ごとに、メモリー+1。",
                "【雙方回合】［每回合1次］對方的數碼寶貝休息時，我方每有1隻其他含有「植物型」或「妖精型」特徵休息狀態的數碼寶貝，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，我方场上每存在1只其它的特征中包含“植物型”或“妖精型”且处于休息状态的数码宝贝，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_suspended(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Vegetation] ally (counts toward the memory / return conditions).
    static VEG: CardDef = CardDef {
        number: "T-VEG",
        name: "Vegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Main] effect that suspends a chosen OPPONENT Digimon.
    static OPP_SUSPENDER: CardDef = CardDef {
        number: "T-OSUS",
        name: "OppSusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    let t = ctx.pick_digimon(
                        crate::FilterData::opponent_digimon().suspended(false),
                        false,
                    )?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[1]: an opponent Digimon becomes suspended → +1 memory per OTHER suspended [Vegetation]
    // Digimon you have (here 2 suspended [Vegetation] allies → +2 memory).
    #[test]
    fn opponent_suspend_gains_memory_per_vegetation() {
        let reg = Registry::new(vec![&CARD, &VEG, &OPP, &OPP_SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-045"], false)); // Hydramon (excluded from the count)
        g.players[0].battle.push(inst(2, &["T-VEG"], true)); // suspended [Vegetation] → +1
        g.players[0].battle.push(inst(3, &["T-VEG"], true)); // suspended [Vegetation] → +1
        g.players[0].battle.push(inst(4, &["T-OSUS"], false)); // the opponent-suspender
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opponent Digimon to be suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "opponent suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "+2 memory (two OTHER suspended [Vegetation] Digimon)"
        );
    }

    // effect[2]: end of your turn with 2+ suspended [Vegetation] Digimon → return 1 opponent suspended
    // Digimon to the bottom of its deck.
    #[test]
    fn end_of_turn_returns_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &VEG, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0; // §6-6-4: turn end postponed → stays p0 to observe the result
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-045"], true)); // Hydramon suspended (counts, no "other")
        g.players[0].battle.push(inst(2, &["T-VEG"], true)); // a suspended [Vegetation] ally (count = 2)
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended opponent Digimon (the target)
        g.players[1].deck = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP"),
            "returned to the bottom of the deck"
        );
    }

    // Below threshold (only 1 suspended [Vegetation] Digimon) → the end-of-turn box does nothing.
    #[test]
    fn end_of_turn_no_return_below_threshold() {
        let reg = Registry::new(vec![&CARD, &VEG, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-045"], false)); // Hydramon unsuspended (not counted)
        g.players[0].battle.push(inst(2, &["T-VEG"], true)); // only 1 suspended [Vegetation] (< 2)
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].deck = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(r, StepResult::Idle, "below threshold → no prompt");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon stays"
        );
    }

    // effect[0]: [When Digivolving] optionally suspend 1 Digimon (here an opponent's).
    #[test]
    fn when_digivolving_may_suspend_one() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // a Lv.5 green source
        g.players[0].hand = vec!["EX3-045".into()];
        g.players[0].deck = vec!["T-G5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the suspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "suspended the chosen Digimon"
        );
    }
}
