//! EX4-013 MedievalGallantmon（メディーバルデュークモン） — digimon / red·green / Lv.6 / DP 12000 / play 13 / Mega / Data / [Warrior].
//! Digivolve: colors red·green; cost 4; level 5.
//! Effect: 【セキュリティ】バトルを行わずに、このカードをコストを支払わずに登場させる。このターン終了時に、このデジモンを手札に戻す。【登場時】【アタック時】DP6000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のデジモン1体をレストさせ、そのデジモンは次の相手のアクティブフェイズではアクティブにならない。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_013::DELETE_PICK;
use crate::decision::prompt::catalog::ex4_013::SUSPEND_PICK;

fn security_play(_ctx: &Ctx) -> RunResult {
    // The grant binds to the instance the security play reported; a play a lock trashed instead
    // (Q1774) reports none, and nothing is granted.
    Ok(Outcome::then_sequence(
        vec![Op::PlayThisSecurityCard],
        |_ctx, applied| {
            let Some(played_iid) = applied.played().first().cloned() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![played_iid],
                source: "EX4-013".to_string(),
                effect_idx: 3, // the granted [End of Opponent's Turn] self-return box
                expires: Duration::UntilNextTurn,
            }]))
        },
    ))
}

fn delete_or_suspend(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus()))
        .collect();
    if let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            |ctx, applied| {
                if applied.deleted_count() == 0 {
                    suspend_survivor(ctx)
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        ));
    }
    suspend_survivor(ctx)
}

fn suspend_survivor(ctx: &Ctx) -> RunResult {
    // Q3451 includes an already suspended opponent.
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![
            Op::Suspend { iid: iid.clone() },
            Op::SkipNextUnsuspend { iid },
        ])),
        None => Ok(Outcome::Nothing),
    }
}

