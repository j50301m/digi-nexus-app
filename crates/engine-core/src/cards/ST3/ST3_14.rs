//! ST3-14 Heaven's Charm（ヘブンズチャーム） — Yellow Option, play cost 2.
//! Effect: [Main] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! [Main]: choose 1 opponent Digimon, -2000 DP `ThisTurn` (`Op::ModifyDp`). [Security]:
//! M3 `Op::ReturnThisSecurityCard` — add the revealed card to its owner's hand instead
//! of trashing it.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st3_14::DEBUFF_PROMPT;

/// [Main]: -2000 DP for the turn to 1 of your opponent's Digimon.
fn main_debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST3-14",
    name: "ヘブンズチャーム",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【メイン】このターンの間、相手のデジモン1体のDPを-2000する。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-2000。",
                "【主要】本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_debuff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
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
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_debuffs_opponent_digimon_by_2000() {
        let reg = Registry::new(vec![&CARD, &YDIGI, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["ST3-14".into()];
        g.players[0].battle.push(on_field(1, "T-YDG")); // §4-22 Yellow color source
        g.players[1].battle.push(on_field(10, "T-FOE")); // 5000 opponent → 3000 after
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only opponent Digimon (iid 10) is the forced -2000 target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            e.committed().players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-2000)))
        );
    }

    #[test]
    fn security_returns_to_hand_not_trash() {
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-YDG")); // p0 attacker
        g.players[1].security = vec!["ST3-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"ST3-14".to_string())
        ); // to hand
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"ST3-14".to_string())
        ); // not trashed
        assert!(c.players[1].security.is_empty()); // checked
    }
}
