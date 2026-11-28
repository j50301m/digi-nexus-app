//! BT2-102 Terrors Cluster（テラーズクラスター） — Green Option, play cost 7.
//! Effect: [Main] Return 1 of your opponent's suspended Digimon to the bottom of their deck. (Trash
//!         all of the digivolution cards of that Digimon.)
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main] (`When::Main`, `ActiveAt::Hand`): a labeled pick of 1 SUSPENDED opponent Digimon
//! (`Filter::opponent_digimon().suspended(true)`), returned to the bottom of its owner's deck
//! (`Op::ReturnToDeckBottom`, which already trashes the digivolution + link cards per §4-7-8). The
//! `[Security]` (`When::Security`, `ActiveAt::Security`) runs the same body (shared `return_one`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_102::RETURN_PICK;

fn return_one(ctx: &Ctx) -> RunResult {
    // "Return 1 of your opponent's SUSPENDED Digimon to the bottom of their deck." — skipped when no
    // suspended opponent Digimon exists.
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: t,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-102",
    name: "テラーズクラスター",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(7),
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
                "[Main] Return 1 of your opponent's suspended Digimon to the bottom of their deck. (Trash all of the digivolution cards of that Digimon.)",
                "【メイン】レスト状態の相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】將對方1隻休息狀態的數碼寶貝放回卡組下面。廢除該數碼寶貝持有的進化元卡。",
                "【主要】将对方处于休息状态的1只数码宝贝放回到其卡组最下方。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| return_one(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A green Digimon source on p0's field satisfies the §4-22 colour requirement for this green Option.
    static GREEN_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Green Source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: only a SUSPENDED opponent Digimon is a candidate; it's returned to the deck bottom and
    // its digivolution card is trashed.
    #[test]
    fn main_returns_suspended_foe_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &FOE, &GREEN_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 7;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT2-102".into()];
        // §4-22: a green Digimon satisfies the colour requirement to use this green Option.
        g.players[0].battle = vec![inst(5, &["T-GSRC"], false)];
        g.players[1].battle = vec![
            inst(1, &["T-FOE", "T-FOE"], true), // suspended (2 cards: a digivolution under it)
            inst(2, &["T-FOE"], false),         // unsuspended — not a candidate
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![1], "only the suspended foe qualifies");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![1]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the suspended foe left the field"
        );
        // Top card returned to the deck bottom; the digivolution card was trashed.
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-FOE")
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FOE".to_string()),
            "digivolution card trashed"
        );
    }

    // [Security]: runs the same return on a suspended attacker.
    #[test]
    fn security_runs_main() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        // p0 attacks with iid 1 and a suspended Digimon iid 2 on its side (the security resolver's foe).
        g.players[0].battle = vec![inst(1, &["T-FOE"], false), inst(2, &["T-FOE"], true)];
        g.players[1].security = vec!["BT2-102".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            // the [Security] return pick — the suspended p0 Digimon (iid 2).
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Security] returned the suspended attacker-side Digimon to the deck bottom"
        );
    }
}
