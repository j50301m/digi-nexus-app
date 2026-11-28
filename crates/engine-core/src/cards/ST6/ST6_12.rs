//! ST6-12 VenomMyotismon（ヴェノムヴァンデモン） — Purple Digimon, Lv.6, DP 11000, play cost 10, Mega, [Dark Animal], Virus.
//! Digivolve: cost 3 from a Lv.5 Purple.
//! Effect: [When Digivolving] Up to 2 of your Digimon gain ＜Retaliation＞ (When this Digimon is
//!   deleted after losing a battle, delete the Digimon it was battling) until the end of your
//!   opponent's next turn.
//! Inherited: (none)  /  Security: (none)
//!
//! `[When Digivolving]` grants ＜Retaliation＞ (§16-13) to up to two chosen friendly Digimon for
//! the A3 "until end of opponent's next turn" window (`Op::GrantKeyword{Kw::Retaliation}`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st6_12::RETALIATION_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST6-12",
    name: "ヴェノムヴァンデモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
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
    traits: &[crate::TypeTrait::DARK_ANIMAL],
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
            "[When Digivolving] Up to 2 of your Digimon gain ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was battling) until the end of your opponent's next turn.",
            "【進化時】次の相手のターン終了時まで、自分のデジモン2体までは≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）を得る。",
            "【進化時】在下一個對方回合結束前，我方至多2隻數碼寶貝獲得《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）。",
            "【进化时】直到下个对方的回合结束时为止，我方的最多2只数码宝贝获得《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）效果。",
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
                let targets =
                    ctx.pick_digimons_prompt(Filter::your_digimon(), 0, 2, &RETALIATION_PICK)?;
                if targets.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets,
                    keyword: Kw::Retaliation,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn when_digivolving_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &LV5, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-LV5"], false));
        g.players[0].battle.push(stack_of(2, &["T-SML"], false));
        g.players[0].hand.push("ST6-12".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1, 2])), StepResult::Idle);
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 1, Property::Retaliation));
        assert!(crate::has_keyword(c, &reg, 2, Property::Retaliation));
    }

    #[test]
    fn granted_retaliation_kills_the_battle_winner() {
        // End-to-end §16-13: a granted-<Retaliation> Digimon that loses a battle deletes the
        // Digimon it was battling.
        let reg = Registry::new(vec![&CARD, &LV5, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-LV5"], false)); // digivolve source
        g.players[0].battle.push(stack_of(2, &["T-SML"], false)); // 3000 ally → grant target
        g.players[1].battle.push(stack_of(3, &["T-BIG"], true)); // 5000 suspended
        g.players[0].hand.push("ST6-12".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // grant to the 3000 ally
        // The 3000 ally attacks the 5000 Digimon: it loses (deleted) but <Retaliation> deletes
        // the 5000 winner.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2)); // ally lost the battle
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 3)); // but retaliated, killing the winner
    }
}
