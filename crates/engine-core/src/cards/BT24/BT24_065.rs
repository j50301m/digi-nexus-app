//! BT24-065 Diaboromon (X Antibody)（ディアボロモンX抗体） — Digimon / Black / Lv.6 / DP 13000 / play 13 / Mega /
//!   Unknown / [Unidentified]/[X Antibody].
//! Digivolve: Black Lv.5: Cost 5.
//! [Special Digivolution Condition] [Digivolve] [Diaboromon]: Cost 2
//! [Effect]
//!   ＜Overclock ([Unidentified] Trait)＞ ＜Blocker＞
//!   [When Digivolving] To 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for each of your
//!     Digimon. Then, delete all of your opponent's Digimon with the highest play cost.
//!   [All Turns] [Once Per Turn] When any of your Digimon with [Diaboromon] in their names would
//!     leave the battle area, you may play 1 [Diaboromon] from your hand or this Digimon's
//!     digivolution cards without paying the cost.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q5645 — multiple simultaneous leavers still play only 1 Digimon ([Once Per Turn]).

use crate::card_query::catalog::bt24_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_065::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt24_065::REPLAY_GATE;
use crate::decision::prompt::catalog::bt24_065::REPLAY_PICK;

/// "Then, delete all of your opponent's Digimon with the highest play cost." ADR-0012 operation 3:
/// every candidate priced by ONE accessor (`common::extreme_play_cost_iids`, the CURRENT play cost
/// — ㊻), on whatever board it is handed. Ties all die (BT23-058's lowest-cost mirror).
fn delete_highest_cost(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .map(|i| i.iid())
        .collect();
    let dead = extreme_play_cost_iids(ctx, cands, Extreme::Highest);
    Ok(if dead.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(Simultaneous::Delete { targets: dead }.into_ops())
    })
}

/// `[When Digivolving]`: N× ＜De-Digivolve 1＞ to 1 opponent Digimon, THEN delete all of the
/// opponent's Digimon with the highest play cost — the second half read off the board the peels
/// really produced (`Outcome::then_sequence`), never a forecast of them.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let n = ctx.all_digimons(Filter::your_digimon()).len();
    let mut peels: Vec<Op> = Vec::new();
    if n > 0 {
        // Mandatory pick — auto-resolves to nothing when the opponent has no Digimon.
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
        {
            // Q5628 model: N INDEPENDENT ＜De-Digivolve 1＞s, never one count-N op.
            for _ in 0..n {
                peels.push(Op::DeDigivolve {
                    iid: target.clone(),
                    max: 1,
                });
            }
        }
    }
    // No peel to make: the current board already IS the board the "Then" acts on (and an
    // `Outcome::then_sequence` with an empty step 1 is banned — it would just be step 2 with extra rope).
    if peels.is_empty() {
        return delete_highest_cost(ctx);
    }
    // The peels are step 1; the argmax runs in the continuation, on the POST-OP board. That is
    // what makes the peeled Digimon's new top card its real price — and what keeps a ＜De-Digivolve＞
    // the engine refused (＜Evade＞, a guard, an immunity) from silently changing the
    // answer, which any prediction here would.
    Ok(Outcome::then_sequence(peels, move |ctx, _applied| {
        delete_highest_cost(ctx)
    }))
}

