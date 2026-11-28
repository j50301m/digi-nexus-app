//! EX2-073 Gallantmon: Crimson Mode（デュークモン：クリムゾンモード） — Digimon / Red / Lv.7 / DP 15000 / play 15 / Mega / Virus /
//!   [Holy Warrior].
//! Digivolve: Red Lv.6: Cost 6.
//! [Effect]
//!   [When Digivolving] Delete all of your opponent's Digimon with the highest DP.
//!   [When Attacking] Trash the top card of your opponent's security stack. Add 1 to the number of
//!     cards trashed by this effect for every 10 cards in your opponent's trash.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3366, Q3367, §13.

use crate::cards::prelude::*;

fn when_digivolving_delete_highest(ctx: &Ctx) -> RunResult {
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    let mut ops: Vec<Op> = Vec::new();
    // "with the highest DP" — the max effective DP, then every Digimon tied at it (recomputed live).
    let max = CardNumber::highest(opp.iter().map(|i| ctx.dp(i)));
    if max.exists() {
        ops.extend(
            Simultaneous::Delete {
                targets: opp.iter().filter(|&i| ctx.dp(i) == max).cloned().collect(),
            }
            .into_ops(),
        );
    }
    Ok(Outcome::Sequence(ops))
}

fn when_attacking_trash_security(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let trash_size = ctx.game.trash_len(opp);
    // 1 base + 1 per full 10 cards in the opponent's trash.
    let n = (1 + trash_size / 10).min(u8::MAX as usize) as u8;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-073",
    name: "デュークモン：クリムゾンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(6),
        cost: 6,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete all of your opponent's Digimon with the highest DP.",
                "【進化時】最もDPが高い相手のデジモン全てを消滅させる。",
                "【進化時】消滅對方全數DP值最高的數碼寶貝。",
                "【进化时】消灭对方所有DP最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash the top card of your opponent's security stack. Add 1 to the number of cards trashed by this effect for every 10 cards in your opponent's trash.",
                "【アタック時】相手のセキュリティを上から1枚破棄する。相手のトラッシュ10枚ごとに、この効果で破棄する枚数を+1する。",
                "【攻擊時】從對方安全區最上面廢除1張卡片。對方的廢卡區每有10張卡片，使用此效果可以廢除的卡片張數+1。",
                "【攻击时】丢弃对方安防区最上方的1张卡牌。对方的废弃区中每有10张卡牌，通过此效果丢弃的张数+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_delete_highest(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: delete ALL tied-highest-DP opponent Digimon, leaving the lower ones.
    #[test]
    fn digivolve_deletes_all_highest_dp() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &HIGH, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX2-073".into()];
        g.players[0].deck = vec!["T-LOW".into(); 3]; // §8-1-3 draw source
        g.players[1].battle.push(inst(10, &["T-HIGH"])); // 11000 (tied highest)
        g.players[1].battle.push(inst(11, &["T-HIGH"])); // 11000 (tied highest)
        g.players[1].battle.push(inst(12, &["T-LOW"])); // 5000 (survives)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both 11000s deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 5000 survives"
        );
    }

    fn suspended(iid: crate::Iid, card: &str) -> Instance {
        let mut i = inst(iid, &[card]);
        i.suspended = true;
        i
    }

    // [When Attacking]: trash 1 + (opp trash / 10) security cards. 23 trash → +2 → 3 total.
    // Attack a suspended Digimon (not the player) so no §13 security CHECK pops an extra card — the
    // security-count delta is purely the effect's trash.
    #[test]
    fn attack_trashes_security_scaled_by_trash() {
        let reg = Registry::new(vec![&CARD, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-073"]));
        g.players[1].battle.push(suspended(10, "T-LOW")); // battle target
        g.players[1].trash = vec!["T-LOW".into(); 23]; // 23 / 10 = +2 → trash 3
        g.players[1].security = vec!["T-LOW".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "3 of 5 security cards trashed (1 + 23/10)"
        );
    }

    // Fewer than 10 cards in the opponent's trash → just 1 security card trashed.
    #[test]
    fn attack_trashes_one_security_with_small_trash() {
        let reg = Registry::new(vec![&CARD, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-073"]));
        g.players[1].battle.push(suspended(10, "T-LOW"));
        g.players[1].trash = vec!["T-LOW".into(); 9]; // < 10 → +0
        g.players[1].security = vec!["T-LOW".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[1].security.len(),
            2,
            "only 1 security card trashed"
        );
    }
}
