//! BT6-105 Gewalt Schwärmer（ゲヴァルトシュベルマー） — Black Option, play cost 7.
//! Effect: If you have a Digimon with [Three Musketeers] in its type in play, you may use this
//!         Option card without meeting its color requirements.
//!         [Main] Delete all Digimon with play costs of 7 or less.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - `color_waiver`: while the controller has a battle-area Digimon whose top has the [Three
//!   Musketeers] trait, the §4-22 black requirement is waived (Q1489 — even with no black
//!   Digimon/Tamer). (The ST16-15 `color_waiver` field pattern.)
//! - effect[0] `[Main]` (`ActiveAt::Hand`): delete EVERY Digimon on BOTH sides (`Filter::any_digimon`,
//!   `Side::Either`) with a printed play cost of 7 or less (Q1490 — also deletes YOUR own ≤7 Digimon).
//!   Mandatory, no pick.
//! - effect[1] `[Security]`: add the revealed card to its owner's hand (`Op::ReturnThisSecurityCard`,
//!   M3) — not trashed by the §13 check. (No `[Main]` delete on the security side — only the add.)

use crate::cards::prelude::*;

/// A card with the [Three Musketeers] trait (the §A7 rule-trait view).
fn three_musketeers(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt6_105::TRAIT_EXACT_1.matches(&def)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        three_musketeers(d)
    })
}

fn delete_all_le7(ctx: &Ctx) -> RunResult {
    // "all Digimon with play costs of 7 or less" — BOTH sides (Q1490). A field card with NO play
    // cost is NOT swept: ruling 56 / Q843 ("Digi-Egg cards don't have play costs") puts absence
    // outside the play-cost order rather than at 0, so a Digi-Egg standing alone in the battle area
    // — and a cost-less token — falls outside "7 or less" even though §4-3-1 makes it a Digimon.
    let targets = ctx.all_digimons(Filter::any_digimon().max_play_cost(7));
    let ops: Vec<Op> = Simultaneous::Delete { targets }.into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT6-105",
    name: "ゲヴァルトシュベルマー",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(7),
    color_waiver: Some(waiver),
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
                "[Main] Delete all Digimon with play costs of 7 or less.",
                "【メイン】登場コスト7以下のデジモン全てを消滅させる。",
                "【主要】消滅全數登場消耗值7以下的數碼寶貝。",
                "【主要】消灭所有登场费用不高于7的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_all_le7(ctx),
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

    static MUSKETEER: CardDef = CardDef {
        number: "T-MUSK",
        name: "Musketmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // NOT black — only the waiver lets the black option be used
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4), // ≤7 — so it would be self-deleted by the [Main]
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static EXPENSIVE: CardDef = CardDef {
        number: "T-EXP",
        name: "Expmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1489: a [Three Musketeers] Digimon (even non-black) waives the black colour requirement.
    #[test]
    fn waiver_lets_black_option_be_used() {
        let reg = Registry::new(vec![&CARD, &MUSKETEER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-MUSK"])); // red [Three Musketeers]
        g.players[0].hand = vec!["BT6-105".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // Q1490: [Main] deletes ALL Digimon ≤7 on BOTH sides (including your own).
    #[test]
    fn main_deletes_both_sides_le7() {
        let reg = Registry::new(vec![&CARD, &MUSKETEER, &CHEAP, &EXPENSIVE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-MUSK"])); // YOUR cost-4 (waiver source) → deleted
        g.players[0].battle.push(stack_of(2, &["T-EXP"])); // YOUR cost-12 → survives
        g.players[0].hand = vec!["BT6-105".into()];
        g.players[1].battle.push(stack_of(20, &["T-CHEAP"])); // opp cost-7 → deleted
        g.players[1].battle.push(stack_of(21, &["T-EXP"])); // opp cost-12 → survives
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "your ≤7 deleted (Q1490)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "your >7 survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp ≤7 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "opp >7 survives"
        );
    }

    // [Security]: add this card to its owner's hand (not trashed).
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &EXPENSIVE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(stack_of(1, &["T-EXP"]));
        g.players[0].security = vec!["BT6-105".into()];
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
            c.players[0].hand.iter().any(|x| x == "BT6-105"),
            "returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT6-105"),
            "not trashed"
        );
    }
}
