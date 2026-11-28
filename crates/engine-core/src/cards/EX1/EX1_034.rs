//! EX1-034 Palmon（パルモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Vegetation].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect]
//!   [On Deletion] Suspend 1 of your opponent's Digimon with 5000 DP or less.
//! Inherited / Security: (none)
//!
//! - `[On Deletion]` (`When::OnDeletion`, self-trigger — fires as Palmon itself leaves): pick 1
//!   opponent Digimon with EFFECTIVE DP ≤ 5000 (`Filter::opponent_digimon().max_dp(5000)`, reads
//!   effective DP) and suspend it (`Op::Suspend`). No eligible target ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_034::SUSPEND_PICK;

pub static CARD: CardDef = CardDef {
    number: "EX1-034",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Suspend 1 of your opponent's Digimon with 5000 DP or less.",
            "【消滅時】DP5000以下の相手のデジモン1体をレストさせる。",
            "【消滅時】使對方1隻DP值5000以下的數碼寶貝休息。",
            "【消灭时】将对方1只DP不高于5000的数码宝贝转换为休息状态。",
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
                let Some(target) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().max_dp(5000),
                    false,
                    &SUSPEND_PICK,
                )?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤5000 ⇒ targetable
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000), // >5000 ⇒ not targetable
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p1 [Main] option that deletes Palmon (iid 1) — drives the [On Deletion] trigger.
    fn del_palmon(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(1),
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
            run: |ctx| del_palmon(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: Palmon deleted by an opponent effect suspends a ≤5000 opponent Digimon (only
    // the ≤5000 one is eligible ⇒ forced).
    #[test]
    fn on_deletion_suspends_small_opponent() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-034"])); // Palmon (p0)
        g.players[1].battle.push(inst(10, &["T-SMALL"])); // 5000 ⇒ targetable
        g.players[1].battle.push(inst(11, &["T-BIG"])); // 7000 ⇒ not
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Palmon deleted"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
    }

    // No eligible (≤5000) opponent Digimon ⇒ the trigger does nothing.
    #[test]
    fn on_deletion_no_eligible_target() {
        let reg = Registry::new(vec![&CARD, &BIG, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-034"]));
        g.players[1].battle.push(inst(11, &["T-BIG"])); // 7000 only
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
    }
}
