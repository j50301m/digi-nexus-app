//! BT1-093 Great Tornado（ブレイブトルネード） — Red Option, play cost 3.
//! Effect: [Main] 1 of your Digimon gets +2000 DP and ＜Security Attack +1＞ (This Digimon checks 1
//!         additional security card) for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! References: §13-1-8-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_093::TORNADO_PICK;

fn main_buff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &TORNADO_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: 2000,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-093",
    name: "ブレイブトルネード",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] 1 of your Digimon gets +2000 DP and ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+2000し、そのデジモンは、≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+2000，且該數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【主要】本回合中，我方1只数码宝贝的DP+2000，并获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn has_sec_attack(inst: &Instance, v: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(v)))
    }

    #[test]
    fn main_grants_both_dp_and_security_attack() {
        let reg = Registry::new(vec![&CARD, &RDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT1-093".into()];
        g.players[0].battle.push(on_field(1, "T-RDG"));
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
        assert_eq!(crate::effective_dp(c, &reg, 1), 7000); // +2000
        assert!(has_sec_attack(&c.players[0].battle[0], 1)); // ＜Security Attack +1＞
    }

    #[test]
    fn security_returns_card_to_hand() {
        // p0 attacks p1; p1's checked Great Tornado returns to p1's hand instead of trashing.
        let reg = Registry::new(vec![&CARD, &RDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-RDG"));
        g.players[1].security = vec!["BT1-093".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT1-093")); // added to hand
        assert!(c.players[1].trash.iter().all(|x| x != "BT1-093")); // not trashed
    }
}
