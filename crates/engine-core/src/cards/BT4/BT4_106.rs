//! BT4-106 Purge Shine（パージシャイン） — Yellow Option, play cost 4.
//! Effect: [Main] All of your opponent's Digimon get -3000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
use crate::cards::prelude::*;

fn purge_shine(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: -3000,
        restriction: None,
        max_digivolution_cards: None,
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }];
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-106",
    name: "パージシャイン",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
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
                "[Main] All of your opponent's Digimon get -3000 DP for the turn.",
                "【メイン】このターンの間、相手のデジモン全てのDPを-3000する。",
                "【主要】此回合內，對方全體數碼寶貝的DP值-3000。",
                "【主要】本回合中，对方所有数码宝贝的DP-3000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| purge_shine(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| purge_shine(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YSRC: CardDef = CardDef {
        number: "T-YSRC",
        name: "Yellow Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // -3000 to every opponent Digimon; a 3000-DP one drops to 0 and is deleted by the §17 check.
    #[test]
    fn all_opponents_minus_3000_kills_3000_dp() {
        let reg = Registry::new(vec![&CARD, &YSRC, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-106".into()];
        g.players[0].battle.push(inst(1, "T-YSRC")); // yellow source
        g.players[1].battle.push(inst(10, "T-BIG")); // 7000 → 4000
        g.players[1].battle.push(inst(11, "T-SMALL")); // 3000 → 0, deleted
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 4000);
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "0-DP Digimon deleted"
        );
    }

    // effect[1] [Security]: activates the same mass -3000 DP body off a security check — the
    // attacker (3000 DP) drops to 0 and is deleted.
    #[test]
    fn security_minus_3000_kills_the_attacker() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-SMALL"));
        g.players[0].security = vec!["BT4-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker dropped to 0 DP and was deleted via [Security]"
        );
    }
}
