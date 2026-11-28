//! ST2-06 Garurumon（ガルルモン） — Blue Digimon, Lv.4, DP 4000, play cost 5, [Beast].
//! Digivolve: cost 2 from Lv.3 Blue.
//! Effect: (none)
//! Inherited: [When Attacking] Trash the digivolution card at the bottom of 1 of your
//!            opponent's Digimon.
//! Security: (none)
//!
//! Like ST2-03 but with no level cap on the target: pick any 1 opponent Digimon and
//! trash its bottom digivolution card (`Op::TrashBottomDigivolution`). Inherited box.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st2_06::TRASH_BOTTOM_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "ST2-06",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEAST],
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
            "[When Attacking] Trash the digivolution card at the bottom of 1 of your opponent's Digimon.",
            "【アタック時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元1張。",
            "【攻击时】丢弃对方1只数码宝贝最下方的1张进化源。",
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
                    Filter::opponent_digimon(),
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

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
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
    fn trashes_bottom_of_any_level_opponent() {
        // No level cap: even a Lv.6 opponent loses its bottom digivolution card.
        let reg = Registry::new(vec![&CARD, &EGG, &LV6, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // attacker: a Lv.6 top above the inherited Garurumon (printed DP so it can attack).
        g.players[0]
            .battle
            .push(stack_of(1, &["ST2-06", "T-LV6"], false));
        g.players[1]
            .battle
            .push(stack_of(2, &["T-EGG", "T-LV6"], true)); // Lv.6 target
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p1's only Digimon (iid 2) is the forced trash-bottom target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-LV6"]); // Eggmon trashed
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
    }
}
