//! BT23-023 Whamon（ホエーモン） — Digimon / Blue / Lv.5 / DP 9000 / play 9 / Ultimate / Vaccine /
//!   [Sea Animal][CS].
//! Digivolve: Blue Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3.
//! [Effect]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 level 4 or lower blue or [CS] trait Digimon card from its
//!     digivolution cards without paying the cost.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 level 4 or lower blue or [CS] trait Digimon card from its
//!     digivolution cards without paying the cost.
//! [Security] (none)
//! Q&A: Q5244/Q5245 — the playable card is "1 level-4-or-lower BLUE Digimon card OR 1
//!   level-4-or-lower [CS]-trait Digimon card" (the Lv.≤4 bound applies to both halves).
//!
//! References: §15-14-1, §15-8-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_023::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_023::PLAY_PICK;

/// Q5244/Q5245: a Lv.4-or-lower Digimon card that is blue OR has the [CS] trait.
fn le4_blue_or_cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (d.printed_colors().contains(&Color::Blue)
            || crate::card_query::catalog::bt23_023::TRAIT_EXACT_1.matches(&d))
}

/// Shared printed + inherited `[All Turns][OPT]` `When::WouldLeaveSelf` body: on a leave NOT caused
/// by your own effects, optionally play 1 Lv.≤4 blue-or-[CS] Digimon under-card for free.
fn would_leave_play_under(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // self-keyed, but guard anyway
    }
    // "other than by your effects" — your own effect causing the leave does NOT fire this.
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| le4_blue_or_cs_digimon(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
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
    number: "BT23-023",
    name: "ホエーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SEA_ANIMAL, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 level 4 or lower blue or [CS] trait Digimon card from its digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、Lv.4以下の、特徴に「CS」を持つか青のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張Lv.4以下、擁有「CS」特徵或藍色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4，且拥有“CS”特征或蓝色的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 level 4 or lower blue or [CS] trait Digimon card from its digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、Lv.4以下の、特徴に「CS」を持つか青のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張Lv.4以下、擁有「CS」特徵或藍色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4，且拥有“CS”特征或蓝色的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_under(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static B4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPSRC: CardDef = CardDef {
        number: "T-OSRC",
        name: "OppSourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A red Option that deletes 1 OPPONENT Digimon (an opponent-effect leave for p0's Whamon).
    fn del_opp(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_opp(ctx),
        })],
        ..CardDef::EMPTY
    };
    // A blue Option that deletes 1 of YOUR OWN Digimon (a "by your effects" leave).
    fn del_own(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static SELF_DELETER: CardDef = CardDef {
        number: "T-SDEL",
        name: "SelfDeleter",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_own(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"水棲哺乳類型")
        );
    }

    // An OPPONENT-effect deletion (not "by your effects") → play the blue Lv.4 under-card free.
    #[test]
    fn opponent_effect_leave_plays_under_card() {
        let reg = Registry::new(vec![&CARD, &B4, &OPPSRC, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their Option deletes Whamon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // memory on p1's side
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4", "BT23-023"])); // Whamon over a blue Lv.4
        g.players[1].battle.push(inst(20, &["T-OSRC"])); // §4-22 red colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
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
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Whamon still left (the observer does NOT prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B4")),
            "the blue Lv.4 under-card was played for free before the leave"
        );
    }

    // Inherited box: Whamon buried in a stack whose whole instance is deleted by the OPPONENT's
    // effect → play the blue Lv.4 under-card (also below Whamon in the same stack) for free.
    #[test]
    fn inherited_would_leave_plays_under_card_when_buried() {
        static TOPCARD: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &B4, &TOPCARD, &OPPSRC, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their Option deletes the carrier
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // memory on p1's side
        g.next_iid = 40;
        // Whamon buried under TOPCARD, with the blue Lv.4 further below Whamon.
        g.players[0]
            .battle
            .push(inst(1, &["T-B4", "BT23-023", "T-TOP"]));
        g.players[1].battle.push(inst(20, &["T-OSRC"])); // §4-22 red colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "the carrier still left (the observer does NOT prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B4")),
            "the blue Lv.4 under-card was played for free before the leave"
        );
    }

    // A leave caused by YOUR OWN effect does NOT fire the box.
    #[test]
    fn own_effect_leave_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &B4, &SELF_DELETER]);
        let mut g = Game::new();
        g.turn = 0; // your own turn — your Option deletes your Whamon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4", "BT23-023"]));
        g.players[0].hand = vec!["T-SDEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Whamon deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B4")),
            "no rescue — the leave was caused by your own effect"
        );
    }
}
