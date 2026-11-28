//! EX1-067 Baptism by Fire!（炎の洗礼！！） — option / red / Lv.— / DP — / play 3 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】≪ブロッカー≫を持つDP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_067::DELETE_PICK;

fn delete_blocker(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon()
        .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus()))
        .has_keyword(Property::Blocker);
    Ok(
        match ctx.pick_digimon_prompt(filter, false, &DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX1-067",
    name: "炎の洗礼！！",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Main] Delete 1 of your opponent's Digimon with 6000 DP or less and ＜Blocker＞.",
                "【メイン】≪ブロッカー≫を持つDP6000以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值6000以下持有《格擋》的數碼寶貝。",
                "【主要】消灭对方1只拥有《阻挡者》效果且DP不高于6000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_blocker(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_blocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RSRC: CardDef = CardDef {
        number: "T-RSRC",
        name: "Redsrc",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // 6000-DP Digimon WITH ＜Blocker＞ — a valid target.
    static BLK6000: CardDef = CardDef {
        number: "T-BLK6",
        name: "Blk6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // 7000-DP with ＜Blocker＞ — over the DP cap, not a target.
    static BLK7000: CardDef = CardDef {
        number: "T-BLK7",
        name: "Blk7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // 3000-DP WITHOUT ＜Blocker＞ — no keyword, not a target.
    static NOBLK: CardDef = CardDef {
        number: "T-NOBLK",
        name: "Noblkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &RSRC, &BLK6000, &BLK7000, &NOBLK])
    }

    // [Main]: only the ≤6000-DP ＜Blocker＞ is a legal target; deleting it works.
    #[test]
    fn main_deletes_only_le6000_blocker() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-RSRC")); // §4-22 red source
        g.players[0].hand = vec!["EX1-067".into()];
        g.players[1].battle.push(inst(10, "T-BLK6")); // target
        g.players[1].battle.push(inst(11, "T-BLK7")); // over DP cap
        g.players[1].battle.push(inst(12, "T-NOBLK")); // no ＜Blocker＞
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            if let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind().clone() {
                assert_eq!(options, vec![10], "only the ≤6000 ＜Blocker＞ is offered");
            }
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the blocker was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "7000 blocker survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "no-blocker survives"
        );
    }

    // [Security]: p0 attacks; the revealed EX1-067 belongs to p1, so its [Main] targets p1's
    // opponent (p0) — deleting p0's ≤6000 ＜Blocker＞.
    #[test]
    fn security_activates_main() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-RSRC")); // p0 attacker
        g.players[0].battle.push(inst(2, "T-BLK6")); // p0's blocker — the [Security] [Main] target
        g.players[1].security = vec!["EX1-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Security] box ran [Main] and deleted the attacking side's ≤6000 ＜Blocker＞"
        );
    }
}
