//! BT5-093 Tai Kamiya & Matt Ishida（八神太一＆石田ヤマト） — White Tamer, play cost 4.
//! Effect: [Start of Your Turn] If your opponent has a level 6 or higher Digimon in play, gain 2
//!           memory.
//!         [Your Turn] All of your Digimon with [Omnimon] in their names gain ＜Security Attack +1＞.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Q&A references: Q2080.

use crate::card_query::catalog::bt5_093 as query;
use crate::cards::prelude::*;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon().min_level(6))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

fn omnimon_named(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
}

pub static CARD: CardDef = CardDef {
    number: "BT5-093",
    name: "八神太一＆石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn] If your opponent has a level 6 or higher Digimon in play, gain 2 memory.",
                "【自分のターン開始時】Lv.6以上の相手のデジモンがいるとき、メモリーを+2する。",
                "【我方回合開始時】場上存在對方Lv.6以上的數碼寶貝時，記憶體+2。",
                "【我方的回合开始时】当对方场上存在Lv.6或更高等级的数码宝贝时，内存值+2。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(omnimon_named),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // persistent: on your turn, an Omnimon-named Digimon gets ＜Sec A. +1＞; a non-Omnimon doesn't.
    #[test]
    fn omnimon_gains_security_attack_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &OTHER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT5-093")); // the Tamer
        g.players[0].battle.push(on_field(2, "T-OMNI"));
        g.players[0].battle.push(on_field(3, "T-OTH"));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert!(
            {
                crate::persistent_test_support::assert_keyword_outcome(
                    c,
                    &reg,
                    2,
                    Property::SecurityAttack(1),
                    true,
                );
                crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1))
            },
            "Omnimon gains ＜Sec A.+1＞"
        );
        assert!(
            !crate::has_keyword(c, &reg, 3, Property::SecurityAttack(1)),
            "a non-Omnimon does not"
        );
    }

    // persistent is [Your Turn] only — gone on the opponent's turn.
    #[test]
    fn security_attack_off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &OMNIMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (the Tamer's controller is p0)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(on_field(1, "BT5-093"));
        g.players[0].battle.push(on_field(2, "T-OMNI"));
        let e = Engine::new(g, &reg);
        assert!(
            !crate::has_keyword(e.committed(), &reg, 2, Property::SecurityAttack(1)),
            "[Your Turn] — no buff on the opponent's turn"
        );
    }

    // box #1 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE6]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-F6")); // attacker
        g.players[0].security = vec!["BT5-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT5-093".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }

    // box1: start of turn gains 2 memory when the opponent has a Lv.6+ Digimon.
    #[test]
    fn start_of_turn_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT5-093"));
        g.players[1].battle.push(on_field(10, "T-F6")); // Lv.6 opponent
        g.players[0].deck = vec!["D".into()];
        let mut e = Engine::new(g, &reg);
        // §6-2-1-1: advancing the Unsuspend phase fires [Start of Your Turn] FIRST (BT4-096 idiom).
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(crate::memory_from(e.committed(), 0) >= 2, "gained 2 memory");
    }
}