/// Shared observer body: when one of YOUR [Diaboromon]-named Digimon (`leaver`) would leave, you
/// may play 1 [Diaboromon] from the hand or this Digimon's digivolution cards for free.
fn diaboromon_replay(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    fn is_diaboromon(d: &impl CardFacts) -> bool {
        d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_DIABOROMON.matches(d)
    }
    let mut cands: Vec<(SelectionSource, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx
                .registry
                .get(c)
                .is_some_and(|card| (is_diaboromon)(&card))
            {
                cands.push((SelectionSource::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        // `under_cards` already hands back the def — no round trip through its number and back
        // out of the registry to ask what it is.
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if is_diaboromon(&d) {
                cands.push((
                    SelectionSource::Under {
                        host: me.clone(),
                        position: si,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REPLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.choose_card_sources_prompt(
                    &cands
                        .iter()
                        .map(|(source, _)| source.clone())
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &REPLAY_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![match selected {
            SelectedSource::Hand(index) => Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            SelectedSource::Under(card) => Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },

            _ => return Ok(Outcome::Nothing),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.facts.as_ref().is_some_and(|d| {
            d.owner == ctx.controller
                && d.is_digimon
                && d.matches_name(&query::NAME_CONTAINS_DIABOROMON)
        })
    }) {
        return Ok(Outcome::Nothing);
    }
    diaboromon_replay(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-065",
    name: "ディアボロモンX抗体",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // [Special Digivolution Condition] "[Diaboromon]" = a bare-bracket exact-name line.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ディアボロモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::X_ANTIBODY],
    properties: &[
        Property::Overclock {
            trait_: "種族不明"
        },
        Property::Blocker,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] To 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for each of your Digimon. Then, delete all of your opponent's Digimon with the highest play cost.",
                "【進化時】相手のデジモン1体を自分のデジモン1体ごとに、≪退化1≫。その後、最も登場コストの高い相手のデジモン全てを消滅させる。",
                "【進化時】我方每有1隻數碼寶貝，將對方1隻數碼寶貝《退化1》。之後，消滅對方全數登場消耗值最高的數碼寶貝。",
                "【进化时】选择对方的1只数码宝贝，我方的场上每存在1只数码宝贝，将被选中的数码宝贝《退化1》。此后，消灭对方所有登场费用最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon with [Diaboromon] in their names would leave the battle area, you may play 1 [Diaboromon] from your hand or this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]名称に「ディアボロモン」を含む自分のデジモンがバトルエリアを離れるとき、自分の手札かこのデジモンの進化元から、「ディアボロモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］我方名稱包含「超惡魔獸」的數碼寶貝離開戰鬥區時，從我方手牌中或從此數碼寶貝的進化元中，1張「超惡魔獸」不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方名称中包含“超恶魔兽”的数码宝贝将要离开战斗区时，可以从我方手牌中或此数码宝贝的进化源中，不支付费用登场1张“超恶魔兽”。",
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
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_would_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DIABORO: CardDef = CardDef {
        number: "T-DIA",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static C4LV4: CardDef = CardDef {
        number: "T-C4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static C8LV5: CardDef = CardDef {
        number: "T-C8",
        name: "Eightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static C12LV6: CardDef = CardDef {
        number: "T-C12",
        name: "Twelvemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static C10LV6: CardDef = CardDef {
        number: "T-C10",
        name: "Tenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: N = 2 of your Digimon → 2 independent ＜De-Digivolve 1＞ on the chosen
    // target (12-cost top peels down to the 4-cost Lv.4); then ALL highest-play-cost opponent
    // Digimon die — the untouched 10-cost, NOT the now-4-cost peeled one.
    #[test]
    fn when_digivolving_peels_then_deletes_highest() {
        let reg = Registry::new(vec![
            &CARD, &DIABORO, &ALLY, &C4LV4, &C8LV5, &C12LV6, &C10LV6, &FILL,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DIA"])); // digivolve source ([Diaboromon] line, cost 2)
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // second ally → N = 2
        g.players[0].hand = vec!["BT24-065".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // The peel target: Lv.6(cost 12) over Lv.5(cost 8) over Lv.4(cost 4).
        g.players[1]
            .battle
            .push(inst(10, &["T-C4", "T-C8", "T-C12"]));
        g.players[1].battle.push(inst(11, &["T-C10"])); // untouched cost 10
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "the [Diaboromon] line costs 2 (5 − 2 = 3)");
        let peeled = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("peeled target");
        assert_eq!(
            peeled.stack(),
            vec!["T-C4".to_string()],
            "2 × ＜De-Digivolve 1＞ peeled down to the Lv.4"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "after the peels the untouched 10 is the highest (the peeled one now tops out at 4)"
        );
    }

    // [All Turns][OPT] board half: ANOTHER of your [Diaboromon]s is deleted by an opponent effect
    // → play 1 [Diaboromon] from the hand for free (the leaver still leaves — non-preventing).
    #[test]
    fn other_diaboromon_leave_plays_replacement_from_hand() {
        // A p1 [Main] deleter that targets p0's Diaboromon at iid 2.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DIABORO, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-065"])); // the observer
        g.players[0].battle.push(inst(2, &["T-DIA"])); // the leaver ([Diaboromon] name)
        g.players[0].hand = vec!["T-DIA".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the leaver left (non-preventing)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-DIA")),
            "a [Diaboromon] was played from the hand for free"
        );
        assert!(c.players[0].hand.is_empty(), "the hand copy was consumed");
    }

    // The SELF half: BT24-065 itself would be deleted → play a buried [Diaboromon] from its OWN
    // digivolution cards (the stack hasn't scattered yet).
    #[test]
    fn self_leave_plays_diaboromon_from_own_stack() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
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
        let reg = Registry::new(vec![&CARD, &DIABORO, &DEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        // BT24-065 over a buried [Diaboromon].
        g.players[0].battle.push(inst(1, &["T-DIA", "BT24-065"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
            "BT24-065 left (non-preventing)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DIA")),
            "the buried [Diaboromon] was played out before the stack scattered"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DIA".to_string()),
            "the played copy never reached the trash"
        );
    }

    /// ADR-0012 + E-6: the "highest play cost" is read on the board the peels REALLY
    /// produced, with every candidate priced by the SAME accessor.
    ///
    /// The board is the one the old forecast got wrong. A BT16-060 Tankdramon shape ("your
    /// opponent's Digimon get play cost -1 for each [D-Brigade]/[DigiPolice] card you have") puts
    /// −2 on both of the opponent's Digimon; both print 8, so both stand at 6. One
    /// ＜De-Digivolve 1＞ on A leaves a printed-7 card on top of it, i.e. **5** — so B, at 6, is
    /// now the highest and the only one to die.
    ///
    /// The old code answered the exact opposite: it PREDICTED A's post-peel top and priced it by
    /// its PRINT (7, the −2 never re-applied) while pricing B live (6) — 7 > 6, so it deleted A
    /// and spared B. Two yardsticks in one comparison, and the wrong Digimon died.
    ///
    /// REVERT-PROOF: restore `predicted_top_after_peels` and price the peeled target with it while
    /// the others read the live cost — this test then deletes iid 10 and spares iid 11.
    #[test]
    fn the_highest_cost_is_read_after_the_peels_with_one_yardstick() {
        static C7LV5: CardDef = CardDef {
            number: "T-C7",
            name: "Sevenmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static C8LV6B: CardDef = CardDef {
            number: "T-C8B",
            name: "Eightbmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DIABORO, &C7LV5, &C8LV6B, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // Exactly ONE of my Digimon → exactly one ＜De-Digivolve 1＞ (N = 1).
        g.players[0].battle.push(inst(1, &["T-DIA"]));
        g.players[0].hand = vec!["BT24-065".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // A: a printed-8 Lv.6 over a printed-7 Lv.5 — one peel drops its top to the 7.
        g.players[1].battle.push(inst(10, &["T-C7", "T-C8B"]));
        // B: a plain printed-8.
        g.players[1].battle.push(inst(11, &["T-C8B"]));
        for ix in 0..2 {
            g.players[1].battle[ix].buffs_mut().push(Buff::rule(
                BuffKind::PlayCost(-2),
                crate::DurationData::ThisTurn,
            ));
        }
        assert_eq!(
            (
                crate::effective_play_cost(&g, &reg, 10),
                crate::effective_play_cost(&g, &reg, 11)
            ),
            (CardNumber::new(6), CardNumber::new(6)),
            "before the peel both stand at 8 − 2 = 6"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let peeled = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("A survived");
        assert_eq!(
            peeled.stack(),
            vec!["T-C7".to_string()],
            "1 × ＜De-Digivolve 1＞ left the printed-7 card on top"
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 10),
            5,
            "and the −2 still applies to it: 7 − 2 = 5"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "B (6) was the highest after the peel and was deleted"
        );
    }
}
