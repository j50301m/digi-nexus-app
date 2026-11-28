//! BT18-017 AncientVolcanomon（エンシェントボルケーモン） — Digimon / Red / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Ancient Mineral]/[Ten Warriors].
//! Digivolve: Red Lv.5: Cost 4.
//! Effect: [On Play] [When Digivolving] Delete all of your opponent's Digimon with the lowest DP.
//!         [All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution
//!           cards, you may return to the hand or play without paying the cost 1 level 4 or lower red
//!           Digimon card.
//!         [Special Play Condition] DigiXros -2: [Grumblemon]×[Gigasmon]
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed Red Lv.5 cost-4 (single colour — no DC OR-split).
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same run): delete EVERY opponent Digimon tied at
//!   the minimum effective DP (mass, no pick — BT6-095 idiom).
//!
//! - `digixros`: DigiXros -2 with two named materials [Grumblemon] × [Gigasmon].

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_017::MODE_PLAY_FREE;
use crate::decision::prompt::catalog::bt18_017::MODE_RETURN_TO_HAND;
use crate::decision::prompt::catalog::bt18_017::SALVAGE_GATE;
use crate::decision::prompt::catalog::bt18_017::SALVAGE_MODE;

/// `[On Play]`/`[When Digivolving]`: delete ALL opponent Digimon tied at the minimum effective DP.
fn delete_all_lowest(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let ops = Simultaneous::Delete {
        targets: opps
            .into_iter()
            .filter(|iid| ctx.dp(iid) == min_dp)
            .collect(),
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

/// "a level 4 or lower red Digimon card".
fn red_le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Red)
        && d.is_level_at_most(4)
}

/// `[All Turns]` (`When::WouldLeave`, self): salvage 1 ≤Lv.4 red Digimon from THIS card's own
/// digivolution cards — return to hand or play for free.
fn would_leave_salvage(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // a SELF-trigger only
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| red_le4_digimon(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SALVAGE_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some((selected, mode)) = ctx.for_play_role(
            ctx.controller,
            CardZone::Under,
            1,
            ctx.choose_under_action_prompt(
                &locations,
                &[&MODE_RETURN_TO_HAND, &MODE_PLAY_FREE],
                &SALVAGE_MODE,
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
    number: "BT18-017",
    name: "エンシェントボルケーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_MINERAL,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    digixros: &[XrosReq {
        // DigiXros -2: [Grumblemon] × [Gigasmon].
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["グロットモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ギガスモン"]),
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
                "[On Play] [When Digivolving] Delete all of your opponent's Digimon with the lowest DP.",
                "【登場時】【進化時】最もDPの低い相手のデジモン全てを消滅させる。",
                "【登場時】【進化時】消滅對方全數DP值最低的數碼寶貝。",
                "【登场时】【进化时】消灭对方所有DP最低的数码宝贝。",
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
                "[All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution cards, you may return to the hand or play without paying the cost 1 level 4 or lower red Digimon card.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、赤のLv.4以下のデジモンカード1枚を手札に戻すか、コストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，將1張紅色Lv.4以下的數碼寶貝卡放回手牌，或該張數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，将1张等级不高于Lv.4的红色数码宝贝卡牌放回到手牌中，或不支付费用登场。",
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
                run: |ctx| delete_all_lowest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_all_lowest(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_salvage(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: delete all opp tied at the lowest DP (mass, no pick).
    #[test]
    fn digivolving_deletes_all_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT18-017".into()];
        g.players[0].deck = vec!["T-S5".into()];
        g.players[1].battle.push(inst(20, &["T-LOW"])); // 2000 (tied lowest)
        g.players[1].battle.push(inst(21, &["T-LOW"])); // 2000 (tied lowest)
        g.players[1].battle.push(inst(22, &["T-HIGH"])); // 9000 (survives)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "lowest-DP tie deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "lowest-DP tie deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 22),
            "the high-DP survives"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_deletes_all_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-017".into()];
        g.players[1].battle.push(inst(20, &["T-LOW"])); // 2000 (tied lowest)
        g.players[1].battle.push(inst(21, &["T-LOW"])); // 2000 (tied lowest)
        g.players[1].battle.push(inst(22, &["T-HIGH"])); // 9000 (survives)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "lowest-DP tie deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "lowest-DP tie deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 22),
            "the high-DP survives"
        );
    }

    // [All Turns] WouldLeave: when AncientVolcanomon is deleted, salvage a ≤Lv.4 red under-card to hand.
    #[test]
    fn would_leave_returns_red_le4_to_hand() {
        // An opponent self-Option that deletes p0's iid 1 by effect.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Option,
            colors: &[],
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
        let reg = Registry::new(vec![&CARD, &SRC5, &RED4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent acts
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 30;
        // AncientVolcanomon on the field with a ≤Lv.4 red under-card (T-R4) to salvage.
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "T-S5", "BT18-017"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the salvage
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick T-R4
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let index = groups[0].eligible[0];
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
            "AncientVolcanomon left (deleted)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-R4"),
            "the ≤Lv.4 red under-card returned to hand"
        );
    }
}
