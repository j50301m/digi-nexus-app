//! BT12-099 Pyro Dragons（九頭龍陣） — option / red / Lv.— / DP — / play 4 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP6000以下の相手のデジモン1体を消滅させる。その後、このターンの間、特徴に「ハイブリッド体」を持つ自分のデジモン1体をDP+3000し、そのデジモンでプレイヤーにアタックできる。
//! Inherited: (none)
//! Security: 【セキュリティ】DP6000以下の相手のデジモン1体を消滅させる。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_099::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt12_099::DELETE_PICK;

/// Your [Hybrid]-trait field Digimon that could legally declare an attack on the PLAYER right now
/// (§11-2 via the single legality source `Ctx::can_effect_attack`).
fn hybrid_player_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt12_099::TRAIT_EXACT_1),
    )
    .into_iter()
    .filter(|a| ctx.can_effect_attack(a, OptionalAttackScope::Player))
    .collect()
}

fn main_pyro(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // 1. Delete 1 opponent Digimon with effective DP ≤ 6000.
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid });
    }
    if ops.is_empty() {
        then_hybrid_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            then_hybrid_attack(ctx)
        }))
    }
}

fn then_hybrid_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // 2. "Then, you may have 1 [Hybrid] Digimon get +3000 DP and attack a player with it." (Q2233:
    // the candidate must be able to attack the player right now; Q2234: it's a real attack.)
    let attackers = hybrid_player_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::ModifyDp {
            iid: attacker.clone(),
            delta: 3000,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::OptionalDigimonAttack {
            attacker,
            scope: OptionalAttackScope::Player,
            end_of_turn: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn security_pyro(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-099",
    name: "九頭龍陣",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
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
                "[Security] Delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【セキュリティ】DP6000以下の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻DP值6000以下的數碼寶貝。",
                "【安防】消灭对方1只DP不高于6000的数码宝贝。",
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
                "[Main] Delete 1 of your opponent's Digimon with 6000 DP or less. Then, you may have 1 of your Digimon with the [Hybrid] trait get +3000 DP for the turn and attack a player with it.",
                "【メイン】DP6000以下の相手のデジモン1体を消滅させる。その後、このターンの間、特徴に「ハイブリッド体」を持つ自分のデジモン1体をDP+3000し、そのデジモンでプレイヤーにアタックできる。",
                "【主要】消滅對方1隻DP值6000以下的數碼寶貝。之後，在這個回合，我方1隻擁有「混合體」特徵的數碼寶貝的DP值+3000，並可以使用該數碼寶貝攻擊玩家。",
                "【主要】消灭对方1只DP不高于6000的数码宝贝。此后，本回合中，我方1只拥有“混合体”特征的数码宝贝DP+3000，并可以用该数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_pyro(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_pyro(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // §4-22 red colour fodder + a [Hybrid] attacker.
    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid, // ⇒ effective trait "Hybrid"
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5K: CardDef = CardDef {
        number: "T-F5K",
        name: "Foe5kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE7K: CardDef = CardDef {
        number: "T-F7K",
        name: "Foe7kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Main]: delete a ≤6000 opponent (the 7000 is not a target), then the [Hybrid] gets +3000 and
    // attacks the player. p1 has no security → the player attack wins.
    #[test]
    fn main_deletes_le6000_then_hybrid_attacks_player() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &FOE5K, &FOE7K]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-099".into()];
        let mut h = inst(1, &["T-HY"]); // settled, can attack
        h.entered_turn = 1;
        g.players[0].battle.push(h);
        g.players[1].battle.push(inst(10, &["T-F5K"])); // 5000 → deletable
        g.players[1].battle.push(inst(11, &["T-F7K"])); // 7000 → NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        !options.contains(&11),
                        "7000 DP is not a ≤6000 delete target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    e.answer_choice(Answer::Bool(true))
                } // do the attack
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤6000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "7000 survives"
        );
        // The [Hybrid] gained +3000 (4000 → 7000) and attacked: it is suspended.
        let h = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(h.suspended, "the [Hybrid] attacked the player (suspended)");
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "+3000 DP for the turn"
        );
    }

    // [Main]: declining the optional attack only deletes.
    #[test]
    fn main_decline_attack_only_deletes() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &FOE5K]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-099".into()];
        let mut h = inst(1, &["T-HY"]);
        h.entered_turn = 1;
        g.players[0].battle.push(h);
        g.players[1].battle.push(inst(10, &["T-F5K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "deleted");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "did not attack"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000,
            "no +3000 when declined"
        );
    }

    // [Security]: delete only (≤6000), no attack clause.
    #[test]
    fn security_deletes_le6000_only() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &FOE5K, &FOE7K]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-HY"])); // p1 attacker (also a [Hybrid], but no grant)
        g.players[1].battle.push(inst(10, &["T-F5K"]));
        g.players[1].battle.push(inst(11, &["T-F7K"]));
        g.players[0].security = vec!["BT12-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤6000 targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] deleted the ≤6000"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "7000 survives"
        );
    }
}
