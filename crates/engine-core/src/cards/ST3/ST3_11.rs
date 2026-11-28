//! ST3-11 Seraphimon（セラフィモン） — Yellow Digimon, Lv.6, DP 10000, play cost 12, Mega,
//! [Seraph]/[Three Great Angels].
//! Digivolve: cost 4 from a Lv.5 Yellow.
//! Effect: [When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[When Attacking]` (`ActiveAt::Top`): choose 1 opponent Digimon, -4000 DP
//! `ThisTurn`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st3_11::DEBUFF_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "ST3-11",
    name: "セラフィモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::SERAPH,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.",
            "【アタック時】このターンの間、相手のデジモン1体のDPを-4000する。",
            "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-4000。",
            "【攻击时】本回合中，对方1只数码宝贝的DP-4000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        Filter::opponent_digimon(),
                        false,
                        &DEBUFF_PROMPT,
                    )? {
                        Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: -4000,
                            duration: Duration::ThisTurn,
                        }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // 4000 → 0 → deleted by the rule check
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn when_attacking_minus4000_deletes_a_4000_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "ST3-11"));
        g.players[1].battle.push(on_field(10, "T-FOE")); // forced -4000 target → 0 → deleted
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // The lone opponent Digimon (iid 10) is the forced -4000 target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // -4000 dropped it to 0 → deleted
    }
}
