//! BT1-102 Blade of the True（ホーリーエスパーダ） — Yellow Option, play cost 2.
//! Effect: [Main] Trigger ＜Draw 1＞ (Draw 1 card from your deck) for every 2 security cards you
//!         have.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main]: draw `floor(security / 2)` cards (`Op::Draw`; nothing when you have <2 security). The
//! security count is the CONTROLLER's own stack — when run from [Security] the controller is the
//! defender, so it counts that player's (still-reduced) security. [Security] reuses the same `run`.

use crate::cards::prelude::*;

fn draw_per_two_security(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    let n = (security / 2) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-102",
    name: "ホーリーエスパーダ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trigger ＜Draw 1＞ (Draw 1 card from your deck) for every 2 security cards you have.",
                "【メイン】自分のセキュリティ2枚ごとに、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【主要】我方每持有2張安全區卡片，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【主要】我方每持有2张安防卡牌，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_per_two_security(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_per_two_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YDIGI: CardDef = CardDef {
        number: "T-YDG",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_draws_one_per_two_security() {
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        g.players[0].hand = vec!["BT1-102".into()];
        g.players[0].battle.push(on_field(1, "T-YDG")); // §4-22 yellow source
        g.players[0].deck = vec!["D0".into(), "D1".into(), "D2".into()];
        g.players[0].security = vec![
            "S0".into(),
            "S1".into(),
            "S2".into(),
            "S3".into(),
            "S4".into(),
        ]; // 5 ⇒ draw 2
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 2); // drew floor(5/2) = 2
    }

    #[test]
    fn fewer_than_two_security_draws_nothing() {
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        g.players[0].hand = vec!["BT1-102".into()];
        g.players[0].battle.push(on_field(1, "T-YDG"));
        g.players[0].deck = vec!["D0".into()];
        g.players[0].security = vec!["S0".into()]; // 1 ⇒ draw 0
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[0].hand.is_empty());
    }

    // box1 [Security]: revealed off an attack on p1, "your" security reads as the DEFENDER's
    // (p1's) STILL-REDUCED count — 3 cards, 1 checked/consumed, 2 remain ⇒ draw 1.
    #[test]
    fn security_draws_per_two_remaining_own_security() {
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "T-YDG")); // the attacker
        // index 0 = bottom; BT1-102 is on top (checked first).
        g.players[1].security = vec!["S0".into(), "S1".into(), "BT1-102".into()];
        g.players[1].deck = vec!["D0".into(), "D1".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "floor(2 remaining / 2) = 1 draw"
        );
        assert_eq!(c.players[1].security.len(), 2, "1 checked, 2 remain");
    }
}
