//! BT12-100 Final Xros Blade（ファイナルクロスブレード） — Red Option, play cost 9, [Xros Heart].
//! Effect: [Main] Delete 1 of your opponent's Digimon. Then, you may unsuspend 1 of your
//!         [Shoutmon X7: Superior Mode]s and attack a player with it.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's Digimon.
//! Q&A: Q2235 — the attack clause does NOT let a Digimon that can't attack (e.g. summoning-sick)
//!      attack. Q2236 — the granted attack IS a real §11-2 attack, so [When Attacking] activates.
//!
//! Delete resolves before the independent optional unsuspend step. The attack then reads the
//! actual board: Q2235 does not waive sickness, and does not forbid the earlier unsuspend.
//! The effect attack targets only the player (Q2236).

use crate::card_query::catalog::bt12_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_100::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt12_100::DELETE_PICK;

fn main_final_xros(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            |ctx, _| unsuspend_and_attack(ctx),
        )),
        None => unsuspend_and_attack(ctx),
    }
}

fn unsuspend_and_attack(ctx: &Ctx) -> RunResult {
    let candidates = ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_1));
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(candidates, 0, 1, &ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend {
            iid: attacker.clone(),
        }],
        move |_, _| {
            Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                attacker,
                scope: OptionalAttackScope::Player,
                end_of_turn: false,
            }]))
        },
    ))
}

fn security_final_xros(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-100",
    name: "ファイナルクロスブレード",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(9),
    traits: &[crate::TypeTrait::XROS_HEART],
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
                "[Security] Delete 1 of your opponent's Digimon.",
                "【セキュリティ】相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻數碼寶貝。",
                "【安防】消灭对方的1只数码宝贝。",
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
                "[Main] Delete 1 of your opponent's Digimon. Then, you may unsuspend 1 of your [Shoutmon X7: Superior Mode]s and attack a player with it.",
                "【メイン】相手のデジモン1体を消滅させる。その後、自分の「シャウトモンX7：スペリオルモード」1体をアクティブにし、そのデジモンでプレイヤーにアタックできる。",
                "【主要】消滅對方1隻數碼寶貝。之後，將我方1隻「咆哮獸X7：卓越型態」置為活動狀態，並可使用該數碼寶貝攻擊玩家。",
                "【主要】消灭对方的1只数码宝贝。此后，将我方的1只“高吼兽X7：卓越形态”转换为活跃状态，并可以用该数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_final_xros(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_final_xros(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The named finisher (the attacker) — red so it also satisfies §4-22 colour.
    static X7: CardDef = CardDef {
        number: "T-X7",
        name: "シャウトモンX7：スペリオルモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(17000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A non-X7 red colour source (for the §4-22 colour requirement in the no-X7 test).
    static RED3: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [Main]: delete an opponent Digimon, then unsuspend a SUSPENDED X7 and attack the player. p1 has
    // no security → the player attack wins.
    #[test]
    fn main_deletes_then_unsuspends_x7_and_attacks_player() {
        let reg = Registry::new(vec![&CARD, &X7, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-100".into()];
        // A SUSPENDED, settled X7 — the clause unsuspends it so it can attack (Q2235 needs not-sick).
        let mut x = inst(1, &["T-X7"], true);
        x.entered_turn = 1;
        g.players[0].battle.push(x);
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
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
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "delete resolves before the independent unsuspend question"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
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
            "opponent Digimon deleted"
        );
        // X7 was unsuspended then attacked the player → it ends suspended again.
        let x = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            x.suspended,
            "X7 unsuspended then attacked the player (now suspended)"
        );
    }

    // [Main]: no X7 on board → only the delete happens (the optional clause is skipped, no gate).
    #[test]
    fn main_without_x7_only_deletes() {
        let reg = Registry::new(vec![&CARD, &FOE, &RED3]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-100".into()];
        g.players[0].battle.push(inst(1, &["T-RED"], false)); // a RED, non-X7 colour source
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_yesno = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if matches!(kind, DecisionKind::YesNo) {
                saw_yesno = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !saw_yesno,
            "no X7 ⇒ the optional attack clause is skipped (no yes/no gate)"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "still deleted"
        );
    }

    // [Security]: delete only.
    #[test]
    fn security_deletes_only() {
        let reg = Registry::new(vec![&CARD, &X7, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-X7"], false)); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[0].security = vec!["BT12-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] deleted"
        );
    }
}
