//! BT2-103 Spiral Sword（スパイラルソード） — Black Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Unsuspend 1 of your Digimon with ＜Blocker＞.
//!
//! - `[Main]`: pick 1 of your Digimon, `Op::ModifyDp { +3000, ThisTurn }` (mandatory if able).
//! - `[Security]`: pick 1 of your Digimon that HAS ＜Blocker＞ (`Filter::has_keyword`) →
//!   `Op::Unsuspend`. The two boxes are distinct, so they have separate `run` bodies.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_103::MAIN_PICK;
use crate::decision::prompt::catalog::bt2_103::SEC_PICK;

fn main_buff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &MAIN_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 3000,
        duration: Duration::ThisTurn,
    }]))
}

fn security_unsuspend_blocker(ctx: &Ctx) -> RunResult {
    let filter = Filter::your_digimon().has_keyword(Property::Blocker);
    let Some(target) = ctx.pick_digimon_prompt(filter, false, &SEC_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-103",
    name: "スパイラルソード",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(1),
    effect_texts: &[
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
                "[Main] 1 of your Digimon gets +3000 DP for the turn.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+3000する。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+3000。",
                "【主要】本回合中，我方1只数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Unsuspend 1 of your Digimon with ＜Blocker＞.",
                "【セキュリティ】≪ブロッカー≫を持つ自分のデジモン1体をアクティブにする。",
                "【安全區】將我方1隻持有《格擋》的數碼寶貝置為活動狀態。",
                "【安防】将我方1只拥有《阻挡者》效果的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_unsuspend_blocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DIGI: CardDef = CardDef {
        number: "T-DIG",
        name: "ディグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // effect[1] [Security]: unsuspend 1 of your Digimon with ＜Blocker＞ (a non-Blocker isn't offered).
    #[test]
    fn security_unsuspends_blocker_digimon() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &DIGI, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        let mut blocker = on_field(1, "T-BLK");
        blocker.suspended = true;
        g.players[0].battle.push(blocker);
        let mut plain = on_field(2, "T-DIG");
        plain.suspended = true;
        g.players[0].battle.push(plain);
        g.players[1].battle.push(on_field(10, "T-ATK"));
        g.players[0].security = vec!["BT2-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&1) && !options.contains(&2),
                        "only the ＜Blocker＞ Digimon is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the ＜Blocker＞ Digimon unsuspended from security"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the non-Blocker Digimon stayed suspended"
        );
    }

    #[test]
    fn main_buffs_chosen_digimon() {
        let reg = Registry::new(vec![&CARD, &DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT2-103".into()];
        g.players[0].battle.push(on_field(1, "T-DIG"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 8000); // 5000 + 3000
    }
}
