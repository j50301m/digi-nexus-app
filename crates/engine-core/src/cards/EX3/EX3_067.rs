//! EX3-067 Sourai（蒼雷） — Blue Option, play cost 4, rarity U.
//! Effect: [Main] Trash the top 4 digivolution cards of 1 of your opponent's Digimon. Until the end
//!         of your opponent's turn, all of your opponent's Digimon with no digivolution cards can't
//!         attack.
//! Inherited: (none — Options have no inherited box)
//! Security: [Security] Activate this card's [Main] effect.
//! Whole-side period restrictions re-read recipients (§15-11-2-2/3).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_067::TRASH_PICK;

fn main_effect(ctx: &Ctx) -> RunResult {
    let all_opp = ctx.all_digimons(Filter::opponent_digimon());
    if all_opp.is_empty() {
        return lock_bare(ctx);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(all_opp.clone(), 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return lock_bare(ctx);
    };
    let ops = vec![Op::TrashTopDigivolution {
        iid: target,
        count: 4,
    }];
    Ok(Outcome::then_sequence(ops, |ctx, _| lock_bare(ctx)))
}

fn lock_bare(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Attack),
        max_digivolution_cards: Some(0),
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-067",
    name: "蒼雷",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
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
                "[Main] Trash the top 4 digivolution cards of 1 of your opponent's Digimon. Until the end of your opponent's turn, all of your opponent's Digimon with no digivolution cards can't attack.",
                "【メイン】相手のデジモン1体の進化元を、上から4枚破棄する。次の相手のターン終了まで、進化元を持たない相手のデジモン全てはアタックできない。",
                "【主要】從最上面廢除對方1隻數碼寶貝的進化元卡4張。在下一個對方回合結束前，對方未持有進化元的數碼寶貝全數無法攻擊。",
                "【主要】丢弃对方1只数码宝贝最上方的4张进化源。直到下个对方的回合结束为止，对方所有没有进化源的数码宝贝无法进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx),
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
        name: "Bluesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Base3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Under4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L5: CardDef = CardDef {
        number: "T-L5",
        name: "Under5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static L6: CardDef = CardDef {
        number: "T-L6",
        name: "Top6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn cant_attack(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::state::restriction_active(g, reg, iid, Restriction::Attack)
    }

    // [Main]: trash the top 4 digivolution cards of a 5-card opponent stack (→ lone top, no
    // digivolution cards) and restrict it + an already-bare opponent Digimon; a Digimon that keeps
    // digivolution cards is NOT restricted.
    #[test]
    fn main_trashes_top4_and_restricts_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC, &L3, &L4, &L5, &L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // §4-22 blue source
        g.players[0].hand = vec!["EX3-067".into()];
        // A 5-card stack: after trashing 4 digivolution cards → only the top remains (no dv cards).
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L4", "T-L5", "T-L4", "T-L6"]));
        // Already bare (no digivolution cards) → restricted too.
        g.players[1].battle.push(inst(11, &["T-L3"]));
        // Keeps digivolution cards (a 2-card stack, untouched) → NOT restricted.
        g.players[1].battle.push(inst(12, &["T-L3", "T-L4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("10 present");
        assert_eq!(
            t.stack(),
            &["T-L6".to_string()],
            "top 4 digivolution cards trashed"
        );
        assert!(
            cant_attack(c, &reg, 10),
            "the stripped Digimon (now bare) can't attack"
        );
        assert!(
            cant_attack(c, &reg, 11),
            "the already-bare Digimon can't attack"
        );
        assert!(
            !cant_attack(c, &reg, 12),
            "a Digimon that keeps digivolution cards is unaffected"
        );
    }

    // Box coverage: effect[1] `[Security]` — p0 attacks the security stack and p1's
    // revealed Sourai runs the same body from p1's seat, stripping the ATTACKER's digivolution
    // cards and restricting the now-bare attacking-side Digimon.
    #[test]
    fn security_trashes_top4_and_restricts_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &L5, &L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        // The attacker: a 5-card stack → after 4 digivolution cards go, only the top remains.
        g.players[0]
            .battle
            .push(inst(1, &["T-L3", "T-L4", "T-L5", "T-L4", "T-L6"]));
        g.players[0].battle.push(inst(2, &["T-L3"])); // already bare → restricted too
        g.players[1].security = vec!["EX3-067".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        let t = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the attacker survives (the security card was an Option)");
        assert_eq!(
            t.stack(),
            &["T-L6".to_string()],
            "the [Security] body trashed the attacker's top 4 digivolution cards"
        );
        assert!(
            cant_attack(c, &reg, 1),
            "the stripped attacker can't attack"
        );
        assert!(
            cant_attack(c, &reg, 2),
            "the already-bare Digimon can't attack"
        );
    }

    // [Main] with no opponent Digimon → nothing happens (no trash, no restriction).
    #[test]
    fn main_no_opponent_digimon_is_noop() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX3-067".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX3-067".to_string()),
            "the Option was used"
        );
    }
    #[test]
    fn security_sourai_live_aura_lasts_until_next_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            game.players[owner].security = vec![SecCard::down("EX3-067".into())];
            game.players[1 - owner].battle = vec![
                witness::instance(10, &["ST1-03"]),
                witness::instance(11, &["ST1-03"]),
            ];
            game.players[1 - owner].hand = vec!["ST1-03".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                11,
                Restriction::Attack
            ));
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert!(
                    crate::restriction_active(engine.game(), &registry, 11, Restriction::Attack),
                    "the next opponent end has not occurred"
                );
            }
            assert!(
                !legal_actions(engine.game(), &registry)
                    .unwrap()
                    .contains(&Action::Attack {
                        attacker: 11,
                        target: crate::AttackTargetData::Player
                    })
            );
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: 1 - owner,
                        idx: 0
                    }
                ),
                StepResult::Idle
            );
            assert!(
                crate::restriction_active(engine.game(), &registry, 100, Restriction::Attack),
                "a late bare recipient is covered even after the Option was trashed"
            );
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for target in [10, 11, 100] {
                assert!(!crate::restriction_active(
                    engine.game(),
                    &registry,
                    target,
                    Restriction::Attack
                ));
            }
        }
    }
}
