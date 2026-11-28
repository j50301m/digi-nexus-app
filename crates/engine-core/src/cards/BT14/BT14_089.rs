//! BT14-089 Mega Flame（メガフレイム） — option / red / Lv.— / DP — / play 4 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP6000以下の相手のデジモン1体を消滅させる。名称に「グレイモン」を含む自分のデジモンがいるなら、代わりに、最もDPの低い相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::card_query::catalog::bt14_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_089::DELETE_LOWEST_PICK;
use crate::decision::prompt::catalog::bt14_089::DELETE_PICK;

/// Whether the controller has a battle-area Digimon with [Greymon] in its name (effective name —
/// honours a card-info override).
fn controls_greymon(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
            && ctx.matches_name(&i.iid(), &query::NAME_CONTAINS_GREYMON)
    })
}

fn main_delete(ctx: &Ctx) -> RunResult {
    if controls_greymon(ctx) {
        // "delete 1 of your opponent's Digimon with the LOWEST DP instead" (Q2465: not a free choice).
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if opps.is_empty() {
            return Ok(Outcome::Nothing);
        }
        // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
        // neither sets nor ties the extreme — and with no DP-bearing opponent there is no
        // lowest DP at all, so nothing is deleted. `unwrap_or(0)` was a sentinel for that
        // case, not a DP.
        let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
        if !min_dp.exists() {
            return Ok(Outcome::Nothing);
        }
        let lowest: Vec<Iid> = opps
            .into_iter()
            .filter(|iid| ctx.dp(iid) == min_dp)
            .collect();
        let Some(target) = ctx
            .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    } else {
        // "Delete 1 of your opponent's Digimon with 6000 DP or less."
        let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT14-089",
    name: "メガフレイム",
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
                "[Main] Delete 1 of your opponent's Digimon with 6000 DP or less. If you have a Digimon with [Greymon] in its name, delete 1 of your opponent's Digimon with the lowest DP instead.",
                "【メイン】DP6000以下の相手のデジモン1体を消滅させる。名称に「グレイモン」を含む自分のデジモンがいるなら、代わりに、最もDPの低い相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值6000以下的數碼寶貝。若場上存在我方名稱包含「暴龍獸」的數碼寶貝，則替換成消滅對方1隻DP值最低的數碼寶貝。",
                "【主要】消灭对方1只DP不高于6000的数码宝贝。若我方场上存在名称中包含“暴龙兽”的数码宝贝，则效果改为消灭对方1只DP最低的数码宝贝。",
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

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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
    static FOE_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] no [Greymon]: delete a ≤6000-DP opponent Digimon (the high one is not a legal target).
    #[test]
    fn main_deletes_le6000_without_greymon() {
        let reg = Registry::new(vec![&CARD, &RED3, &FOE_LOW, &FOE_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-R3")); // red §4-22 colour, NOT a [Greymon]
        g.players[0].hand = vec!["BT14-089".into()];
        g.players[1].battle.push(inst(10, "T-LOW")); // 2000 DP — legal
        g.players[1].battle.push(inst(11, "T-HIGH")); // 12000 DP — NOT legal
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
                        "only the ≤6000 is legal"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 survived"
        );
    }

    // [Main] WITH a [Greymon]: must delete the LOWEST-DP opponent Digimon (the high one only when
    // it ties; here 2000 < 12000 so only the low one is offered — Q2465).
    #[test]
    fn main_deletes_lowest_dp_with_greymon() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &FOE_LOW, &FOE_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GREY")); // a [Greymon]
        g.players[0].hand = vec!["BT14-089".into()];
        g.players[1].battle.push(inst(10, "T-LOW")); // 2000 (lowest)
        g.players[1].battle.push(inst(11, "T-HIGH")); // 12000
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
                    assert_eq!(
                        options,
                        vec![10],
                        "only the lowest-DP (2000) is offered (Q2465)"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 survived"
        );
    }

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

    // [Security]: activate the [Main] effect — delete a ≤6000-DP opponent Digimon (no [Greymon]).
    #[test]
    fn security_activates_main_delete() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &FOE_LOW]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ATK89"));
        g.players[1].battle.push(inst(2, "T-LOW")); // deletable target (attacker's controller p1)
        g.players[0].security = vec!["BT14-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤6000-DP Digimon was deleted by the [Security] activation"
        );
    }
}
