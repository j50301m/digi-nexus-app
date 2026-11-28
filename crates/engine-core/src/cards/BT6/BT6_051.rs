//! BT6-051 Toropiamon（トロピアモン） — Green Digimon, Lv.5, DP 6000, play cost 5, Ultimate, [Vegetation], Virus.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [When Attacking] Suspend 1 of your opponent's Digimon with 5000 DP or less.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (`When::WhenAttacking`, `ActiveAt::Inherited`): a mandatory labelled
//! pick of 1 opponent Digimon with ≤ 5000 effective DP → `Op::Suspend`. `Filter::max_dp(5000)` reads
//! the EFFECTIVE DP (the target-side board read). No eligible target ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_051::SUSPEND_PICK;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(5000),
        false,
        &SUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-051",
    name: "トロピアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::VEGETATION],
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
            "[When Attacking] Suspend 1 of your opponent's Digimon with 5000 DP or less.",
            "【アタック時】DP5000以下の相手のデジモン1体をレストさせる。",
            "【攻擊時】使對方1隻DP值5000以下的數碼寶貝休息。",
            "【攻击时】将对方1只DP不高于5000的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static STRONG: CardDef = CardDef {
        number: "T-STRONG",
        name: "Strongmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [When Attacking]: suspend a ≤5000-DP opponent Digimon; a 6000-DP one is ineligible.
    // The attack targets the player.
    #[test]
    fn inherited_suspends_weak_opponent() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &WEAK, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Attacker carrier with Toropiamon buried (entered earlier → can attack).
        g.players[0].battle.push(inst(1, &["BT6-051", "T-CARRY"]));
        g.players[1].battle.push(inst(10, &["T-WEAK"])); // 5000 → eligible
        g.players[1].battle.push(inst(11, &["T-STRONG"])); // 6000 → not eligible
        g.players[1].security = vec!["T-WEAK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤5000 one"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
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
}
