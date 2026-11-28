//! ST2-14 Sorrow Blue（ソローブルー） — Blue Option, play cost 2.
//! Effect: [Main] Choose 1 of your opponent's Digimon with no digivolution cards. That
//!         Digimon can't attack or block until the end of your opponent's next turn.
//! Security: [Security] Choose 1 of your opponent's Digimon with no digivolution cards.
//!           That Digimon can't attack or block until the end of your next turn.
//! Inherited: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st2_14::RESTRICT_PROMPT;

fn sorrow(ctx: &Ctx, duration: Duration) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        false,
        &RESTRICT_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .flat_map(|iid| {
                [
                    Op::Restrict {
                        iid: iid.clone(),
                        restriction: Restriction::Attack,
                        duration: duration.clone(),
                    },
                    Op::Restrict {
                        iid,
                        restriction: Restriction::Block,
                        duration: duration.clone(),
                    },
                ]
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST2-14",
    name: "ソローブルー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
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
                "[Main] Choose 1 of your opponent's Digimon with no digivolution cards. That Digimon can't attack or block until the end of your opponent's next turn.",
                "【メイン】進化元を持たない相手のデジモン1体を選ぶ。そのデジモンは次の相手のターン終了時までアタックとブロックができない。",
                "【主要】選擇對方1隻沒有進化元的數碼寶貝。在下一個對方回合結束前該數碼寶貝不能攻擊和格擋。",
                "【主要】选择对方1只没有进化源的数码宝贝，使其直到下个对方的回合结束时为止无法进行攻击和阻挡。",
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
                "[Security] Choose 1 of your opponent's Digimon with no digivolution cards. That Digimon can't attack or block until the end of your next turn.",
                "【セキュリティ】進化元を持たない相手のデジモン1体を選ぶ。そのデジモンは次の自分のターン終了時までアタックとブロックができない。",
                "【安全區】選擇對方1隻沒有進化元的數碼寶貝。在下一個我方回合結束前該數碼寶貝不能攻擊和格擋。",
                "【安防】选择对方1只没有进化源的数码宝贝，使其直到下个我方的回合结束时为止无法进行攻击和阻挡。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| sorrow(ctx, Duration::UntilEndOfOpponentsNextTurn),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| sorrow(ctx, Duration::UntilEndOfYourNextTurn),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Blumon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A <Blocker> Digimon, used to prove a can't-block restriction excludes it from blocking.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn one(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_restricts_only_a_no_digivolution_opponent() {
        // p1 has a "naked" Digimon (iid 10, stack len 1) and one WITH a digivolution card
        // (iid 11). [Main] may only target the naked one; it gains can't-attack + can't-block.
        let reg = Registry::new(vec![&CARD, &BLUE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom so the use cost doesn't end the turn
        g.players[0].hand = vec!["ST2-14".into()];
        g.players[0].battle.push(one(1, "T-BLU")); // §4-22 Blue color requirement
        g.players[1].battle.push(one(10, "T-BLU")); // naked ⇒ eligible
        // has a digivolution card ⇒ not eligible
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["T-EGG".into(), "T-BLU".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only the naked Digimon (iid 10) is eligible ⇒ forced target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let naked = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            naked
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Attack))
        );
        assert!(
            naked
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Block))
        );
        let other = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert!(other.buffs().is_empty()); // the one with a digivolution card was untouchable
    }

    // §4-3-2: a FACE-DOWN digivolution card is still a digivolution card, so a Digimon carrying
    // only one is NOT a legal target — offering it would let the player lock something the card
    // may not touch.
    #[test]
    fn a_face_down_digivolution_card_keeps_the_target_off_the_list() {
        let reg = Registry::new(vec![&CARD, &BLUE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST2-14".into()];
        g.players[0].battle.push(one(1, "T-BLU")); // §4-22 Blue colour requirement
        g.players[1].battle.push(one(10, "T-BLU")); // bare ⇒ eligible
        g.players[1].battle.push(
            one(11, "T-BLU").with_facedown_digivolution(vec!["T-EGG".to_string()]), // not bare
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseDigimon { options, .. } =
            e.decision().expect("d").kind.selection_kind().clone()
        else {
            panic!("a Digimon pick");
        };
        assert_eq!(
            options,
            vec![10],
            "the Digimon with a face-down digivolution card is not offered"
        );
    }

    #[test]
    fn restricted_digimon_cannot_attack() {
        // A Digimon carrying a can't-attack restriction may not declare an attack (no-op).
        let reg = Registry::new(vec![&BLUE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        let mut atk = one(1, "T-BLU");
        atk.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Attack),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(atk);
        g.players[0].security = vec!["T-BLU".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle // illegal declaration ⇒ no-op
        );
        // the attack never happened: the attacker is not suspended, security untouched.
        assert!(!e.committed().players[1].battle[0].suspended);
        assert_eq!(e.committed().players[0].security.len(), 1);
    }

    #[test]
    fn restricted_digimon_cannot_block() {
        // A <Blocker> Digimon carrying a can't-block restriction is NOT offered as a
        // blocker, so the opponent's attack on the player proceeds without a block prompt.
        // (Load-bearing for the `!self.restricted(iid, Restriction::Block)` blocker-filter
        // line: without it, p0's <Blocker> would be offered and `act` would pause on a
        // block decision instead of resolving to Idle.)
        let reg = Registry::new(vec![&BLUE, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks the player
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[1].battle.push(one(1, "T-BLU")); // attacker (3000)
        let mut blk = one(2, "T-BLK"); // p0's <Blocker>, restricted from blocking
        blk.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Block),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(blk);
        g.players[0].security = vec!["T-BLU".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle // no block prompt — the restricted Blocker is excluded
        );
        assert!(!e.committed().players[0].battle[0].suspended); // never blocked (no suspend cost)
        assert_eq!(e.committed().players[0].security.len(), 0); // attack reached security
    }

    // box #1 [Security]: checked on the opponent's attack, the same body restricts one of the
    // ATTACKING player's no-digivolution Digimon (from the defender's seat "your opponent" is them).
    #[test]
    fn security_restricts_a_no_digivolution_attacker() {
        let reg = Registry::new(vec![&CARD, &BLUE, &EGG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.players[1].battle.push(one(10, "T-BLU")); // naked ⇒ eligible (and the attacker)
        // has a digivolution card ⇒ not eligible
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["T-EGG".into(), "T-BLU".into()]));
        g.players[0].security = vec!["ST2-14".into()];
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let naked = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the attacker");
        assert!(
            naked
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Attack))
        );
        assert!(
            naked
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Block))
        );
        let other = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("the stacked one");
        assert!(
            other.buffs().is_empty(),
            "the Digimon WITH a digivolution card was never a candidate"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }
}
