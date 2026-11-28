//! BT3-104 Positron Laser（ポジトロンレーザー） — Green Option, play cost 6.
//! Effect: [Main] Up to 2 of your opponent's Digimon can't attack or block until the end of your
//!         opponent's next turn. Then, if you have a blue Digimon in play, return 1 of your
//!         opponent's suspended Digimon to its owner's hand. (Trash all of its digivolution cards.)
//! Inherited: (none)
//! Security: [Security] Up to 2 of your opponent's Digimon can't attack for the turn. Then, if you
//!           have a blue Digimon in play, return 1 of your opponent's suspended Digimon to its
//!           owner's hand. (Trash all of its digivolution cards.)
//!
//! References: §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_104::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt3_104::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt3_104::RESTRICT_PICK_SEC;

/// `true` when the card is blue (the step-2 "if you have a blue Digimon in play" board read).
fn is_blue(def: &impl CardFacts) -> bool {
    def.has_color(Color::Blue)
}

/// Shared body: step 1 restricts up to 2 opponent Digimon (`restrictions` applied to each chosen),
/// step 2 — gated on "you have a blue Digimon in play" — returns 1 suspended opponent Digimon to
/// hand.
fn positron_laser(
    ctx: &Ctx,
    restrictions: &[Restriction],
    duration: Duration,
    restrict_prompt: &PromptRef,
) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Step 1: "up to 2" — a mass pick (labeled, NOT gated).
    let chosen = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 0, 2, restrict_prompt)?;
    for &restriction in restrictions {
        ops.extend(
            Simultaneous::Restrict {
                targets: chosen.clone(),
                restriction,
                duration: duration.clone(),
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        return bounce_if_blue(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| bounce_if_blue(ctx)))
}

fn bounce_if_blue(ctx: &Ctx) -> RunResult {
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| is_blue(d)) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &BOUNCE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-104",
    name: "ポジトロンレーザー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(6),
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
                "[Main] Up to 2 of your opponent's Digimon can't attack or block until the end of your opponent's next turn. Then, if you have a blue Digimon in play, return 1 of your opponent's suspended Digimon to its owner's hand. (Trash all of its digivolution cards.)",
                "【メイン】次の相手のターン終了時まで、相手のデジモン2体まではアタックとブロックができない。その後、青の自分のデジモンがいるとき、レスト状態の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】在下一個對方回合結束前，對方至多2隻數碼寶貝無法攻擊和格擋。之後，場上存在我方藍色數碼寶貝時，將對方1隻休息狀態的數碼寶貝放回手牌。廢除該數碼寶貝持有的進化元卡。",
                "【主要】直到下个对方的回合结束时为止，对方的最多2只数码宝贝无法进行攻击和阻挡。此后，当我方的场上存在蓝色数码宝贝时，将对方处于休息状态的1只数码宝贝放回到其手牌中，丢弃该数码宝贝的所有进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Up to 2 of your opponent's Digimon can't attack for the turn. Then, if you have a blue Digimon in play, return 1 of your opponent's suspended Digimon to its owner's hand. (Trash all of its digivolution cards.)",
                "【セキュリティ】このターンの間、相手のデジモン2体まではアタックできない。その後、青の自分のデジモンがいるとき、レスト状態の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【安全區】此回合內，對方至多2隻數碼寶貝無法攻擊。之後，場上存在我方藍色數碼寶貝時，將對方1隻休息狀態的數碼寶貝放回手牌。廢除該數碼寶貝持有的進化元卡。",
                "【安防】本回合中，对方的最多2只数码宝贝无法进行攻击。此后，当我方的场上存在蓝色数码宝贝时，将对方1只休息状态的数码宝贝放回到其手牌中，丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                positron_laser(
                    ctx,
                    &[Restriction::Attack, Restriction::Block],
                    Duration::UntilEndOfOpponentsNextTurn,
                    &RESTRICT_PICK,
                )
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    positron_laser(
                        ctx,
                        &[Restriction::Attack],
                        Duration::ThisTurn,
                        &RESTRICT_PICK_SEC,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green source on p0's field satisfies the §4-22 colour requirement for this green Option.
    static GREEN_SRC: CardDef = CardDef {
        number: "T-GRN",
        name: "Grnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_SRC: CardDef = CardDef {
        number: "T-BLU",
        name: "Blumon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] with a blue Digimon in play: restrict 1 opponent (attack + block) AND bounce a
    // suspended opponent Digimon to hand.
    #[test]
    fn main_restricts_and_bounces_with_blue() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &BLUE_SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GRN"], false)); // green §4-22 source
        g.players[0].battle.push(inst(2, &["T-BLU"], false)); // the blue Digimon gates step 2
        g.players[0].hand = vec!["BT3-104".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // restrict target
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended → bounce target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { max: 2, .. } => {
                    // step 1 restrict pick → choose the unsuspended foe (iid 10).
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Restrict(Restriction::Attack)),
                        "restriction is applied before the return question"
                    );
                    // step 2 bounce pick → the suspended foe (iid 11).
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        // iid 10 is restricted from attacking and blocking.
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert!(
            foe.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Attack))
        );
        assert!(
            foe.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Block))
        );
        // iid 11 was bounced to its owner's hand.
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11), "bounced");
        assert!(c.players[1].hand.iter().any(|x| x == "T-FOE"));
    }

    // effect[1] [Security]: restrict-attack-only-for-the-turn + bounce, driven from the security stack.
    #[test]
    fn security_restricts_attack_for_turn_and_bounces_with_blue() {
        let reg = Registry::new(vec![&CARD, &BLUE_SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-BLU"], false)); // the blue Digimon gates step 2
        g.players[1].battle.push(inst(1, &["T-FOE"], false)); // attacker (restrict target)
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended → bounce target
        g.players[0].security = vec!["BT3-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { max: 2, .. } => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(
            foe.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Attack)),
            "restricted from attacking via [Security]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended foe bounced via [Security]"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-FOE"));
    }

    // [Main] with NO blue Digimon: restriction still applies, but the bounce is skipped (no step-2
    // prompt even though a suspended opponent exists).
    #[test]
    fn main_no_bounce_without_blue() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GRN"], false)); // green source only — no blue
        g.players[0].hand = vec!["BT3-104".into()];
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended, but no blue → no bounce
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // only the step-1 restrict pick should appear; choose the suspended foe to restrict.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        // The foe is still on the field (NOT bounced) and is restricted.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "not bounced"
        );
        assert!(
            c.players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Attack))
        );
    }

    // Regression: "a blue Digimon in play" is the Digimon's CURRENT colour. The green
    // source an effect made blue (§2-2 gained colour, Q1728) IS a blue Digimon — step 2 bounces.
    // (The printed read answered "green" and skipped the bounce.)
    #[test]
    fn main_bounces_with_a_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        let mut src = inst(1, &["T-GRN"], false); // printed GREEN
        src.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT3-104".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![11])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the source is blue NOW, so step 2 bounced the suspended foe"
        );
    }
}
