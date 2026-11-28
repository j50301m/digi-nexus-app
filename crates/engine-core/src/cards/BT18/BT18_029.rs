//! BT18-029 AncientMermaimon（エンシェントマーメイモン） — Digimon / Blue / Lv.6 / DP 12000 / play 12 /
//!   digivolve Blue Lv.5 cost 4 / Mega / Data / [Ancient Aquabeast]·[Ten Warriors].
//! [Effect] [On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the
//!   hand. For each of your other Digimon, add 1 to the level this effect can choose.
//!   [All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution cards,
//!   you may return to the hand or play without paying the cost 1 level 4 or lower blue Digimon card.
//! [Special Play Condition] DigiXros -2: [Lanamon]×[Calmaramon]
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: a single BLUE Lv.5 cost-4 line (colors:[blue] → NOT a DC OR-split — the DB tri-colour
//!   on this card is scraper noise; the printed line is mono-blue).
//!
//! - digixros: DigiXros -2 = [Lanamon] ×1 + [Calmaramon] ×1, cost_reduction 2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_029::LEAVE_GATE;
use crate::decision::prompt::catalog::bt18_029::LEAVE_MODE;
use crate::decision::prompt::catalog::bt18_029::MODE_PLAY_FREE;
use crate::decision::prompt::catalog::bt18_029::MODE_RETURN_TO_HAND;
use crate::decision::prompt::catalog::bt18_029::RETURN_OPP_PICK;

/// "a level 4 or lower blue Digimon card" (read on a digivolution-card printed def).
fn le4_blue_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().matches(|l| l <= 4)
}

fn play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "For each of your OTHER Digimon, add 1 to the level this effect can choose": cap = 4 + (count of
    // the controller's battle-area Digimon other than this one). u8-safe (battle is small).
    let your_other = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| *iid != me)
        .count();
    let cap = 4u8.saturating_add(your_other.min(60) as u8);
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(cap),
            false,
            &RETURN_OPP_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn would_leave_self(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if le4_blue_digimon(d) {
            idxs.push(pos);
        }
    }
    // "you may" — labeled gate (skip when no candidate).
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some((selected, mode)) = ctx.for_play_role(
            ctx.controller,
            CardZone::Under,
            1,
            ctx.choose_under_action_prompt(
                &locations,
                &[&MODE_RETURN_TO_HAND, &MODE_PLAY_FREE],
                &LEAVE_MODE,
            ),
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let op = if mode == 0 {
            Op::ReturnDigivolutionCardToHand {
                card: selected,
                to_deck_bottom: false,
            }
        } else {
            Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-029",
    name: "エンシェントマーメイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_AQUABEAST,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ラーナモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["カルマーラモン"]),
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
                "[On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the hand. For each of your other Digimon, add 1 to the level this effect can choose.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体を手札に戻す。他の自分のデジモン1体ごとに、この効果で選べるLv.+1。",
                "【登場時】【進化時】將對方1隻Lv.4以下的數碼寶貝放回手牌。我方每有1隻其他的數碼寶貝，使用此效果可以選擇的Lv.+1。",
                "【登场时】【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。我方的场上每存在1只其它数码宝贝，通过此效果可以选择的Lv.数值+1。",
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
                "[All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution cards, you may return to the hand or play without paying the cost 1 level 4 or lower blue Digimon card.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、青のLv.4以下のデジモンカード1枚を手札に戻すか、コストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，將1張藍色Lv.4以下的數碼寶貝卡放回手牌，或該張數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，将1张等级不高于Lv.4的蓝色数码宝贝卡牌放回到手牌中，或不支付费用登场。",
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
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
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

    static OPP_LV4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_LV5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤Lv4 blue dv-card for the leave box.
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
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

    // [On Play]: with 1 OTHER your Digimon, the cap is 5 → a Lv.5 opponent CAN be returned.
    #[test]
    fn on_play_dynamic_cap_returns_lv5_with_one_other() {
        let reg = Registry::new(vec![&CARD, &OPP_LV5, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // AncientMermaimon (hard play) + 1 OTHER your Digimon → cap = 4 + 1 = 5.
        g.players[0].battle.push(inst(2, &["T-OTH"]));
        g.players[0].hand = vec!["BT18-029".into()];
        g.players[1].battle.push(inst(10, &["T-O5"])); // a Lv.5 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_lv5 = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        saw_lv5 = true;
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_lv5,
            "the Lv.5 opponent is within the dynamic cap (4 + 1 other = 5)"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent was returned to hand"
        );
    }

    // [On Play]: with NO other your Digimon, the cap is 4 → a Lv.5 opponent is NOT a candidate (a Lv.4 is).
    #[test]
    fn on_play_base_cap_excludes_lv5() {
        let reg = Registry::new(vec![&CARD, &OPP_LV4, &OPP_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-029".into()]; // no other your Digimon → cap 4
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut options_seen: Vec<crate::Iid> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    options_seen = options.clone();
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            options_seen.contains(&10),
            "the Lv.4 opponent is a candidate"
        );
        assert!(
            !options_seen.contains(&11),
            "the Lv.5 opponent is NOT a candidate (cap 4)"
        );
    }

    // effect[1] [When Digivolving]: same body as [On Play], driven by an actual digivolve action.
    static SRC_LV5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    #[test]
    fn when_digivolving_returns_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC_LV5, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-S5"])); // the Lv.5 blue digivolve source
        g.players[0].hand = vec!["BT18-029".into()];
        g.players[1].battle.push(inst(10, &["T-O4"])); // a Lv.4 opponent (within base cap 4)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 opponent was returned to hand by [When Digivolving]"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-O4"),
            "the returned card landed in the opponent's hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some("BT18-029"),
            "AncientMermaimon is now on top of the stack (digivolved)"
        );
    }

    // [All Turns] WouldLeaveSelf: on deletion, play a ≤Lv4 blue dv-card for free (mode = play).
    #[test]
    fn would_leave_plays_blue_under_card() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4", "BT18-029"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let index = groups[1].eligible[0];
                    assert_eq!(locations[index].as_ref().unwrap().iid, 1);
                    assert_eq!(locations[index].as_ref().unwrap().position, Some(0));
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientMermaimon left (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B4")),
            "the ≤Lv4 blue dv-card was played as a new Digimon on leave"
        );
    }
}
