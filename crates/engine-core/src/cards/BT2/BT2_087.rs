//! BT2-087 Kari Kamiya（八神ヒカリ） — Yellow Tamer, play cost 3.
//! Effect: [Start of Your Turn] If you have 3 or fewer security cards, gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[0] `[Start of Your Turn]` (`When::StartOf(Phase::Unsuspend)`, the start-of-turn hook):
//!   gated ≤3 security → `Op::GainMemory{delta:1}`.
//! - effect[1] `[Security]` (A4): plays the revealed Tamer onto its owner's field for free via
//!   `Op::PlayThisSecurityCard`, suppressing the §13-1-8-4 trash.

use crate::cards::prelude::*;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-087",
    name: "八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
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
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 3 or fewer security cards, gain 1 memory.",
                "【自分のターン開始時】自分のセキュリティが3枚以下のとき、メモリーを+1する。",
                "【我方回合開始時】我方的安全區有3張卡片以下時，記憶體+1。",
                "【我方的回合开始时】当我方持有的安防卡牌不多于3张时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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

    // [Start of Your Turn] with ≤3 security: advancing p0's Unsuspend gains 1 memory.
    #[test]
    fn gains_memory_at_start_of_turn_with_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &SECD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "BT2-087")); // Kari
        g.players[0].security = vec!["T-SECD".into(); 3]; // 3 ≤ 3
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "gained 1 memory at start of turn (p0's side)"
        );
    }

    #[test]
    fn no_memory_at_start_of_turn_with_four_security() {
        let reg = Registry::new(vec![&CARD, &SECD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "BT2-087"));
        g.players[0].security = vec!["T-SECD".into(); 4]; // 4 > 3 ⇒ no gain
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "no memory gained (4 security)");
    }

    // [Security] plays Kari for free onto the defender's field.
    #[test]
    fn security_plays_kari_for_free() {
        let reg = Registry::new(vec![&CARD, &SECD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-SECD")); // attacker
        g.players[1].security = vec!["BT2-087".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT2-087".to_string()])
        );
        assert!(c.players[1].trash.is_empty(), "not trashed (A4 played it)");
    }
}
