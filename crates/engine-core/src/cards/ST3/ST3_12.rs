//! ST3-12 T.K. Takaishi（高石タケル） — Yellow Tamer, play cost 2.
//! Effect: [Opponent's Turn] All of your Security Digimon get +2000 DP.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! M2: "[Opponent's Turn] all of your Security Digimon get +2000 DP" is a CONTINUOUS
//! buff (active while T.K. is in play), so it is a `CardDef::security_mods` entry read
//! inside `Sim::security_dp_bonus` during a §13-1-8-3 Security-Digimon battle — NOT the
//! one-shot `Op::ModifySecurityDp` (which would only buff the stack once). `OpponentTurn`
//! is faithful to the printed `[Opponent's Turn]`; a player's own Security Digimon only
//! ever battle on the opponent's turn, so it is exactly the window security checks occur.
//!
//! [Security] (A4): the revealed card plays itself onto its owner's field for free via
//! `Op::PlayThisSecurityCard` (same as ST1-12 Tai Kamiya), suppressing the §13-1-8-4 trash.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST3-12",
    name: "高石タケル",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-play",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] Play this card without paying its memory cost.",
            "【セキュリティ】このカードをコストを支払わずに登場させる。",
            "【安全區】不需耗費消耗值即可登場。",
            "【安防】不支付费用登场此卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
        },
    )],
    // [Opponent's Turn] All of your Security Digimon get +2000 DP.
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        side: SecuritySide::Yours,
        apply: |_| 2000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    // NOTE: the `[Opponent's Turn]` gate (`TurnScope::OpponentTurn`) is faithful to the
    // printed text but has no observable negative test: a player's Security Digimon are
    // only ever battled on the opponent's turn (only the turn player attacks, and an
    // attack on the player checks the DEFENDER's security), so the buff window and the
    // gate window coincide. There is no legal line of play that checks a player's own
    // security on their own turn, so `OpponentTurn` vs `Always` is gameplay-equivalent
    // here and a "no bonus on your own turn" case cannot be driven through the engine.
    use super::*;

    static ATKR: CardDef = CardDef {
        number: "T-ATKR",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // beats a bare 3000 SD; loses to 3000+2000 = 5000
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECD: CardDef = CardDef {
        number: "T-SECD",
        name: "Secdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn security_digimon_get_2000_on_opponents_turn() {
        // M2: with T.K. in play, on p1's (the opponent's) turn p1 attacks p0; the revealed
        // 3000 Security Digimon reads as 5000 (+2000) and beats the 4000 checker → checker
        // deleted. Without M2 it would be 3000 < 4000 and the checker would survive.
        let reg = Registry::new(vec![&CARD, &ATKR, &SECD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (relative to p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(9, "ST3-12")); // T.K. in play
        g.players[0].security = vec!["T-SECD".into()]; // p0's 3000 Security Digimon
        g.players[1].battle.push(on_field(1, "T-ATKR")); // p1's 4000 checker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // checker deleted by 5000 SD
        assert!(e.committed().players[0].security.is_empty()); // SD trashed by the check
    }

    #[test]
    fn no_security_bonus_without_tk_in_play() {
        // Control: same board WITHOUT T.K. → the 3000 SD loses to the 4000 checker, which
        // survives (proves the +2000 comes from T.K.'s continuous buff, not elsewhere).
        let reg = Registry::new(vec![&CARD, &ATKR, &SECD]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].security = vec!["T-SECD".into()];
        g.players[1].battle.push(on_field(1, "T-ATKR"));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(e.committed().players[1].battle.len(), 1); // checker survives (3000 < 4000)
    }

    #[test]
    fn security_plays_tk_for_free_onto_defenders_field() {
        // A4: p0 attacks the player; the revealed [Security] T.K. plays itself onto p1's
        // field as a Tamer (free) and is NOT trashed.
        let reg = Registry::new(vec![&CARD, &SECD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-SECD")); // a Yellow attacker
        g.players[1].security = vec!["ST3-12".into()]; // T.K. in p1's security
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(e.committed().players[1].security.is_empty()); // checked
        assert!(e.committed().players[1].trash.is_empty()); // NOT trashed (A4 played it)
        assert_eq!(e.committed().players[1].battle.len(), 1); // T.K. placed as a Tamer
    }
}
