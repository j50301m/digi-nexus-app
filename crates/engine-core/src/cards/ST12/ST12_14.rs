//! ST12-14 Aus Generics（アウスジェネリクス） — Red Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +2000 DP for the turn. Then, if you have a Digimon with
//!         [Huckmon] in its name or [Royal Knight] in its traits in play, gain 1 memory, and 1 of
//!         your Digimon gains ＜Piercing＞ for the turn.
//! Inherited: (none)
//! Security: [Security] Gain 1 memory, and add this card to its owner's hand.
//!
//! All existing mechanisms: `Op::ModifyDp` (+2000 this turn), a board condition (A0a
//! `controls_field_digimon`) gating `Op::GainMemory` + a `Kw::Piercing` grant, and the M3
//! `Op::ReturnThisSecurityCard` for the security side.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st12_14::PICK_DP_TARGET;
use crate::decision::prompt::catalog::st12_14::PICK_PIERCING_TARGET;

fn main_effect(ctx: &Ctx) -> RunResult {
    let first: Vec<Op> = ctx
        .pick_digimon_prompt(Filter::your_digimon(), false, &PICK_DP_TARGET)?
        .map(|iid| Op::ModifyDp {
            iid,
            delta: 2000,
            duration: Duration::ThisTurn,
        })
        .into_iter()
        .collect();
    let after = |ctx: &Ctx| {
        if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
            huckmon_or_rk(
                d,
                &crate::card_query::catalog::st12_14::NAME_CONTAINS_1,
                &crate::card_query::catalog::st12_14::TRAIT_EXACT_1,
            )
        }) {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }],
            |ctx, _| {
                let target =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PICK_PIERCING_TARGET)?;
                Ok(match target {
                    Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: vec![iid],
                        keyword: Kw::Piercing,
                        duration: Duration::ThisTurn,
                    }]),
                    None => Outcome::Nothing,
                })
            },
        ))
    };
    if first.is_empty() {
        after(ctx)
    } else {
        Ok(Outcome::then_sequence(first, move |ctx, _| after(ctx)))
    }
}

fn security_effect(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
        Op::ReturnThisSecurityCard,
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "ST12-14",
    name: "アウスジェネリクス",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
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
                "[Security] Gain 1 memory, and add this card to its owner's hand.",
                "【セキュリティ】メモリー+1し、このカードを手札に加える。",
                "【安全區】記憶體+1，並將這張卡片加入手牌。",
                "【安防】内存值+1，且此卡牌加入手牌。",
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
                "[Main] 1 of your Digimon gets +2000 DP for the turn. Then, if you have a Digimon with [Huckmon] in its name or [Royal Knight] in its traits in play, gain 1 memory, and 1 of your Digimon gains ＜Piercing＞ for the turn. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)",
                "【メイン】このターンの間、自分のデジモン1体をDP+2000。その後、名称に「ハックモン」を含むか、特徴に「ロイヤルナイツ」を持つ自分のデジモンがいるとき、メモリー+1し、このターンの間、自分のデジモン1体は≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）を得る。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+2000。之後，場上存在我方名稱包含「哈克獸」，或擁有「皇家騎士」特徵的數碼寶貝時，記憶體+1，並在這個回合，我方1隻數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）。",
                "【主要】本回合中，我方1只数码宝贝的DP+2000。此后，当我方场上存在名称中包含“哈克兽”或拥有“皇家骑士”特征的数码宝贝时，内存值+1，且本回合中，我方的1只数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，在攻击结束前进行判定）效果。",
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
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static REDPLAIN: CardDef = CardDef {
        number: "T-REDPLAIN",
        name: "RedPlainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_with_a_huckmon_buffs_gains_memory_and_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &HUCK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-HUCK"])); // red (colour req) + the condition
        g.players[0].hand = vec!["ST12-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // +2000 target
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // ＜Piercing＞ target
        let c = e.committed();
        assert_eq!(effective_dp(c, &reg, 1), 2000 + 2000);
        assert!(has_keyword(c, &reg, 1, Property::Piercing));
        // memory: 5 − 1 (use cost) + 1 (gain) = 5.
        assert_eq!(c.memory, 5);
    }

    #[test]
    fn main_without_a_huckmon_only_buffs() {
        let reg = Registry::new(vec![&CARD, &REDPLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-REDPLAIN"])); // red, but not Huckmon/RK
        g.players[0].hand = vec!["ST12-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // only the +2000 pick
        let c = e.committed();
        assert_eq!(effective_dp(c, &reg, 1), 3000 + 2000);
        assert!(!has_keyword(c, &reg, 1, Property::Piercing));
        // memory: 5 − 1 (use cost), no gain.
        assert_eq!(c.memory, 4);
    }

    #[test]
    fn security_gains_memory_and_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &REDPLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacks the player; p1's revealed [Security] = Aus Generics → +1 memory & to hand.
        g.players[0].battle.push(stack_of(1, &["T-REDPLAIN"]));
        g.players[1].security = vec!["ST12-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // p1 gained 1 memory (memory tracked from p0's view: toward p1 = negative).
        assert_eq!(c.memory, -1);
        assert!(c.players[1].hand.iter().any(|x| x == "ST12-14")); // returned to hand
        assert!(!c.players[1].trash.iter().any(|x| x == "ST12-14")); // not trashed
    }
}
