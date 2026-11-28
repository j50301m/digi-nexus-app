//! BT18-055 AncientTroymon（エンシェントトロイアモン） — Digimon / Green / Lv.6 / DP 12000 / play cost 12 / Mega / Data /
//!   [Ancient Plant]·[Ten Warriors].
//! Digivolve: Green Lv.5: Cost 4.
//! [Effect] [All Turns] [Once Per Turn] When any of your opponent's Digimon suspend, trash their top
//!   security card.
//!   [All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution cards,
//!   you may return to the hand or play without paying the cost 1 level 4 or lower green Digimon card.
//! [Special Play Condition] DigiXros -2: [Arbormon]×[Petaldramon]
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: a single GREEN Lv.5 cost-4 line (mono-green — not a DC OR-split).
//!
//! References: §4-13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_055::LEAVE_GATE;
use crate::decision::prompt::catalog::bt18_055::LEAVE_MODE;
use crate::decision::prompt::catalog::bt18_055::MODE_PLAY_FREE;
use crate::decision::prompt::catalog::bt18_055::MODE_RETURN_TO_HAND;

/// "a level 4 or lower green Digimon card" (read on a digivolution-card printed def).
fn le4_green_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_colors().contains(&Color::Green)
        && d.printed_level().matches(|l| l <= 4)
}

/// `[All Turns][OPT]` (`When::WhenSuspended`): when an OPPONENT Digimon suspends, trash the
/// opponent's top security card.
fn when_opp_suspends(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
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
        if le4_green_digimon(d) {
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
    number: "BT18-055",
    name: "エンシェントトロイアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_PLANT,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["アルボルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ペタルドラモン"]),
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon suspend, trash their top security card.",
                "【お互いのターン】[ターンに1回]相手のデジモンがレストしたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方的數碼寶貝休息時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution cards, you may return to the hand or play without paying the cost 1 level 4 or lower green Digimon card.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、緑のLv.4以下のデジモンカード1枚を手札に戻すか、コストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，將1張綠色Lv.4以下的數碼寶貝卡放回手牌，或該張數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，将1张等级不高于Lv.4的绿色数码宝贝卡牌放回到手牌中，或不支付费用登场。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_opp_suspends(ctx),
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A green ≤Lv4 dv-card for the leave box.
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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

    // [All Turns][OPT]: when an opponent Digimon suspends (here, by attacking), trash opp's top security.
    #[test]
    fn opp_suspend_trashes_opp_top_security() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1 attacks, suspending its own Digimon
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 0;
        g.next_iid = 50;
        // AncientTroymon belongs to p0 (the controller / observer).
        g.players[0].battle.push(inst(1, &["BT18-055"]));
        g.players[0].security = vec![SecCard::down("T-OPP".into())];
        // p1's attacker (suspends on attack declaration → Event::Suspended owner=p1).
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-OPP".into()), SecCard::down("T-OPP".into())];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].security.len() < sec_before,
            "the opponent's top security card was trashed when its Digimon suspended"
        );
    }

    // [All Turns] WouldLeaveSelf: on deletion, return a green ≤Lv4 dv-card to the hand (mode 0).
    #[test]
    fn would_leave_returns_green_under_card() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G4", "BT18-055"]));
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
            "AncientTroymon left (deleted)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-G4"),
            "the green ≤Lv4 dv-card returned to the hand"
        );
    }
}
