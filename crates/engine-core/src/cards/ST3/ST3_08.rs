//! ST3-08 MagnaAngemon（ホーリーエンジェモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Archangel].
//! Digivolve: cost 3 from a Lv.4 Yellow.
//! Effect: (none)
//! Inherited: [When Attacking] 1 of your opponent's Digimon gets -1000 DP for the turn.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (`ActiveAt::Inherited`): choose 1 opponent Digimon, -1000
//! DP `ThisTurn`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st3_08::DEBUFF_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "ST3-08",
    name: "ホーリーエンジェモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::ARCHANGEL],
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
            "[When Attacking] 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【アタック時】このターンの間、相手のデジモン1体のDPを-1000する。",
            "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-1000。",
            "【攻击时】本回合中，对方1只数码宝贝的DP-1000。",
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
                Ok(
                    match ctx.pick_digimon_prompt(
                        Filter::opponent_digimon(),
                        false,
                        &DEBUFF_PROMPT,
                    )? {
                        Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: -1000,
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

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_when_attacking_debuffs_one_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST3-08", "T-TOP"])); // MagnaAngemon inherited
        g.players[1].battle.push(stack_of(10, &["T-FOE"])); // the lone (forced) -1000 target
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // The lone opponent Digimon (iid 10) is the forced -1000 target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            e.committed().players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-1000)))
        );
    }
}
