//! BT9-100 Grandis Scissor（グランディスシザー） — Green Option, play cost 4.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. Then, unsuspend 1 of your Digimon with
//!         [Insectoid] in its traits, and it may attack your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon or Tamers.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q1903, Q1904, Q1905, §11-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_100::SEC_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt9_100::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt9_100::UNSUSPEND_PICK;

/// The opponent-side Digimon-OR-Tamer pool (the [Security] target — both share the `battle` Vec).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let mut pool = ctx.all_digimons(Filter::opponent_digimon());
    let tamers = ctx.all_digimons(Filter::opponent_digimon().card_type(Some(CardType::Tamer)));
    pool.extend(tamers);
    pool
}

fn main_grandis(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| unsuspend_and_attack(ctx),
        ));
    }
    unsuspend_and_attack(ctx)
}

fn unsuspend_and_attack(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt9_100::TRAIT_EXACT_1),
        false,
        &UNSUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: iid.clone() }],
        move |_ctx, _| {
            Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                attacker: iid,
                scope: OptionalAttackScope::Digimon,
                end_of_turn: false,
            }]))
        },
    ))
}

fn security_suspend(ctx: &Ctx) -> RunResult {
    let pool = opponent_digimon_or_tamer(ctx);
    let Some(iid) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &SEC_SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-100",
    name: "グランディスシザー",
    card_type: CardType::Option,
    colors: &[Color::Green],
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
                "[Security] Suspend 1 of your opponent's Digimon or Tamers.",
                "【セキュリティ】相手のデジモンかテイマー1体をレストさせる。",
                "【安全區】使對方1隻數碼寶貝或馴獸師休息。",
                "【安防】将对方的1只数码宝贝或1张驯兽师转换为休息状态。",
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, unsuspend 1 of your Digimon with [Insectoid] in its traits, and it may attack your opponent’s Digimon.",
                "【メイン】相手のデジモン1体をレストさせる。その後、特徴に「昆虫型」を持つ自分のデジモン1体をアクティブにし、そのデジモンで相手のデジモンにアタックできる。",
                "【主要】使對方1隻數碼寶貝休息。之後，將我方1隻擁有「昆蟲型」特徵的數碼寶貝置為活動狀態，並可使用該數碼寶貝攻擊對方的數碼寶貝。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，可以将我方1只拥有“昆虫型”特征的数码宝贝转换为活跃状态，并用该数码宝贝攻击对方的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grandis(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green [Insectoid] Digimon — the unsuspend-and-attack target.
    static BUG: CardDef = CardDef {
        number: "T-BUG",
        name: "Bugmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [Main]: suspends an opponent Digimon, unsuspends a suspended Insectoid, and offers the
    // Digimon-only attack (declined here — just assert the suspend/unsuspend landed).
    #[test]
    fn main_suspends_opponent_then_unsuspends_insectoid() {
        let reg = Registry::new(vec![&CARD, &GREEN, &BUG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-100".into()];
        g.players[0].battle.push(inst(1, "T-GRN", false)); // §4-22 colour source
        let mut bug = inst(2, "T-BUG", true); // suspended Insectoid (not played this turn)
        bug.entered_turn = 1;
        g.players[0].battle.push(bug);
        g.players[1].battle.push(inst(10, "T-FOE", false)); // opponent Digimon to suspend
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
                // The optional Digimon-only attack pick is `min == 0` and also offers iid 10 — DECLINE
                // it (this test only asserts the suspend/unsuspend landed), so it must be matched
                // before the mandatory iid-10 suspend pick (`min >= 1`).
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the opponent Digimon (mandatory)
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .suspended,
                        "suspend before selecting Insectoid"
                    );
                    e.answer_choice(Answer::Iids(vec![2])) // unsuspend the Insectoid
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent Digimon suspended"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "own Insectoid unsuspended"
        );
    }

    #[test]
    fn cross_zero_attack_reads_unsuspend_and_only_offers_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN, &BUG, &FOE]);
        for attack in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 0;
            g.next_iid = 20;
            g.players[0].hand = vec![CARD.number.into()];
            let mut bug = inst(2, BUG.number, true);
            bug.entered_turn = 1;
            g.players[0].battle.push(bug);
            g.players[1].battle.push(inst(10, FOE.number, false));
            g.players[1].security = vec![GREEN.number.into(); 2];
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![10])),
                StepResult::AwaitDecision
            );
            assert!(e.game().players[1].battle[0].suspended);
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![2])),
                StepResult::AwaitDecision
            );
            assert!(!e.game().players[0].battle[0].suspended);
            assert!(e.game().memory < 0);
            assert!(
                matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, min: 0, .. } if options == &[10])
            );
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                e.answer_choice(Answer::Iids(if attack { vec![10] } else { vec![] })),
                StepResult::Idle
            );
            assert_eq!(e.committed().players[1].security.len(), 2);
            assert_eq!(e.committed().players[1].battle.is_empty(), attack);
        }
    }

    // [Security]: suspends an opponent Digimon OR Tamer — here a Tamer is a valid target.
    #[test]
    fn security_suspends_digimon_or_tamer() {
        let reg = Registry::new(vec![&CARD, &GREEN, &TAMER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-GRN", false)); // p1's attacker
        g.players[1].battle.push(inst(11, "T-TMR", false)); // p1's Tamer — a [Security] target
        g.players[0].security = vec!["BT9-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut suspended_tamer = false;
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    suspended_tamer = true;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            suspended_tamer,
            "the Tamer was offered as a [Security] suspend target"
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "the opponent Tamer was suspended by the [Security] effect"
        );
    }
}
