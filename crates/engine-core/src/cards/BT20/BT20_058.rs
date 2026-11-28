//! BT20-058 Raidenmon（ライデンモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Machine].
//! Digivolve: Black Lv.5: Cost 4.
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 7 or less.
//!   [All Turns] When this Digimon would leave the battle area, you may play 1 play cost 11 or lower
//!     Digimon card with the [Machine] or [Cyborg] trait from this Digimon's digivolution cards without
//!     paying the cost.
//!   [Special Play Condition] DigiXros -2: [Raijinmon]×[Fujinmon]×[Suijinmon]
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4391 — the [All Turns] effect plays 1 Digimon card (cost ≤11) with the [Machine] trait OR with
//!   the [Cyborg] trait (an OR, either trait qualifies).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_058::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_058::PLAY_GATE;
use crate::decision::prompt::catalog::bt20_058::PLAY_PICK;

/// A ≤cost-11 Digimon card with the [Machine] OR [Cyborg] trait (Q4391 — either trait qualifies).
fn machine_or_cyborg_le11(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.is_play_cost_at_most(11)
        && (crate::card_query::catalog::bt20_058::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt20_058::TRAIT_EXACT_2.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with play cost ≤7.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(7),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

/// `[All Turns]` `When::WouldLeaveSelf`: MAY play 1 ≤cost-11 [Machine]/[Cyborg] Digimon from THIS
/// Digimon's digivolution cards free.
fn would_leave_self(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Under-card candidates (strictly below the active top) that are ≤cost-11 [Machine]/[Cyborg].
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| machine_or_cyborg_le11(*d))
        .map(|(pos, source_id, _d)| (pos, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-058",
    name: "ライデンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    // DigiXros -2: [Raijinmon] × [Fujinmon] × [Suijinmon] (three named max-1 slots, −2 per material).
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ライジンモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["フウジンモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スイジンモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 7 or less.",
                "【登場時】【進化時】登場コスト7以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻登場消耗值7以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只登场费用不高于7的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, you may play 1 play cost 11 or lower Digimon card with the [Machine] or [Cyborg] trait from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「マシーン型」/「サイボーグ型」を持つ登場コスト11以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張擁有「機械型」/「生化型」特徵登場消耗值11以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张拥有“机械型”/“改造型”特征且登场费用不高于11的数码宝贝卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost ≤7 (the delete target).
    static OPP_CHEAP: CardDef = CardDef {
        number: "T-OCH",
        name: "OppCheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost > 7 (NOT a valid target).
    static OPP_EXPENSIVE: CardDef = CardDef {
        number: "T-OEX",
        name: "OppExpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A ≤cost-11 [Machine] Digimon to live under Raidenmon (the would-leave play target).
    static MACHINE: CardDef = CardDef {
        number: "T-MACH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes the controller's iid 1 by effect (an opp-effect leave).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn digixros_three_named_slots() {
        let xr = CARD.digixros.first().expect("a DigiXros line");
        assert_eq!(xr.materials.len(), 3, "three named material slots");
        assert_eq!(xr.cost_reduction, 2, "−2 per material");
        assert!(xr.materials.iter().all(|m| m.max == 1), "each slot max 1");
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): delete an opponent Digimon with play cost
    // ≤7 (the cost-12 one is not eligible), via a real digivolve.
    #[test]
    fn when_digivolving_deletes_cheap_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_CHEAP, &OPP_EXPENSIVE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT20-058".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        g.players[1].battle.push(inst(10, &["T-OCH"])); // cost 7 → eligible
        g.players[1].battle.push(inst(11, &["T-OEX"])); // cost 12 → not eligible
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤cost-7 opponent is offered"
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
            "the ≤cost-7 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-12 opponent survives"
        );
    }

    // box0 [On Play]: delete an opponent Digimon with play cost ≤7, via a real play.
    #[test]
    fn on_play_deletes_cheap_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_CHEAP, &OPP_EXPENSIVE]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-058".into()];
        g.players[1].battle.push(inst(10, &["T-OCH"])); // cost 7 → eligible
        g.players[1].battle.push(inst(11, &["T-OEX"])); // cost 12 → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤cost-7 opponent is offered"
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
            "the ≤cost-7 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-12 opponent survives"
        );
    }

    // [All Turns] when Raidenmon would leave (an opponent effect), it plays a ≤cost-11 [Machine] from
    // its own digivolution cards for free; Raidenmon still leaves.
    #[test]
    fn would_leave_plays_machine_from_under() {
        let reg = Registry::new(vec![&CARD, &MACHINE, &OPP_DELETE]);
        let mut g = base();
        g.turn = 1; // opponent's turn — p1 deletes p0's Raidenmon
        g.players[0].battle.push(inst(1, &["T-MACH", "BT20-058"])); // a [Machine] under-card
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the [Machine]
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Raidenmon still left (no prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-MACH".to_string()]),
            "the [Machine] under-card was played to the battle area for free"
        );
    }

    // Declining the "you may" lets Raidenmon leave with nothing played.
    #[test]
    fn would_leave_declined_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &MACHINE, &OPP_DELETE]);
        let mut g = base();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["T-MACH", "BT20-058"]));
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Raidenmon left (deleted)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-MACH".to_string()]),
            "no [Machine] was played (declined)"
        );
    }
}
