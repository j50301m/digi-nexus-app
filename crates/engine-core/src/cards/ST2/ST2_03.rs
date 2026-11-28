//! ST2-03 Gabumon（ガブモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, [Reptile].
//! Digivolve: cost 0 from Lv.2 Blue.
//! Effect: (none)
//! Inherited: [When Attacking] Trash the digivolution card at the bottom of 1 of your
//!            opponent's Digimon with a level of 5 or less.
//! Security: (none)
//!
//! The inherited effect lives while Gabumon is a digivolution card under the attacking
//! Digimon (`ActiveAt::Inherited`). On its `[When Attacking]` it picks 1 opponent
//! Digimon (top level ≤ 5, §2-5 via `Filter::max_level`) and trashes that Digimon's
//! BOTTOM digivolution card (`Op::TrashBottomDigivolution`, the oldest card under the
//! top). No legal target ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st2_03::TRASH_BOTTOM_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "ST2-03",
    name: "ガブモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
            "[When Attacking] Trash the digivolution card at the bottom of 1 of your opponent's Digimon with a level of 5 or less.",
            "【アタック時】Lv.5以下の相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【攻擊時】從最下面廢除對方1隻Lv.5以下數碼寶貝的進化元1張。",
            "【攻击时】丢弃对方1只等级不高于Lv.5的数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().max_level(5),
                    false,
                    &TRASH_BOTTOM_PROMPT,
                )?;
                Ok(Outcome::Sequence(
                    target
                        .into_iter()
                        .map(|iid| Op::TrashBottomDigivolution {
                            iid,
                            count: Declared::Fixed(1),
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 top so Gabumon can sit as an inherited card and the stack reads as a
    // battle Digimon that can attack.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.2 Digi-Egg base (the bottom card that gets trashed).
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 top for the opponent's two-card stack (≤ 5 ⇒ a legal target).
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 top (> 5 ⇒ NOT a legal target — proves the max_level(5) gate).
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A plain Option in security — checked & trashed, no Security-Digimon battle, no win.
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn when_attacking_trashes_opponents_bottom_digivolution_card() {
        // p0's [Gabumon-inherited, Topmon-top] attacks the player; [When Attacking]
        // trashes the bottom (Eggmon) of p1's only Lv≤5 Digimon (Eggmon/Lv3mon stack).
        let reg = Registry::new(vec![&CARD, &TOP, &EGG, &LV3, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST2-03", "T-TOP"], false)); // attacker
        g.players[1]
            .battle
            .push(stack_of(2, &["T-EGG", "T-LV3"], true)); // trash-bottom target
        g.players[1].security = vec!["T-OPT".into()]; // 1 non-Digimon security → no win
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p1's only Lv≤5 Digimon (iid 2) is the forced trash-bottom target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-LV3"]); // bottom Eggmon removed
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // → trash
    }

    #[test]
    fn level_gate_spares_a_lv6_opponent() {
        // The only opponent Digimon is Lv.6 (> 5) ⇒ not a legal target; its stack is
        // untouched (the effect no-ops with no pick).
        let reg = Registry::new(vec![&CARD, &TOP, &EGG, &LV6, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST2-03", "T-TOP"], false));
        g.players[1]
            .battle
            .push(stack_of(2, &["T-EGG", "T-LV6"], true)); // Lv.6 ⇒ spared
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-EGG", "T-LV6"]); // untouched
    }
}
