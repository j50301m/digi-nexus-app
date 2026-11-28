//! ST9-14 Megadeath（メガデス） — Blue/Green Option, play cost 5.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. Then, return 1 of your opponent's
//!         suspended Digimon to its owner's hand.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `[Main]`/`[Security]` share one body: suspend an opponent Digimon, then bounce an opponent
//! **suspended** Digimon. The Then continuation reads the actual suspended opponents after
//! the suspend step resolves. The bounce picker uses instance ids from that fresh pool;
//! a selected target whose suspension failed is not added speculatively.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st9_14::BOUNCE_SUSPENDED;
use crate::decision::prompt::catalog::st9_14::SUSPEND_TARGET;

fn megadeath(ctx: &Ctx) -> RunResult {
    let first: Vec<Op> = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_TARGET)?
        .map(|iid| Op::Suspend { iid })
        .into_iter()
        .collect();
    let after = |ctx: &Ctx| {
        let target = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(true),
            false,
            &BOUNCE_SUSPENDED,
        )?;
        Ok(match target {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        })
    };
    if first.is_empty() {
        after(ctx)
    } else {
        Ok(Outcome::then_sequence(first, move |ctx, _| after(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST9-14",
    name: "メガデス",
    card_type: CardType::Option,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(5),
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, return 1 of your opponent's suspended Digimon to its owner's hand.",
                "【メイン】相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン1体を手札に戻す。",
                "【主要】使對方1隻數碼寶貝休息。之後，將對方1隻休息狀態的數碼寶貝放回手牌。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，将对方1只处于休息状态的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| megadeath(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| megadeath(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A dual blue/green source satisfies the §4-22 colour requirement for both colours.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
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

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn suspends_one_then_can_bounce_the_just_suspended() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-SRC"], false)); // §4-22 blue+green source
        g.players[0].hand = vec!["ST9-14".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false)); // sole opponent, unsuspended
        let mut e = Engine::new(g, &reg);
        // Suspend pick is forced (sole opponent, iid 10); the bounce pool then = {10}.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // suspend 10
        // The bounce pool is offered as INSTANCES now (`pick_from_iids`), so the answer
        // names the iid instead of a position in a parallel card list.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // bounce the sole pool entry
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // bounced
        assert!(c.players[1].hand.iter().any(|x| x == "T-OPP")); // → owner's hand
    }

    // Box coverage: effect[1] `[Security]` — p0 attacks the security stack and p1's
    // revealed Megadeath runs the same body from p1's seat (so "your opponent" = the attacker).
    #[test]
    fn security_suspends_then_bounces_the_attacker() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(stack_of(1, &["T-OPP"], false)); // the attacker
        g.players[1].security = vec!["ST9-14".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![1]), // suspend the (already attacking) Digimon
                Answer::Iids(vec![1]), // bounce the sole entry of the suspended pool
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacking Digimon left the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OPP"),
            "…and returned to its owner's hand"
        );
    }

    #[test]
    fn can_bounce_a_previously_suspended_one_and_leave_the_newly_suspended() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-SRC"], false));
        g.players[0].hand = vec!["ST9-14".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false)); // will be the suspend target
        g.players[1].battle.push(stack_of(11, &["T-OPP"], true)); // already suspended
        let mut e = Engine::new(g, &reg);
        // Suspend pick: choose 10 (unsuspended). Bounce pool = {10, 11}; choose to bounce 11.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // suspend 10
        // The bounce pool is presented as INSTANCES — name iid 11 directly.
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let c = e.committed();
        let kept = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("10 kept");
        assert!(kept.suspended); // newly suspended, still on field
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11)); // 11 bounced
    }

    // box #1 [Security]: checked on the opponent's attack, the same body suspends and then bounces
    // one of the ATTACKING player's Digimon (the defender is the controller here).
    #[test]
    fn security_suspends_then_bounces_an_attacker_side_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false)); // the attacker
        g.players[0].security = vec!["ST9-14".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker was suspended and then bounced"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-OPP"));
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }
}
