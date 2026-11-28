//! ST3-04 Patamon（パタモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Mammal].
//! Digivolve: cost 0 from a Lv.2 Yellow.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon is deleted by
//!            dropping to 0 DP, gain 1 memory.
//! Security: (none)
//!
//! M1: same reactive trigger as ST3-01 Tokomon (`When::OnAnyDeletion`, `ActiveAt::
//! Inherited`, scoped to an opponent's Digimon dropping to 0 DP on your turn), but the
//! effect gains the carrier's controller 1 memory instead of buffing DP.

use crate::cards::prelude::*;

/// True when the just-resolved deletion is an opponent's Digimon dropping to 0 DP on the
/// listener's own turn — the scope of Patamon's inherited trigger.
fn opponent_dropped_to_zero(ctx: &Ctx) -> bool {
    ctx.event
        .deletions()
        .iter()
        .any(|m| m.cause == Cause::DpZero && m.owner != ctx.controller)
        && ctx.game.turn() == ctx.controller
}

pub static CARD: CardDef = CardDef {
    number: "ST3-04",
    name: "パタモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】[每回合1次]",
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an opponent's Digimon is deleted by dropping to 0 DP, gain 1 memory.",
            "【自分のターン】[ターンに1回]相手のデジモンがDPが0になって消滅したとき、メモリーを+1する。",
            "【我方回合】[每回合1次]對方的數碼寶貝DP值變成0後消滅時，記憶體+1。",
            "【我方的回合】［每回合1次］当对方的数码宝贝DP变为0被消灭时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if opponent_dropped_to_zero(ctx) {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn drop_to_zero(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::ModifyDp {
                    iid: ctx.game.test_reference(iid),
                    delta: -3000,
                    duration: crate::DurationData::ThisTurn,
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static DPKILL: CardDef = CardDef {
        number: "T-DPK",
        name: "DpKillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| drop_to_zero(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_1_memory_when_opponent_drops_to_zero_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &DPKILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // p0 side
        g.players[0].battle.push(stack_of(1, &["ST3-04", "T-CARR"])); // Patamon under carrier
        g.players[0].hand = vec!["T-DPK".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only opponent Digimon (iid 10) is the forced -3000 target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // victim deleted (Dp→0)
        assert_eq!(e.committed().memory, 4); // +1 memory from M1 (3 → 4)
    }

    /// Yellow Option [Main]: drop 1 Digimon (ANY side) with DP ≤ 3000 by 3000 — lets the
    /// non-turn player kill its OWN Digimon to test Patamon's [Your Turn] gate.
    fn drop_any_small(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::any_digimon().max_dp(3000), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::ModifyDp {
                    iid: ctx.game.test_reference(iid),
                    delta: -3000,
                    duration: crate::DurationData::ThisTurn,
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static ANYKILL: CardDef = CardDef {
        number: "T-ANY",
        name: "Anykillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| drop_any_small(ctx),
        })],
        ..CardDef::EMPTY
    };
    static YTAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Ytamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn no_memory_on_opponents_turn() {
        // [Your Turn] gate: an opponent's Digimon dropping to 0 on the OPPONENT's turn gives
        // Patamon's carrier no memory. p1 drops its OWN 3000 Digimon on its turn (the
        // carrier's 4000 top is excluded by max_dp(3000)).
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &ANYKILL, &YTAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.players[0].battle.push(stack_of(1, &["ST3-04", "T-CARR"])); // p0 carrier
        g.players[1].battle.push(stack_of(10, &["T-VICT"])); // p1's own 3000 victim
        g.players[1].battle.push(stack_of(11, &["T-YTMR"])); // p1 Yellow source
        g.players[1].hand = vec!["T-ANY".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only the ≤3000 victim (iid 10) is eligible ⇒ forced target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10)); // victim gone
        assert_eq!(e.committed().memory, -3); // unchanged (not Patamon-controller's turn)
    }

    #[test]
    fn digivolves_from_yellow_lv2_for_cost_zero() {
        static EGG: CardDef = CardDef {
            number: "T-YEGG",
            name: "Yeggmon",
            card_type: CardType::DigiEgg,
            colors: &[Color::Yellow],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-YEGG"]));
        g.players[0].hand = vec!["ST3-04".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-YEGG", "ST3-04"]
        );
    }
}
