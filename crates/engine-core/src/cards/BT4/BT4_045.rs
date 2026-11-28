//! BT4-045 Maycrackmon（メイクラックモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Beastkin], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Yellow.
//! Effect: [Opponent's Turn] While you have 3 or fewer security cards, all of your Security
//!         Digimon get +4000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! A CONTINUOUS Security-Digimon buff (active while Maycrackmon is in play), so a
//! `CardDef::security_mods` entry read inside `Sim::security_dp_bonus` during a §13-1-8-3
//! Security-Digimon battle — NOT the one-shot `Op::ModifySecurityDp`. `turn: OpponentTurn`
//! mirrors the printed `[Opponent's Turn]`; the `apply` reads the LIVE security count, so the
//! "3 or fewer" condition is recomputed each read (the buff vanishes the moment the count rises
//! above 3). `side: Yours` — the source controller's own Security Digimon. The `apply` reads
//! the source CONTROLLER's security count (via `PersistentCtx::controller`), the same player
//! whose Security Digimon are buffed.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-045",
    name: "メイクラックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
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
    traits: &[crate::TypeTrait::BEASTKIN],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        side: SecuritySide::Yours,
        apply: |pctx| {
            // "While you have 3 or fewer security cards" — live count of the source controller's
            // own security stack.
            if pctx.game.security_len(pctx.controller) <= 3 {
                4000
            } else {
                0
            }
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATKR: CardDef = CardDef {
        number: "T-ATKR",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000), // beats a bare 3000 SD; loses to 3000+4000 = 7000
        play_cost: CardNumber::new(5),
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
    fn security_digimon_get_4000_when_three_or_fewer_security() {
        // On p1's (the opponent's) turn p1 attacks p0; the revealed 3000 Security Digimon reads
        // as 7000 (+4000) and beats the 6000 checker. p0 has 3 security cards before the reveal
        // (well within the "3 or fewer" condition).
        let reg = Registry::new(vec![&CARD, &ATKR, &SECD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (relative to p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(9, "BT4-045")); // Maycrackmon in play
        g.players[0].security = vec!["T-SECD".into(), "T-SECD".into(), "T-SECD".into()]; // 3 ⇒ ≤3
        g.players[1].battle.push(on_field(1, "T-ATKR")); // 6000 checker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // checker deleted by 7000 SD
    }

    #[test]
    fn no_bonus_when_over_threshold() {
        // The condition reads the LIVE security count inside the §13-1-8-3 battle — by which
        // point the checked card has been popped. With 5 starting cards the post-reveal count is
        // 4 (> 3), so the buff doesn't apply and the 3000 SD loses to the 6000 checker.
        let reg = Registry::new(vec![&CARD, &ATKR, &SECD]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(9, "BT4-045"));
        g.players[0].security = vec!["T-SECD".into(); 5]; // post-reveal 4 > 3 ⇒ no buff
        g.players[1].battle.push(on_field(1, "T-ATKR"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 1); // checker survives (3000 < 6000)
    }
}
