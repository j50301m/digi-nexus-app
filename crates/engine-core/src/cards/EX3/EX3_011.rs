//! EX3-011 Lavogaritamon（ラヴォガリータモン） — digimon / red / Lv.5 / DP 7000 / play 8 / Ultimate / Virus / [Rock Dragon].
//! Digivolve: colors red·purple; cost 3; level 4.
//! Effect: 【登場時】DP5000以下の相手のデジモン1体を消滅させる。その後、自分の手札から、「栗原ヒナ」1枚をコストを支払わずに登場できる。
//! Inherited: 【お互いのターン】［ターンに1回］相手のデジモンが消滅したとき、このデジモンが【登場時】効果を持つなら、メモリー+1。
//! Security: (none)

use crate::card_query::catalog::ex3_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_011::DELETE_PICK;

fn is_hina(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 of your opponent's Digimon with 5000 DP or less."
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: t });
    }
    if ops.is_empty() {
        play_one_card_from_zones_step(ctx, &[Zone::Hand], is_hina)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            play_one_card_from_zones_step(ctx, &[Zone::Hand], is_hina)
        }))
    }
}

/// Inherited `[All Turns][Once Per Turn]`: a deletion gains memory while the carrier holds On Play.
fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.game.has_effect_timing(ctx.registry, &me, When::OnPlay) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-011",
    name: "ラヴォガリータモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ROCK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's Digimon with 5000 DP or less. Then, you may play 1 [Hina Kurihara] from your hand without paying the cost.",
                "【登場時】DP5000以下の相手のデジモン1体を消滅させる。その後、自分の手札から、「栗原ヒナ」1枚をコストを支払わずに登場できる。",
                "【登場時】消滅對方1隻DP值5000以下的數碼寶貝。之後，從我方手牌中，1張「栗原陽菜」不需耗費消耗值即可登場。",
                "【登场时】消灭对方1只DP不高于5000的数码宝贝。此后，可以从我方的手牌中，不支付费用登场1张“栗原阳菜”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon is deleted, if this Digimon has an [On Play] effect, gain 1 memory.",
                "【お互いのターン】［ターンに1回］相手のデジモンが消滅したとき、このデジモンが【登場時】効果を持つなら、メモリー+1。",
                "【雙方回合】［每回合1次］對方的數碼寶貝消滅時，若此數碼寶貝持有【登場時】效果，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的数码宝贝被消灭时，若此数码宝贝拥有【登场时】效果，内存值+1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-OM",
        name: "Oppmid",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Oppbig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A host WITH an [On Play] effect (for the inherited memory gate).
    static ONPLAY_HOST: CardDef = CardDef {
        number: "T-OPH",
        name: "OnPlayHost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that deletes an opponent's Digimon (drives OnAnyDeletion).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(t),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: delete a ≤5000 opp Digimon, then free-play Hina from hand.
    #[test]
    fn on_play_deletes_and_plays_hina() {
        let reg = Registry::new(vec![&CARD, &HINA, &OPP_MID, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX3-011".into(), "T-HINA".into()];
        g.players[1].battle.push(inst(10, &["T-OM"])); // 5000 → deletable
        g.players[1].battle.push(inst(11, &["T-OB"])); // 7000 → safe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "the delete resolves before the Hina gate"
                    );
                    e.answer_choice(Answer::Bool(true))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5000 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 7000 opp is safe"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-HINA".to_string()]),
            "Hina Kurihara was free-played from hand"
        );
    }

    // Inherited: an opponent's Digimon is deleted → the host (with an [On Play] effect) gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &ONPLAY_HOST, &DELETER, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        // Host = OnPlayHost over an EX3-011 digivolution card (carries the inherited box).
        g.players[0].battle.push(inst(1, &["EX3-011", "T-OPH"]));
        g.players[0].battle.push(inst(2, &["T-DEL"])); // deletes an opp Digimon
        g.players[1].battle.push(inst(10, &["T-OM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        assert_eq!(
            e.committed().memory,
            4,
            "the host has an [On Play] → +1 memory on the opp deletion"
        );
    }

    // Inherited negative: a host WITHOUT an [On Play] effect gains no memory.
    #[test]
    fn inherited_no_memory_without_on_play_host() {
        let reg = Registry::new(vec![&CARD, &DELETER, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        // Host = a plain filler top over EX3-011 (no [On Play] effect on the active top).
        g.players[0].battle.push(inst(1, &["EX3-011", "T-OM"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-OM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        assert_eq!(
            e.committed().memory,
            3,
            "no [On Play] host → no memory gain"
        );
    }
}
