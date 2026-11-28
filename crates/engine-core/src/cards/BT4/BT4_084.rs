//! BT4-084 NeoDevimon（ネオデビモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Fallen Angel], Virus.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: [Opponent's Turn] When an opponent plays a Tamer, gain 3 memory.
//! Inherited: [Opponent's Turn] When an opponent's Tamer becomes suspended, gain 1 memory.
//! Security: (none)
//!
//! - effect[0] (M9, `When::WhenTamerPlayed`): the dedicated Tamer-play broadcast — gated to
//!   `[Opponent's Turn]` + the play was the OPPONENT's (`event.player != controller`) → gain 3
//!   memory. (The A4 `When::WhenPlayed` / `Event::AnyPlayed` family is Digimon-gated, so a Tamer
//!   never broadcasts it — hence the dedicated event.)
//! - inherited (`When::WhenSuspended`): the broadcast suspend trigger — gated to `[Opponent's Turn]`,
//!   the suspended card is the OPPONENT's (`owner != controller`) AND a Tamer (its top card's
//!   card_type) → gain 1 memory. Fired ONCE per actual unsuspended→suspended transition (§1-3-3),
//!   with simultaneous Tamer suspensions triggering once (Q1230); separate suspension timings
//!   each trigger independently. This is the carrying digivolution card's own inherited box.

use crate::cards::prelude::*;

fn on_opponent_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() == ctx.controller {
            return false; // [Opponent's Turn]
        }
        let &CardPlayFacts { player, .. } = play.receipt();
        if player == ctx.controller {
            return false; // "an OPPONENT plays a Tamer"
        }
        true
    })
}

fn on_opponent_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 3,
    }]))
}

fn inherited_on_opponent_tamer_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_tamer)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-084",
    name: "ネオデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent plays a Tamer, gain 3 memory.",
                "【相手のターン】相手のテイマーが登場したとき、メモリーを+3する。",
                "【對方回合】對方的馴獸師登場時，記憶體+3。",
                "【对方的回合】当对方的驯兽师登场时，内存值+3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Tamer becomes suspended, gain 1 memory.",
                "【相手のターン】相手のテイマーがレストしたとき、メモリーを+1する。",
                "【對方回合】對方的馴獸師休息時，記憶體+1。",
                "【对方的回合】当对方的驯兽师转换为休息状态时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_opponent_tamer_played_trigger)),
                run: |ctx| on_opponent_tamer_played(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_opponent_tamer_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A test option with two sequential self-Tamer suspensions at separate timings.
    fn suspend_own_tamers(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let ids: Vec<crate::InstanceRef> = ctx
            .game
            .battle(p)
            .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
            .map(|i| i.iid())
            .collect();
        Ok(crate::OutcomeData::Sequence(
            ids.into_iter()
                .map(|iid| crate::OpData::Suspend { iid })
                .collect(),
        ))
    }
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspender",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend_own_tamers(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M9: on the OPPONENT's turn, the opponent plays a Tamer → NeoDevimon's controller gains 3.
    #[test]
    fn gains_three_on_opponent_tamer_play() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.turn = 1; // p1's turn — they play the Tamer
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // 3 on p1's side
        g.players[0].battle.push(stack_of(1, &["BT4-084"])); // p0 has NeoDevimon
        g.players[1].hand = vec!["T-TMR".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            3,
            "gained 3 memory"
        );
    }

    // Negative: NeoDevimon's controller playing their OWN Tamer (on their turn) does not trigger.
    #[test]
    fn own_tamer_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["BT4-084"]));
        g.players[0].hand = vec!["T-TMR".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            0,
            "own play → no gain"
        );
    }

    // Two separate opponent-Tamer suspension timings each gain one memory.
    #[test]
    fn inherited_gains_one_for_each_separate_opponent_tamer_suspension() {
        let reg = Registry::new(vec![&CARD, &TAMER, &TOP5, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (opponent of p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -2;
        g.next_iid = 50;
        // p0 has a Digimon WITH NeoDevimon as a digivolution card (stack top = T-TOP5, so the
        // inherited NeoDevimon box is live as an under-card).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT4-084", "T-TOP5"]));
        // p1's two Tamers, currently unsuspended, + the suspender option in hand.
        g.players[1].battle.push(stack_of(20, &["T-TMR"]));
        g.players[1].battle.push(stack_of(21, &["T-TMR"]));
        g.players[1].hand = vec!["T-SUSP".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            2,
            "two separate suspension timings each gain one memory"
        );
    }
}
