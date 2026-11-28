//! ST10-15 Darkness Wave（ダークネスウェーブ） — Purple Option, play cost 1.
//! Effect: [Main] Trash the top 3 cards of your deck. Then, if you have a yellow Digimon in play,
//!         return 1 yellow or purple Digimon card from your trash to your hand.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `[Main]` always mills the top 3; the return (1 yellow/purple Digimon from trash — possibly one
//! of the just-milled cards) is gated on having a yellow Digimon in play. Shared body for both
//! `[Main]` and `[Security]` (the latter runs from the security owner's POV). Built on
//! a post-mill continuation and `cards::common::return_one_digimon_from_trash`.

use crate::cards::prelude::*;

fn yellow_or_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Yellow)
            || d.printed_colors().contains(&Color::Purple))
}

fn darkness_wave(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, _| {
            if ctx
                .all_digimons(Filter::your_digimon().color(Color::Yellow))
                .is_empty()
            {
                return Ok(Outcome::Nothing);
            }
            return_one_digimon_from_trash(ctx, yellow_or_purple_digimon)
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST10-15",
    name: "ダークネスウェーブ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(1),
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
                "[Main] Trash the top 3 cards of your deck. Then, if you have a yellow Digimon in play, return 1 yellow or purple Digimon card from your trash to your hand.",
                "【メイン】自分のデッキの上から3枚破棄する。その後、黄の自分のデジモンがいるとき、自分のトラッシュから、黄か紫のデジモンカード1枚を手札に戻す。",
                "【主要】從我方卡組最上面廢除3張卡片。之後，場上存在我方黃色數碼寶貝時，從我方廢卡區中，將1張黃色或紫色數碼寶貝卡放回手牌。",
                "【主要】丢弃我方卡组最上方的3张卡牌。此后，当我方的场上存在黄色数码宝贝时，从我方的废弃区中，将1张黄色或紫色数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| darkness_wave(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| darkness_wave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MILL_D: CardDef = CardDef {
        number: "T-MILL-D",
        name: "MillDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MILL_O: CardDef = CardDef {
        number: "T-MILL-O",
        name: "MillOption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static MILL_O2: CardDef = CardDef {
        number: "T-MILL-O2",
        name: "MillOption2",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &PUR, &YEL, &MILL_D, &MILL_O, &MILL_O2])
    }

    #[test]
    fn main_with_a_yellow_mills_three_then_returns_one() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-PUR"])); // satisfies the §4-22 purple use cost
        g.players[0].battle.push(stack_of(2, &["T-YEL"])); // the required yellow Digimon
        g.players[0].hand = vec!["ST10-15".into()];
        // top 3 milled (no §8-1-3 draw for an Option): T-MILL-D, T-MILL-O, T-MILL-O2.
        g.players[0].deck = vec!["T-MILL-O2".into(), "T-MILL-O".into(), "T-MILL-D".into()];
        let mut e = Engine::new(g, &reg);
        // The sole milled yellow/purple Digimon (T-MILL-D) is confirmed via a forced single-option
        // prompt.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-MILL-D")); // returned
        assert!(c.players[0].trash.iter().any(|x| x == "T-MILL-O"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-MILL-O2"));
        assert!(c.players[0].trash.iter().any(|x| x == "ST10-15")); // option trashed after use
    }

    #[test]
    fn main_without_a_yellow_only_mills() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-PUR"])); // purple for the use cost; no yellow
        g.players[0].hand = vec!["ST10-15".into()];
        g.players[0].deck = vec!["T-MILL-O2".into(), "T-MILL-O".into(), "T-MILL-D".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // All three milled; nothing returned (no yellow Digimon in play).
        assert!(c.players[0].hand.is_empty());
        assert!(c.players[0].trash.iter().any(|x| x == "T-MILL-D"));
        assert_eq!(c.players[0].deck.len(), 0);
    }

    #[test]
    fn security_runs_the_main_body() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-PUR"])); // p0 attacker
        g.players[1].battle.push(stack_of(20, &["T-YEL"])); // p1 has a yellow ⇒ return fires
        g.players[1].security = vec!["ST10-15".into()];
        g.players[1].deck = vec!["T-MILL-O2".into(), "T-MILL-O".into(), "T-MILL-D".into()];
        let mut e = Engine::new(g, &reg);
        // p1's [Security] mills 3 then confirms the sole returnable Digimon via a forced
        // single-option prompt.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "T-MILL-D"));
    }
}
