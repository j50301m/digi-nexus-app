//! BT5-038 Kyubimon（キュウビモン） — Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Mysterious Beast],
//! Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] All of your opponent's Security Digimon get -1000 DP.
//! Security: (none)
//!
//! Inherited W4 (`security_mods`): a `SecuritySide::Opponents` `SecurityMod` — on YOUR turn the
//! opponent's Security Digimon get -1000 DP (weakening the security you attack into). Continuous
//! security-DP semantics (Q1322/1323/1324: a 0-DP Security Digimon still battles / its [Security]
//! still fires / loses the reduction once played) are the engine's `security_dp_bonus` behaviour —
//! the modifier applies only in the §13-1-8-3 Security-Digimon battle, never to a field instance.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-038",
    name: "キュウビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -1000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 4000-DP host with Kyubimon buried (so the INHERITED W4 debuff is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A 4500-DP Security Digimon — without the -1000 debuff it would beat the 4000 attacker.
    static SEC: CardDef = CardDef {
        number: "T-S",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4500),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT5-038", "T-HOST"])]; // Kyubimon inherited under a 4000 top
        g.players[1].security = vec!["T-S".into()]; // 4500 Security Digimon → 3500 after -1000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker survives — W4 debuffed the 4500 Security Digimon to 3500"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked/trashed"
        );
    }
}
