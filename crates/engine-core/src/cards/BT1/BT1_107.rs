//! BT1-107 Holy Wave（改心の波動） — Yellow Option, play cost 6.
//! Effect: [Main] Trigger <Recovery +1 (Deck)>. (Place the top card of your deck on top
//!         of your security stack.)
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Both boxes run the same body: <Recovery +1 (Deck)> = `Op::ToSecurityFromDeck { n: 1 }`
//! (§16-6) on the resolving controller (the [Security] reveal's owner gets the same
//! `ctx.controller`).

use crate::cards::prelude::*;

fn recover(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-107",
    name: "改心の波動",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(6),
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
                "[Main] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【メイン】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
                "【主要】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【主要】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| recover(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| recover(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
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
    fn main_recovers_one_security_from_deck() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(on_field(1, "T-SRC")); // yellow source
        g.players[0].hand = vec!["BT1-107".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[0].security = vec!["T-SRC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].security.len(), 2); // 1 + recovered 1
        assert_eq!(e.committed().players[0].deck.len(), 0);
    }

    // box1 [Security]: revealed off an attack on p1, ＜Recovery +1 (Deck)＞ resolves for p1 (the
    // resolving controller) — a deck card joins their (still-reduced) security stack.
    #[test]
    fn security_recovers_one_from_deck_for_the_defender() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(on_field(1, "T-SRC")); // the attacker
        g.players[1].security = vec!["BT1-107".into()]; // the sole checked card
        g.players[1].deck = vec!["T-SRC".into()];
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
        assert_eq!(c.players[1].security.len(), 1, "checked one, recovered one");
        assert!(c.players[1].deck.is_empty());
    }
}
