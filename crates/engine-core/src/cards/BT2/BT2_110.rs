//! BT2-110 Trump Sword（トランプ・ソード） — Purple Option, play cost 7.
//! Effect: [Main] Delete 1 of your opponent's unsuspended Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main]: a MANDATORY single delete over `Filter::opponent_digimon().suspended(false)`
//! (`Op::Delete`); auto-noop with no unsuspended candidate. `[Security]` runs the same body.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_110::DELETE_PICK;

fn delete_unsuspended(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-110",
    name: "トランプ・ソード",
    card_type: CardType::Option,
    colors: &[Color::Purple],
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
                "[Main] Delete 1 of your opponent's unsuspended Digimon.",
                "【メイン】アクティブ状態の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻置為活動狀態的數碼寶貝。",
                "【主要】消灭对方1只处于活跃状态的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_unsuspended(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_unsuspended(ctx),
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
    // A purple p0 Digimon — the §4-22 purple source for using this purple option.
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    #[test]
    fn main_deletes_only_unsuspended() {
        let reg = Registry::new(vec![&CARD, &FOE, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.players[0].hand = vec!["BT2-110".into()];
        g.players[0].battle.push(inst(3, "T-MINE", false)); // §4-22 purple source (p0's own)
        g.players[1].battle.push(inst(1, "T-FOE", true)); // suspended — NOT a candidate
        g.players[1].battle.push(inst(2, "T-FOE", false)); // unsuspended — the sole target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole unsuspended candidate (iid 2) is forced.
        match e.decision().map(|d| d.kind.selection_kind().clone()) {
            Some(DecisionKind::ChooseDigimon { options, .. }) => assert_eq!(options, vec![2]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 1),
            "suspended one survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "unsuspended one deleted"
        );
    }

    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &FOE, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p1 (defender) reveals Trump Sword on security → deletes one of p0's unsuspended Digimon.
        // The attacker (iid 1) suspends on declaration (§11-2), so iid 2 is the only candidate.
        g.players[0].battle.push(inst(1, "T-ATK", false)); // attacker — suspended by declaration
        g.players[0].battle.push(inst(2, "T-ATK", false)); // a second unsuspended p0 Digimon
        g.players[1].security = vec!["BT2-110".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "unsuspended Digimon deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the suspended attacker survives"
        );
    }
}
