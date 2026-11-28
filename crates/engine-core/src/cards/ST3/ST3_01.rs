//! ST3-01 Tokomon（トコモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (none — Digi-Egg)
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon is deleted by
//!            dropping to 0 DP, this Digimon gets +1000 DP for the turn.
//! Security: (none)
//!
//! References: §17-1-3-1.

use crate::cards::prelude::*;

/// True when the just-resolved deletion is an opponent's Digimon dropping to 0 DP on the
/// listener's own turn — the scope of Tokomon's inherited trigger.
fn opponent_dropped_to_zero(ctx: &Ctx) -> bool {
    ctx.event
        .deletions()
        .iter()
        .any(|m| m.cause == Cause::DpZero && m.owner != ctx.controller)
        && ctx.game.turn() == ctx.controller
}

pub static CARD: CardDef = CardDef {
    number: "ST3-01",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an opponent's Digimon is deleted by dropping to 0 DP, this Digimon gets +1000 DP for the turn.",
            "【自分のターン】[ターンに1回]相手のデジモンがDPが0になって消滅したとき、このターンの間、このデジモンのDPを+1000する。",
            "【我方回合】［每回合1次］對方的數碼寶貝DP值變成0後消滅時，在這個回合，此數碼寶貝的DP值+1000。",
            "【我方的回合】［每回合1次］当对方的数码宝贝DP变为0被消灭时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| match ctx.self_iid.clone() {
                Some(iid) if opponent_dropped_to_zero(ctx) => {
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid,
                        delta: 1000,
                        duration: Duration::ThisTurn,
                    }]))
                }
                _ => Ok(Outcome::Nothing),
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Yellow Lv.3 carrier (sits on top of Tokomon) that also satisfies the §4-22 color
    // requirement for the Yellow test Options below.
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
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
    /// Yellow Option [Main]: reduce 1 opponent Digimon by 3000 DP (drops a 3000 to 0 ⇒ a
    /// §17-1-3-1 DpZero deletion).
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
    /// Yellow Option [Main]: directly `[Delete]` 1 opponent Digimon (Cause::Effect — NOT a
    /// DP→0 deletion). Proves Tokomon's trigger keys on the DP→0 route only.
    fn delete_one(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static EFFKILL: CardDef = CardDef {
        number: "T-EFK",
        name: "EffKillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }
    fn setup(opt: &'static CardDef) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, opt]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // keep memory on p0's side so the turn doesn't end mid-test
        g.players[0].battle.push(stack_of(1, &["ST3-01", "T-CARR"])); // Tokomon under Carrier
        g.players[1].battle.push(stack_of(10, &["T-VICT"])); // 3000 victim
        (reg, g)
    }

    #[test]
    fn carrier_gains_1000_when_opponent_drops_to_zero_on_your_turn() {
        let (reg, mut g) = setup(&DPKILL);
        g.players[0].hand = vec!["T-DPK".into()];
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
        assert!(has_dp_buff(&e.committed().players[0].battle[0], 1000)); // M1 applied +1000
    }

    #[test]
    fn no_bonus_when_opponent_deleted_by_effect_not_dp() {
        // "by dropping to 0 DP" excludes a `[Delete]` effect (Cause::Effect): the victim
        // dies but Tokomon's trigger must NOT fire.
        let (reg, mut g) = setup(&EFFKILL);
        g.players[0].hand = vec!["T-EFK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only opponent Digimon (iid 10) is the forced [Delete] target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // victim deleted by effect
        assert!(!has_dp_buff(&e.committed().players[0].battle[0], 1000)); // NO bonus
    }

    /// Yellow Option [Main]: reduce EXACTLY 2 opponent Digimon by 3000 each (forced when
    /// exactly 2 exist) — to delete two at once in one rule-check sweep.
    fn drop_two(ctx: &Ctx) -> RunResult {
        let ts = ctx.pick_digimons(crate::FilterData::opponent_digimon(), 2, 2)?;
        Ok(crate::OutcomeData::Sequence(
            ts.into_iter()
                .map(|iid| crate::OpData::ModifyDp {
                    iid: ctx.game.test_reference(iid),
                    delta: -3000,
                    duration: crate::DurationData::ThisTurn,
                })
                .collect(),
        ))
    }
    static MULTIKILL: CardDef = CardDef {
        number: "T-MUL",
        name: "Multikillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| drop_two(ctx),
        })],
        ..CardDef::EMPTY
    };
    /// Yellow Option [Main]: drop 1 Digimon (ANY side) with DP ≤ 3000 by 3000 — lets the
    /// non-turn player kill its OWN (the carrier's-opponent) Digimon to test the [Your Turn]
    /// gate; the carrier's 4000 top is excluded by `max_dp(3000)`.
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

    fn count_dp_buff(inst: &Instance, delta: i32) -> usize {
        inst.buffs()
            .iter()
            .filter(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
            .count()
    }

    #[test]
    fn once_per_turn_caps_bonus_at_one() {
        // [Once Per Turn]: two opponent Digimon dropping to 0 in one sweep give the carrier
        // +1000 ONCE, not twice.
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &MULTIKILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST3-01", "T-CARR"]));
        g.players[0].hand = vec!["T-MUL".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"]));
        g.players[1].battle.push(stack_of(11, &["T-VICT"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Exactly 2 opponent Digimon (iids 10, 11) are the forced -3000 targets.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // both victims deleted
        assert_eq!(count_dp_buff(&e.committed().players[0].battle[0], 1000), 1);
        // once only
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        // [Your Turn] gate: an opponent's Digimon dropping to 0 on the OPPONENT's turn does
        // NOT trigger Tokomon. p1 (non-turn-owner of the carrier) drops its OWN 3000 Digimon
        // on its turn; the carrier's 4000 top is excluded by the killer's max_dp(3000).
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &ANYKILL, &YTAMER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // keep memory on p1's side
        g.players[0].battle.push(stack_of(1, &["ST3-01", "T-CARR"])); // p0 carrier
        g.players[1].battle.push(stack_of(10, &["T-VICT"])); // p1's own 3000 victim
        g.players[1].battle.push(stack_of(11, &["T-YTMR"])); // p1 Yellow source (§4-22)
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
        assert!(!has_dp_buff(&e.committed().players[0].battle[0], 1000)); // NO bonus (not your turn)
    }
}
