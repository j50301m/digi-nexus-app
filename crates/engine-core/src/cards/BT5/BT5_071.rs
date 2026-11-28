//! BT5-071 Guilmon（ギルモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Deletion] If this card was deleted by an effect, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! M1 (`When::OnDeletion`, self-trigger): "If this card was deleted by an effect" gates strictly on
//! the `Event::Deleted` `cause.is_effect()`. Q1348: a DP-reduced-to-0 deletion is a §17-1-3-1
//! RULE deletion (`Cause::DpZero`), NOT "deleted by an effect" — and a battle loss (`Cause::Battle`)
//! is likewise excluded; direct effects and Overclock qualify → `Op::GainMemory
//! { +1 }` for the controller.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-071",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If this card was deleted by an effect, gain 1 memory.",
            "【消滅時】効果で消滅したとき、メモリーを+1する。",
            "【消滅時】因效果而消滅時，記憶體+1。",
            "【消灭时】当因效果被消灭时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // "deleted BY AN EFFECT" — direct effect or Overclock (not Battle, not DpZero / Q1348).
                match ctx.event.single_deletion() {
                    Some(Deletion { cause, .. }) if cause.is_effect() => {
                        Ok(Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }]))
                    }
                    _ => Ok(Outcome::Nothing),
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A red Option [Main]: directly [Delete] 1 opponent Digimon (Cause::Effect).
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
        name: "Effkillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };
    // A red Option [Main]: reduce 1 opponent Digimon by 3000 DP (drops a 2000 to 0 ⇒ DpZero).
    fn drop_dp(ctx: &Ctx) -> RunResult {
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
        name: "Dpkillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| drop_dp(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // p0 controls Guilmon; p1 uses an effect to delete it ⇒ +1 memory to p0.
    #[test]
    fn gains_memory_when_deleted_by_effect() {
        let reg = Registry::new(vec![&CARD, &BIG, &EFFKILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 acts), p0 owns Guilmon
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // keep memory on p1's side so the turn doesn't end
        g.players[0].battle.push(stack_of(1, &["BT5-071"])); // p0's Guilmon
        g.players[1].battle.push(stack_of(11, &["T-BIG"])); // p1 red source (§4-22)
        g.players[1].hand = vec!["T-EFK".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // delete Guilmon
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Guilmon deleted
        assert_eq!(
            crate::memory_from(c, 0) - before,
            1,
            "+1 memory to Guilmon's controller"
        );
    }

    // DpZero deletion (DP reduced to 0) is a RULE deletion, NOT "by an effect" (Q1348) ⇒ no memory.
    #[test]
    fn no_memory_when_deleted_by_dp_zero() {
        let reg = Registry::new(vec![&CARD, &BIG, &DPKILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.players[0].battle.push(stack_of(1, &["BT5-071"])); // 2000 DP
        g.players[1].battle.push(stack_of(11, &["T-BIG"]));
        g.players[1].hand = vec!["T-DPK".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // -3000 → 0 DP → deleted
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // deleted by DpZero
        assert_eq!(
            crate::memory_from(c, 0) - before,
            0,
            "DpZero is not 'by an effect' (Q1348)"
        );
    }
}
