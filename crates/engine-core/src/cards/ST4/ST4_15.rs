//! ST4-15 Needle Spray（チクチクバンバン） — Green Option, play cost 2.
//! Effect: [Main] Suspend 1 of your opponent's Digimon.
//! Security: [Security] Activate this card's [Main] effect. Then, add this card to your hand.
//! Inherited: (none)
//!
//! [Main]: suspend 1 opponent Digimon (`Op::Suspend`). [Security]: run the same body, then
//! return the revealed card to its owner's hand (`Op::ReturnThisSecurityCard`, M3 —
//! suppresses the §13-1-8-4 trash). Run from security the controller is the defender, so
//! "your opponent" = the attacking player.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st4_15::SUSPEND_PICK;

fn suspend_opponent(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?;
    Ok(target.into_iter().map(|iid| Op::Suspend { iid }).collect())
}

fn needle_main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(suspend_opponent(ctx)?))
}

fn needle_security(ctx: &Ctx) -> RunResult {
    let mut ops = suspend_opponent(ctx)?;
    ops.push(Op::ReturnThisSecurityCard); // "Then, add this card to your hand."
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST4-15",
    name: "チクチクバンバン",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effect_texts: &[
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
                "[Main] Suspend 1 of your opponent's Digimon.",
                "【メイン】相手のデジモン1体をレストさせる。",
                "【主要】使對方1隻數碼寶貝休息。",
                "【主要】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect. Then, add this card to your hand.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。その後、このカードを手札に加える。",
                "【安全區】發揮此張卡片的【主要】效果。之後，將這張卡片加入手牌。",
                "【安防】发动此卡牌的【主要】效果。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| needle_main(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| needle_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Digimon on p0's field satisfies §4-22 for the Green Option.
    static GREEN_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Gsrcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    #[test]
    fn main_suspends_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for cost-2
        g.players[0].battle.push(on_field(1, "T-GSRC", false)); // §4-22 green source
        g.players[0].hand = vec!["ST4-15".into()];
        g.players[1].battle.push(on_field(10, "T-OPP", false)); // sole opponent ⇒ forced
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced suspend target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn security_suspends_then_returns_to_hand() {
        // p0 attacks; p1's security is Needle Spray. The [Security] suspends one of p0's
        // (the attacker's controller's) Digimon, then returns itself to p1's hand.
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-GSRC", false)); // attacker
        g.players[0].battle.push(on_field(3, "T-OPP", false)); // a second, unsuspended p0 Digimon
        g.players[1].security = vec!["ST4-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            // the attacker (iid 1) is suspended; iid 3 is not ⇒ the [Security] suspend pick
            // has two options → a decision.
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        ); // suspended
        assert!(c.players[1].hand.iter().any(|x| x == "ST4-15")); // returned to hand
        assert!(!c.players[1].trash.iter().any(|x| x == "ST4-15")); // not trashed
    }
}
