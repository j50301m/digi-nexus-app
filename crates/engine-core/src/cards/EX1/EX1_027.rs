//! EX1-027 Leomon（レオモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 /
//!   digivolve Yellow 2 from Lv.3 / Champion / Vaccine / [Beastkin].
//! [Effect] [Security] At the end of the battle, if you have 3 or fewer security cards,
//!   ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)
//! [Inherited] (none)
//! [Security] (see [Effect] above — the printed [Security] box)
//! Q&A: Q3211 — flipping this card from a 4-card security stack reduces you to 3, so "3 or fewer" is
//!   satisfied and the effect activates. (The checked card is removed BEFORE the effect resolves.)
//!
//! - `[Security] at the end of the battle` = `When::SecurityEndOfBattle` + `ActiveAt::Security` (M7,
//!   BT6-056 idiom): resolves AFTER the §13-1-8-3 Security-Digimon battle. By that point `security_check`
//!   has already popped THIS revealed card off the stack (§13-1-6), so `security.len()` reads the
//!   POST-flip count — exactly the Q3211 timing (4 in stack → this flips → count 3 → ≤3 true).
//! - `＜Recovery +1 (Deck)＞` = `Op::ToSecurityFromDeck { player: controller, n: 1 }`; `controller`
//!   inside a `[Security]` effect is the defender (the security owner).

use crate::cards::prelude::*;

fn security_end_of_battle(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    if security > 3 {
        return Ok(Outcome::Nothing); // "if you have 3 or fewer security cards"
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-027",
    name: "レオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-box",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, if you have 3 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【セキュリティ】バトル終了時、自分のセキュリティが3枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
            "【安全區】對戰結束時，我方的安全區卡片在3張以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【安防】当战斗结束时，我方持有的安防卡牌不多于3张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityEndOfBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| security_end_of_battle(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A strong attacker so Leomon (5000 SD) loses the §13-1-8-3 battle and its EOB effect still fires.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q3211: a 4-card security stack with Leomon on top. It is flipped (4 → 3), fights + loses the
    // security battle, then its EOB effect reads 3 ≤ 3 → ＜Recovery +1＞ brings the stack to 4 again.
    #[test]
    fn recovers_when_flip_drops_to_three() {
        let reg = Registry::new(vec![&CARD, &ATK, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks p1's security
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-ATK"])); // 7000 checker
        // p1's security: Leomon on TOP (popped first), then 3 fillers = 4 total.
        g.players[1].security = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "EX1-027".into(),
        ];
        g.players[1].deck = vec!["T-FILL".into()]; // ＜Recovery＞ source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Only ONE security card was checked (Leomon), leaving 3; EOB recovery adds 1 → 4.
        assert_eq!(
            c.players[1].security.len(),
            4,
            "3 remaining after flip + 1 recovered = 4"
        );
        assert!(
            c.players[1].deck.is_empty(),
            "the recovery consumed the deck top"
        );
    }

    // Above 3 security after the flip: no recovery (5 in stack → flip → 4 > 3).
    #[test]
    fn no_recovery_above_three() {
        let reg = Registry::new(vec![&CARD, &ATK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[1].security = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "EX1-027".into(),
        ]; // 5 total → flip Leomon → 4 remain (> 3)
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 4, "no recovery (4 > 3)");
        assert_eq!(c.players[1].deck.len(), 1, "deck untouched");
    }
}
