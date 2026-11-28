//! BT1-095 Brave Shield（ブレイブシールド） — Red Option, play cost 5.
//! Effect: [Main] Unsuspend 1 of your Digimon. Until the end of your opponent's next turn, that
//!         Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this
//!         Digimon to force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: [Security] Unsuspend 1 of your Digimon. That Digimon gains ＜Blocker＞ (When an
//!           opponent's Digimon attacks, you may suspend this Digimon to force the opponent to
//!           attack it instead) for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_095::PICK_MAIN;
use crate::decision::prompt::catalog::bt1_095::PICK_SECURITY;

fn unsuspend_and_blocker(ctx: &Ctx, prompt: &PromptRef, duration: Duration) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, prompt)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Unsuspend {
            iid: target.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Blocker,
            duration,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-095",
    name: "ブレイブシールド",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(5),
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
                "[Main] Unsuspend 1 of your Digimon. Until the end of your opponent's next turn, that Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【メイン】自分のデジモン1体をアクティブにする。次の相手のターンの終了時まで、そのデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【主要】將我方1隻數碼寶貝置為活動狀態。在下一個對方回合結束前，該數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
                "【主要】将我方的1只数码宝贝转换为活跃状态。直到下个对方的回合结束时为止，使其获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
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
                "[Security] Unsuspend 1 of your Digimon. That Digimon gains ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead) for the turn.",
                "【セキュリティ】自分のデジモン1体をアクティブにする。このターンの間、そのデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【安全區】將我方1隻數碼寶貝置為活動狀態。在這個回合，該數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
                "【安防】将我方的1只数码宝贝转换为活跃状态。本回合中，使其获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                unsuspend_and_blocker(ctx, &PICK_MAIN, Duration::UntilEndOfOpponentsNextTurn)
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_and_blocker(ctx, &PICK_SECURITY, Duration::ThisTurn),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RDIGI: CardDef = CardDef {
        number: "T-RDG",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    #[test]
    fn main_unsuspends_and_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &RDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-095".into()];
        g.players[0].battle.push(on_field(1, "T-RDG", true)); // suspended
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
        assert!(!c.players[0].battle[0].suspended); // unsuspended
        assert!(crate::has_keyword(c, &reg, 1, Property::Blocker)); // gained ＜Blocker＞
    }

    // box1 [Security]: revealed off an attack on p1, "1 of your Digimon" reads as the
    // DEFENDER's (p1's) own — unsuspend it and grant ＜Blocker＞ for the turn.
    #[test]
    fn security_unsuspends_and_grants_blocker_for_the_turn() {
        let reg = Registry::new(vec![&CARD, &RDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-RDG", false)); // the attacker
        g.players[1].battle.push(on_field(2, "T-RDG", true)); // p1's own suspended Digimon
        g.players[1].security = vec!["BT1-095".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("target still present");
        assert!(!target.suspended, "unsuspended");
        assert!(
            target.buffs().iter().any(|b| matches!(
                (&b.kind, &b.duration),
                (
                    BuffKind::Keyword(Kw::Blocker),
                    crate::DurationData::ThisTurn
                )
            )),
            "gained ＜Blocker＞ for the turn"
        );
    }
}
