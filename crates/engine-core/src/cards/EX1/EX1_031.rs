//! EX1-031 Seraphimon（セラフィモン） — Digimon / Yellow / Lv.6 / DP 12000 / play 12 /
//!   digivolve Yellow 4 from Lv.5 / Mega / Vaccine / [Seraph] · [Three Great Angels].
//! [Effect] [When Digivolving] ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your
//!   security stack.)
//!   [Opponent's Turn] While this Digimon is suspended, all of your Security Digimon get +5000 DP.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

// +5000 to all your Security Digimon WHILE this Digimon (the source) is suspended.
fn security_plus_5000_while_suspended(c: &PersistentCtx) -> i32 {
    let suspended = c
        .game
        .battle(c.controller)
        .find(|b| Some(b.iid()) == c.self_iid.clone())
        .map(|b| b.suspended())
        .unwrap_or(false);
    if suspended { 5000 } else { 0 }
}

pub static CARD: CardDef = CardDef {
    number: "EX1-031",
    name: "セラフィモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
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
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【進化時】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
            "【進化時】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）",
            "【进化时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        side: SecuritySide::Yours,
        apply: security_plus_5000_while_suspended,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A Lv.4 attacker (checker): beats a bare 3000 Security Digimon, loses to a buffed 3000+5000.
    static ATKR: CardDef = CardDef {
        number: "T-ATKR",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECDIGI: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: ＜Recovery +1 (Deck)＞ places the deck top on the security stack.
    #[test]
    fn when_digivolving_recovers() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-SRC5"], false)); // the Lv.5 source
        g.players[0].hand = vec!["EX1-031".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()]; // §8-1-3 draw + recovery source
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
    }

    // [Opponent's Turn] suspended: on p1's turn, p0's 3000 Security Digimon reads 8000 (+5000) and
    // beats the 4000 checker → checker deleted. Unsuspended ⇒ control (3000 < 4000, checker survives).
    #[test]
    fn suspended_buffs_your_security_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ATKR, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (relative to p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(9, &["T-SRC5", "EX1-031"], true)); // Seraphimon SUSPENDED
        g.players[0].security = vec!["T-SEC".into()]; // p0's 3000 Security Digimon
        g.players[1].battle.push(stack_of(1, &["T-ATKR"], false)); // p1's 4000 checker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[1].battle.len(),
            0,
            "checker deleted by the 8000 Security Digimon"
        );
    }

    #[test]
    fn no_buff_when_unsuspended() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ATKR, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(9, &["T-SRC5", "EX1-031"], false)); // UNSUSPENDED ⇒ no buff
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(stack_of(1, &["T-ATKR"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[1].battle.len(),
            1,
            "3000 SD loses to the 4000 checker (no buff)"
        );
    }
}
