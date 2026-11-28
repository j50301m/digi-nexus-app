//! BT14-092 Marching Fishes（マーチングフィッシィーズ） — Option / Blue / play 3
//! [Effect]
//!   [Main] Choose 1 of your Digimon. Until the end of your opponent's turn, 3 of your opponent's
//!     Digimon with as many or fewer digivolution cards as that Digimon can't attack or block.
//! [Inherited] (none)
//! [Security] 1 of your opponent's Digimon can't attack for the turn. Then, add this card to the hand.
//! Q&A: Q2467 the "as many or fewer digivolution cards as the chosen Digimon" eligibility is locked at
//!   activation — a targeted Digimon that later GAINS more digivolution cards STILL can't attack/block
//!   (the restriction was applied with a duration, so a later dvc increase doesn't lift it).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_092::CHOOSE_OWN_PICK;
use crate::decision::prompt::catalog::bt14_092::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt14_092::SEC_PICK;

fn main_restrict(ctx: &Ctx) -> RunResult {
    // "Choose 1 of your Digimon." (the threshold-setter — mandatory when a target exists)
    let Some(chosen) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &CHOOSE_OWN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let threshold = digivolution_card_count(ctx.game, chosen);
    // "3 of your opponent's Digimon with as many or fewer digivolution cards as that Digimon" —
    // candidates are opponent Digimon whose dvc count ≤ threshold (snapshot now, Q2467).
    let opp = 1 - ctx.controller;
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
                && inst.digivolution_len() <= threshold
        })
        .map(|inst| inst.iid())
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "3 of your opponent's Digimon" carries no "may": §15-1-5 mandatory, §1-3-2 as many as
    // possible — a forced `cap`-target pick, not an "up to".
    let cap = cands.len().min(3) as u8;
    let chosen_targets = ctx.pick_from_iids_prompt(cands, cap, cap, &RESTRICT_PICK)?;
    let mut ops = Vec::new();
    {
        let batch_targets = chosen_targets;
        ops.extend(
            Simultaneous::Restrict {
                targets: batch_targets.clone(),
                restriction: Restriction::Attack,
                duration: Duration::UntilNextTurn,
            }
            .into_ops(),
        );
        ops.extend(
            Simultaneous::Restrict {
                targets: batch_targets.clone(),
                restriction: Restriction::Block,
                duration: Duration::UntilNextTurn,
            }
            .into_ops(),
        );
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn security_restrict_attack_add_self(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your opponent's Digimon can't attack for the turn." (the security resolves on the
    // opponent's turn → `ThisTurn`.)
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_PICK)? {
        ops.push(Op::Restrict {
            iid: target,
            restriction: Restriction::Attack,
            duration: Duration::ThisTurn,
        });
    }
    // "Then, add this card to the hand."
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-092",
    name: "マーチングフィッシィーズ",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
                "[Security] 1 of your opponent's Digimon can't attack for the turn. Then, add this card to the hand.",
                "【セキュリティ】このターンの間、相手のデジモン1体はアタックできない。その後、このカードを手札に加える。",
                "【安全區】此回合內，對方1隻數碼寶貝無法攻擊。之後，將這張卡片加入手牌。",
                "【安防】本回合中，对方的1只数码宝贝无法进行攻击。此后，此卡牌加入手牌。",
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
                "[Main] Choose 1 of your Digimon. Until the end of your opponent's turn, 3 of your opponent's Digimon with as many or fewer digivolution cards as that Digimon can't attack or block.",
                "【メイン】自分のデジモン1体を選ぶ。相手のターン終了まで、進化元の枚数がそのデジモン以下の相手のデジモン3体はアタックとブロックができない。",
                "【主要】選擇我方1隻數碼寶貝。在對方回合結束前，對方3隻進化元卡張數少於等於該數碼寶貝的數碼寶貝無法攻擊和格擋。",
                "【主要】选择我方的1只数码宝贝。直到对方的回合结束为止，对方3只进化源张数不多于该数码宝贝进化源张数的数码宝贝无法攻击和阻挡。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_restrict(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_restrict_attack_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: choose own Digimon (2 dvc) → opp Digimon with ≤2 dvc can't attack/block; a 3-dvc opp
    // is NOT a candidate.
    #[test]
    fn main_restricts_le_threshold_opp() {
        let reg = Registry::new(vec![&CARD, &BLUE, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // own Digimon with 2 dvc (threshold = 2).
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "T-BLUE"]));
        g.players[0].hand = vec!["BT14-092".into()];
        // opp with 1 dvc (≤2 → candidate) and opp with 3 dvc (NOT a candidate).
        g.players[1].battle.push(inst(10, &["T-UND", "T-BLUE"])); // 1 dvc
        g.players[1]
            .battle
            .push(inst(11, &["T-UND", "T-UND", "T-UND", "T-BLUE"])); // 3 dvc
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, min, .. }
                    if min >= 1 && options.contains(&1) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤2-dvc opp is a candidate"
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
        // iid 10 carries an Attack AND Block restriction.
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the ≤2-dvc opp can't attack"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10).contains(&Modifier::Restrict(Restriction::Block)),
            "the ≤2-dvc opp can't block"
        );
    }

    // [Security]: 1 opponent Digimon can't attack for the turn; add this card to hand.
    #[test]
    fn security_restricts_attack_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-BLUE"])); // p1 attacker
        g.players[0].security = vec!["BT14-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 1).contains(&Modifier::Restrict(Restriction::Attack)),
            "the opponent Digimon can't attack"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT14-092".to_string()),
            "Marching Fishes added to hand"
        );
    }
}
