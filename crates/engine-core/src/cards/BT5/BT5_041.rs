//! BT5-041 Taomon（タオモン） — Yellow Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Wizard], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [Your Turn] All of your opponent's Security Digimon get -1000 DP.
//! Security: (none)
//!
//! Inherited W4 (`security_mods`): identical to BT5-038 — a `SecuritySide::Opponents` `SecurityMod`,
//! -1000 to all of the opponent's Security Digimon on YOUR turn. Continuous security-DP semantics
//! (Q1325/1326/1327: 0-DP security still battles / [Security] still fires / loses the reduction once
//! played) are the engine's `security_dp_bonus` behaviour.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-041",
    name: "タオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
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
    traits: &[crate::TypeTrait::WIZARD],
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

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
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
        g.players[0].battle = vec![inst(1, &["BT5-041", "T-HOST"])];
        g.players[1].security = vec!["T-S".into()]; // 4500 → 3500 after -1000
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
            "the 4000 attacker survives — the 4500 Security Digimon was debuffed to 3500"
        );
        assert!(c.players[1].security.is_empty());
    }
}
