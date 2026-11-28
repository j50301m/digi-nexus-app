//! BT1-066 Tentomon（テントモン） — Green Lv.3 Digimon, DP 2000, play cost 3, Rookie, [Insectoid], Vaccine.
//! Digivolve: Lv.2 Green: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking] Suspend 1 of your opponent's Digimon with 3000 DP or less.
//! Security: (none)
//!
//! Inherited TRIGGERED effect (`ActiveAt::Inherited`, `When::WhenAttacking`): when the Digimon
//! Tentomon sits under attacks, suspend 1 opponent Digimon whose EFFECTIVE DP is 3000 or less
//! (`Filter::opponent_digimon().max_dp(3000)`; mandatory if able).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_066::SUSPEND_PROMPT;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(3000),
        false,
        &SUSPEND_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        target.into_iter().map(|iid| Op::Suspend { iid }).collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-066",
    name: "テントモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Suspend 1 of your opponent's Digimon with 3000 DP or less.",
            "【アタック時】DP3000以下の相手のデジモン1体をレストさせる。",
            "【攻擊時】使對方1隻DP值3000以下的數碼寶貝休息。",
            "【攻击时】将对方1只DP不高于3000的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static STRONG: CardDef = CardDef {
        number: "T-STRONG",
        name: "Strongmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_when_attacking_suspends_a_weak_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP, &WEAK, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Tentomon as a digivolution card under a Lv.4 attacker (inherited box live).
        let mut atk = stack_of(1, &["BT1-066", "T-TOP"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-WEAK"])); // 3000 ≤ 3000 → eligible
        g.players[1].battle.push(stack_of(11, &["T-STRONG"])); // 5000 → not eligible
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // Only the weak one is a legal target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let weak = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("weak survives suspend");
        assert!(weak.suspended);
    }
}
