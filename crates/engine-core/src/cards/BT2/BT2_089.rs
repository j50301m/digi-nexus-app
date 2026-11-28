//! BT2-089 Tai Kamiya（八神太一） — Black Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [Opponent's Turn] All of your black Digimon get +1000 DP.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::cards::prelude::*;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) <= 2 {
        Ok(Outcome::Sequence(vec![Op::SetMemory {
            player: ctx.controller,
            value: 3,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT2-089",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourColor(Color::Black),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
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
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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

    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn opponent_turn_buffs_only_black_digimon() {
        let reg = Registry::new(vec![&CARD, &BLK, &RED]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn for p0 ⇒ [Opponent's Turn] live
        g.players[0].battle.push(on_field(1, "BT2-089")); // Tai (the source Tamer)
        g.players[0].battle.push(on_field(2, "T-BLK"));
        g.players[0].battle.push(on_field(3, "T-RED"));
        assert_eq!(crate::effective_dp(&g, &reg, 2), 5000); // black +1000
        assert_eq!(crate::effective_dp(&g, &reg, 3), 4000); // red unaffected
    }

    #[test]
    fn no_buff_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &BLK]);
        let mut g = Game::new();
        g.turn = 0; // your turn ⇒ [Opponent's Turn] inactive
        g.players[0].battle.push(on_field(1, "BT2-089"));
        g.players[0].battle.push(on_field(2, "T-BLK"));
        assert_eq!(crate::effective_dp(&g, &reg, 2), 4000);
    }

    // effect[1] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-RED"));
        g.players[0].security = vec!["BT2-089".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-089")),
            "the Tamer played from security for free"
        );
    }

    #[test]
    fn start_of_turn_sets_memory_to_three_when_low() {
        let reg = Registry::new(vec![&CARD, &BLK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.memory = 1; // ≤ 2 ⇒ should be set to 3
        g.players[0].battle.push(on_field(1, "BT2-089"));
        let mut e = Engine::new(g, &reg);
        // Advance one phase (Unsuspend → Draw); the [Start of Your Turn] fires first.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }
}
