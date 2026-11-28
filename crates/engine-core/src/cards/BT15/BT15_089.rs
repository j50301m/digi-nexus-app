//! BT15-089 Meteor Wing（メテオウィング） — option / red / Lv.— / DP — / play 4 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP15000以下の相手のデジモン1体を消滅させる。相手のセキュリティ1枚ごとに、このDP消滅効果の上限-2000。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_089::DELETE_PICK;

fn main_delete(ctx: &Ctx) -> RunResult {
    // "15000 DP or less, minus 2000 per opponent security card" — live opponent security count (Q2587).
    let opp = 1 - ctx.controller;
    let sec = ctx.game.security_len(opp) as i32;
    let cap = CardNumber::new(15000_i32)
        .minus(CardNumber::new(sec).times(2000))
        .plus(ctx.dp_deletion_cap_bonus());
    if cap < 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-089",
    name: "メテオウィング",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Main] Delete 1 of your opponent's Digimon with 15000 DP or less. For each of your opponent's security cards, remove 2000 from this DP deletion effect's maximum.",
                "【メイン】DP15000以下の相手のデジモン1体を消滅させる。相手のセキュリティ1枚ごとに、このDP消滅効果の上限-2000。",
                "【主要】消滅對方1隻DP值15000以下的數碼寶貝。對方安全區每有1張卡片，此DP消滅效果的上限-2000。",
                "【主要】消灭对方1只DP不高于15000的数码宝贝。对方每持有1张安防卡牌，此DP消灭效果的上限-2000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_9000: CardDef = CardDef {
        number: "T-9K",
        name: "Ninemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_11000: CardDef = CardDef {
        number: "T-11K",
        name: "Elevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] with 3 opponent security cards: cap = 15000 − 6000 = 9000 (Q2587). The 9000-DP Digimon is
    // legal, the 11000 is not.
    #[test]
    fn cap_reduced_by_three_security_to_9000() {
        let reg = Registry::new(vec![&CARD, &RED3, &FOE_9000, &FOE_11000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-R3")); // red §4-22 colour
        g.players[0].hand = vec!["BT15-089".into()];
        g.players[1].battle.push(inst(10, "T-9K")); // 9000 — legal at cap 9000
        g.players[1].battle.push(inst(11, "T-11K")); // 11000 — NOT legal
        g.players[1].security = vec!["T-R3".into(), "T-R3".into(), "T-R3".into()]; // 3 cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "cap 9000: only the 9000 is legal"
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
            "the 9000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 survives"
        );
    }

    // [Security]: activate this card's [Main] delete effect (shares the same handler as [Main]).
    #[test]
    fn security_activates_main_delete() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK89",
            name: "Attackmon89",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ATK89")); // attacker, 5000 DP — within the full 15000 cap
        g.players[0].security = vec!["BT15-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&1), "the attacker is within the DP cap");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the [Security] activation deleted the attacker"
        );
    }

    // With no security, the cap is the full 15000 — both the 9000 and the 11000 are legal.
    #[test]
    fn cap_full_15000_with_no_security() {
        let reg = Registry::new(vec![&CARD, &RED3, &FOE_9000, &FOE_11000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-R3"));
        g.players[0].hand = vec!["BT15-089".into()];
        g.players[1].battle.push(inst(10, "T-9K"));
        g.players[1].battle.push(inst(11, "T-11K"));
        // no opponent security
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && options.contains(&11),
                        "cap 15000: both legal"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 deleted at full cap"
        );
    }
}
