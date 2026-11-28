//! BT4-055 Leomon（レオモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beastkin], Vaccine.
//! Digivolve: cost 2 from a Lv.3 Green.
//! Effect: [When Digivolving] Suspend 1 of your opponent's Digimon with 3000 DP or less.
//! Inherited: (none)
//! Security: (none)
//!
//! A `[When Digivolving]` self-trigger that suspends one chosen opponent Digimon with effective DP
//! ≤ 3000 (`Filter::opponent_digimon().max_dp(3000)` — `max_dp` reads EFFECTIVE DP, A2). No
//! eligible target ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_055::SUSPEND_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-055",
    name: "レオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Suspend 1 of your opponent's Digimon with 3000 DP or less.",
            "【進化時】DP3000以下の相手のデジモン1体をレストさせる。",
            "【進化時】使對方1隻DP值3000以下的數碼寶貝休息。",
            "【进化时】将对方1只DP不高于3000的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(target) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().max_dp(3000),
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

    static BASE: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤3000 ⇒ targetable
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // >3000 ⇒ not targetable
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn suspends_small_opponent_on_digivolve() {
        let reg = Registry::new(vec![&CARD, &BASE, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-G3"]));
        g.players[0].hand = vec!["BT4-055".into()];
        g.players[1].battle.push(stack_of(10, &["T-SMALL"])); // 3000 ⇒ targetable
        g.players[1].battle.push(stack_of(11, &["T-BIG"])); // 5000 ⇒ not
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Only the 3000 Digimon (iid 10) is eligible ⇒ forced.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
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

    #[test]
    fn no_eligible_target_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-G3"]));
        g.players[0].hand = vec!["BT4-055".into()];
        g.players[1].battle.push(stack_of(11, &["T-BIG"])); // 5000 only
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
    }
}