fn granted_return_self(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-013",
    name: "メディーバルデュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WARRIOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play][When Attacking] Delete 1 of your opponent's Digimon with 6000 DP or less. If no Digimon was deleted by this effect, suspend 1 of your opponent's Digimon, and that Digimon doesn't unsuspend during your opponent's next unsuspend phase.",
                "【登場時】【アタック時】DP6000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のデジモン1体をレストさせ、そのデジモンは次の相手のアクティブフェイズではアクティブにならない。",
                "【登場時】【攻擊時】消滅對方1隻DP值6000以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，使對方1隻數碼寶貝休息，該數碼寶貝在對方下一個活動階段無法為活動狀態。",
                "【登场时】【攻击时】消灭对方1只DP不高于6000的数码宝贝。若通过此效果没有消灭对方的数码宝贝，则将对方的1只数码宝贝转换为休息状态，该数码宝贝在下个对方的激活阶段中无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0, 3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without battling and without paying the cost. At the end of the turn, return this Digimon to your hand.",
                "【セキュリティ】バトルを行わずに、このカードをコストを支払わずに登場させる。このターン終了時に、このデジモンを手札に戻す。",
                "【安全區】不進行對戰，此卡片不需耗費消耗值即可登場。此回合結束時，將此數碼寶貝放回手牌。",
                "【安防】不进行战斗，不支付费用登场此卡牌。当本回合结束时，将此数码宝贝放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_suspend(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_return_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Security] (effect index 0) + the granted [End of Opponent's Turn] self-return (effect index
    // 3): the checked card enters play free without battling, its [On Play] deletes the ≤6000 DP
    // opponent, and the opponent's turn ending puts it back in hand.
    #[test]
    fn security_play_then_granted_end_of_turn_return() {
        let reg = Registry::new(vec![&CARD, &SRC, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -6; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-BIG"], false)); // 11000 attacker — not deletable
        g.players[1].battle.push(inst(10, &["T-SML"], false)); // 5000 — the delete target
        g.players[1].deck = vec!["T-SML".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-013".into())];
        g.players[0].deck = vec!["T-SML".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])], // the [On Play] delete pick
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-013")),
            "played from security for free, without battling"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "its [On Play] deleted the ≤6000 DP opponent"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the 11000 attacker survived the check"
        );
        // The opponent ends their turn → the granted box returns it to hand.
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-013")),
            "it left the battle area at the end of the opponent's turn"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX4-013".to_string()),
            "…back to its owner's hand"
        );
    }

    // [When Attacking] (effect index 2): the same delete-or-suspend body off the attack declaration.
    #[test]
    fn when_attacking_deletes_le_6000() {
        let reg = Registry::new(vec![&CARD, &SRC, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-013"], false));
        g.players[1].battle.push(inst(10, &["T-SML"], false)); // 5000 — deletable
        g.players[1].battle.push(inst(11, &["T-BIG"], false)); // 11000 — not
        g.players[1].security = vec![SecCard::down("T-SML".into())];
        g.players[1].deck = vec!["T-SML".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 DP opponent was deleted on the attack declaration"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 one stayed"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the attack went on to check security"
        );
    }

    #[test]
    fn on_play_deletes_le_6000() {
        let reg = Registry::new(vec![&CARD, &SRC, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 10; // Cost 13 is payable across zero, within the legal memory range.
        g.players[0].hand = vec!["EX4-013".into()];
        g.players[1].battle.push(inst(10, &["T-SML"], false)); // DP 5000 ≤ 6000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deleted the DP-5000 opponent"
        );
    }

    #[test]
    fn on_play_suspends_when_no_deletable_target() {
        let reg = Registry::new(vec![&CARD, &SRC, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 10; // Cost 13 is payable across zero, within the legal memory range.
        g.players[0].hand = vec!["EX4-013".into()];
        // Only a DP-11000 opponent (> 6000) → the suspend branch fires.
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let victim = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert!(
            victim.suspended,
            "the DP-11000 opponent was suspended (no ≤6000 target)"
        );
    }

    // Q1774: a security play the owner's effect-play lock stops trashes the card instead of
    // playing it — the play reports no instance, so the end-of-turn self-return is installed on
    // nobody and nothing returns to the hand.
    #[test]
    fn a_locked_security_play_is_trashed_and_grants_nobody() {
        let reg = Registry::new(vec![&CARD, &SRC, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -6;
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-BIG"], false));
        g.players[1].battle.push(inst(10, &["T-SML"], false));
        g.players[1].deck = vec!["T-SML".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-013".into())];
        g.players[0].deck = vec!["T-SML".into(); 3];
        // The BT8-097 shape: p0 can't play Digimon by effects.
        g.cant_play_digimon_by_effect = Some(0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-013")),
            "the locked play put nothing on the field"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX4-013".to_string()),
            "…the checked card was trashed instead (Q1774): {:?}",
            c.players[0].trash
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [On Play] — the ≤6000 DP opponent survived"
        );
        act_scripted(&mut e, Action::Pass, &[]);
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX4-013".to_string()),
            "nothing was granted the self-return, so nothing came back to the hand"
        );
    }
    #[test]
    fn prevented_deletion_still_suspends_and_locks_the_actual_survivor() {
        static ARMOR: CardDef = CardDef {
            number: "T-ARMOR",
            name: "Armor",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            properties: &[Property::ArmorPurge],
            ..CardDef::EMPTY
        };
        for on_play in [true, false] {
            let reg = Registry::new(vec![&CARD, &SMALL, &ARMOR]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 10;
            g.next_iid = 50;
            g.players[1]
                .battle
                .push(inst(10, &["T-SML", "T-ARMOR"], false));
            g.players[1].security = vec!["T-SML".into(); 2];
            g.players[1].deck = vec!["T-SML".into(); 3];
            if on_play {
                g.players[0].hand = vec!["EX4-013".into()];
            } else {
                g.players[0].battle.push(inst(1, &["EX4-013"], false));
            }
            let mut e = Engine::new(g, &reg);
            let action = if on_play {
                Action::PlayFromHand { player: 0, idx: 0 }
            } else {
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }
            };
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![10])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.decision().unwrap().chooser, 1);
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert!(
                matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options.contains(&10))
            );
            assert_eq!(
                e.game().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .stack(),
                ["T-SML"]
            );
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
    }
}
