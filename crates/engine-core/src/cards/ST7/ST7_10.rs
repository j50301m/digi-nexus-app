//! ST7-10 ShineGreymon（シャイングレイモン） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Light Dragon].
//! Digivolve: cost 4 from a Lv.5 Red.
//! Effect: ＜Security Attack +1＞ ＜Piercing＞
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla two-keyword Mega: both `<Security Attack +1>` (§16-4, +1 security card checked)
//! and `<Piercing>` (§16-7, on deleting its battle target and surviving, it checks security)
//! are fixed engine-defined `Property` icons — no custom `run`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST7-10",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    properties: &[Property::SecurityAttack(1), Property::Piercing],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TARGET: CardDef = CardDef {
        number: "T-TGT",
        name: "ターゲットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    /// `<Piercing>` + `<Security Attack +1>` together: ShineGreymon deletes its battle
    /// target, survives, then pierces — checking 1 + 1 = 2 security cards.
    #[test]
    fn piercing_checks_two_security_after_winning_a_battle() {
        let reg = Registry::new(vec![&CARD, &TARGET, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-10"], false)); // 12000 attacker
        g.players[1].battle.push(stack_of(10, &["T-TGT"], true)); // suspended 1000 target
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()]; // 2 cards
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // target deleted
        assert_eq!(c.players[1].security.len(), 0); // SecAttack+1 ⇒ both pierced
        // both security cards trashed (the deleted battle target is also in trash, so check
        // the security cards specifically rather than the total trash count).
        assert_eq!(
            c.players[1]
                .trash
                .iter()
                .filter(|c| c.as_str() == "T-SEC")
                .count(),
            2
        );
    }
}
