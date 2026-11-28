//! BT2-104 Atomic Ray（アトミック・レイ） — Black Option, play cost 3.
//! Effect: [Main] Unsuspend 1 of your Digimon with ＜Blocker＞.
//! Inherited: (none)
//! Security: [Security] Unsuspend all of your Digimon with ＜Blocker＞ and they get +5000 DP for
//!           the turn.
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_104::MAIN_PICK;

fn blocker_filter() -> Filter {
    Filter::your_digimon().has_keyword(Property::Blocker)
}

fn main_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(blocker_filter(), false, &MAIN_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
}

fn security_mass(ctx: &Ctx) -> RunResult {
    let targets = ctx.all_digimons(blocker_filter());
    let mut ops = Simultaneous::Unsuspend { targets }.into_ops();
    ops.push(Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 5000,
        keyword: None,
        requires_keyword: Some(Kw::Blocker),
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: Duration::ThisTurn,
    });
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT2-104",
    name: "アトミック・レイ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Unsuspend 1 of your Digimon with ＜Blocker＞.",
                "【メイン】≪ブロッカー≫を持つ自分のデジモン1体をアクティブにする。",
                "【主要】將我方1隻持有《格擋》的數碼寶貝置為活動狀態。",
                "【主要】将我方1只拥有《阻挡者》效果的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-r1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Unsuspend all of your Digimon with ＜Blocker＞ and they get +5000 DP for the turn.",
                "【セキュリティ】≪ブロッカー≫を持つ自分のデジモン全てをアクティブにし、このターンの間、DPを+5000する。",
                "【安全區】將我方持有《格擋》的數碼寶貝全體置為活動狀態，並在這個回合，DP值+5000。",
                "【安防】将我方所有拥有《阻挡者》效果的数码宝贝转换为活跃状态，本回合中，DP+5000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_unsuspend(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_mass(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn suspended(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(true)
    }

    #[test]
    fn main_unsuspends_one_blocker() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT2-104".into()];
        g.players[0].battle.push(suspended(1, "T-BLK"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle[0].suspended, "blocker unsuspended");
    }

    #[test]
    fn security_unsuspends_all_blockers_and_buffs() {
        // p0 attacks p1; p1's checked Atomic Ray unsuspends all p1's ＜Blocker＞ and gives +5000.
        let reg = Registry::new(vec![&CARD, &BLOCKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // attacker for p0
        g.players[0]
            .battle
            .push(Instance::new(99, vec!["T-PLN".into()]));
        g.players[1].battle.push(suspended(1, "T-BLK")); // p1 blocker (suspended)
        g.players[1].battle.push(suspended(2, "T-PLN")); // p1 non-blocker
        g.players[1].security = vec!["BT2-104".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 99,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let blk = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("blk");
        let pln = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("pln");
        assert!(!blk.suspended, "blocker unsuspended");
        assert!(pln.suspended, "non-blocker untouched");
        assert_eq!(crate::effective_dp(c, &reg, 1), 10000); // 5000 + 5000
        assert_eq!(crate::effective_dp(c, &reg, 2), 5000); // non-blocker unbuffed
    }
}
