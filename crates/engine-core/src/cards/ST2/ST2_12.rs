//! ST2-12 Matt Ishida（石田ヤマト） — Blue Tamer, play cost 2.
//! Effect: [Start of Your Turn] If your opponent has a Digimon with no digivolution
//!         cards, gain 1 memory.
//! Security: [Security] Play this card without paying its memory cost.
//! Inherited: (none)
//!
//! [Start of Your Turn] (§6-2-1-1, fired at the start of Unsuspend): a board-conditional
//! gain — `ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))`
//! non-empty ⇒ `Op::GainMemory { +1 }` for the Tamer's controller.
//! [Security] (A4): play this Tamer onto its owner's field for free (`Op::PlayThisSecurityCard`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-12",
    name: "石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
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
                "[Start of Your Turn] If your opponent has a Digimon with no digivolution cards, gain 1 memory.",
                "【自分のターン開始時】進化元を持たない相手のデジモンがいるとき、メモリーを+1する。",
                "【我方回合開始時】場上存在對手未持有進化元的數碼寶貝時，記憶體+1。",
                "【我方的回合开始时】当对方场上存在没有进化源的数码宝贝时，内存值+1。",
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
                run: |ctx| {
                    if ctx
                        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
                        .is_empty()
                    {
                        Ok(Outcome::Nothing)
                    } else {
                        Ok(Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }]))
                    }
                },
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

    static NAKED: CardDef = CardDef {
        number: "T-NAK",
        name: "Nakedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn start_of_turn_gains_memory_vs_naked_opponent() {
        // p0's Unsuspend with Matt in play + a naked opponent Digimon ⇒ +1 memory.
        let reg = Registry::new(vec![&CARD, &NAKED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST2-12"])); // Matt the Tamer
        g.players[1].battle.push(stack_of(2, &["T-NAK"])); // naked
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 1); // gained 1 (p0's side)
    }

    #[test]
    fn start_of_turn_no_memory_without_a_naked_opponent() {
        let reg = Registry::new(vec![&CARD, &NAKED, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST2-12"]));
        g.players[1].battle.push(stack_of(2, &["T-EGG", "T-NAK"])); // has a digivolution card
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0); // condition fails ⇒ no gain
    }

    #[test]
    fn security_plays_matt_for_free() {
        // A4: revealed [Security] plays Matt onto the defender's field as a Tamer (free),
        // not trashed.
        let reg = Registry::new(vec![&CARD, &NAKED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-NAK"])); // a Blue attacker
        g.players[1].security = vec!["ST2-12".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].security.is_empty());
        assert!(e.committed().players[1].trash.is_empty()); // not trashed (played)
        assert_eq!(
            e.committed().players[1].battle[0].stack(),
            vec!["ST2-12".to_string()]
        );
    }
}
