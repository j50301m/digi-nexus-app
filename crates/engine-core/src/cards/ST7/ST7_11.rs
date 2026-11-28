//! ST7-11 Lightning Joust（ロイヤルセーバー） — Red Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +2000 DP for the turn. Then, if the number of
//!         cards in your security stack is less than or equal to your opponent's, 1 of your
//!         Digimon gains ＜Security Attack +1＞ for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! `[Main]` reads the two security-stack sizes straight off `ctx.game` (no new mechanism)
//! to gate the conditional grant. The two "1 of your Digimon" are independent choices (may
//! be the same Digimon). `[Security]` is the existing `Op::ReturnThisSecurityCard`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st7_11::BUFF_2000;
use crate::decision::prompt::catalog::st7_11::GRANT_SEC_ATTACK;

fn lightning_joust(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = if me == 0 { 1 } else { 0 };
    let mut ops = Vec::new();
    // "1 of your Digimon gets +2000 DP for the turn." (mandatory if you have one)
    if let Some(t) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_2000)? {
        ops.push(Op::ModifyDp {
            iid: t,
            delta: 2000,
            duration: Duration::ThisTurn,
        });
    }
    let after = move |ctx: &Ctx| {
        let mut ops = Vec::new();
        // "Then, if [your security] <= [opponent's], 1 of your Digimon gains <Security Attack +1>."
        let my_sec = ctx.game.security_len(me);
        let opp_sec = ctx.game.security_len(opp);
        if my_sec <= opp_sec
            && let Some(t) =
                ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_SEC_ATTACK)?
        {
            ops.push(Op::GrantKeyword {
                targets: vec![t],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            });
        }
        Ok(Outcome::Sequence(ops))
    };
    if ops.is_empty() {
        after(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| after(ctx)))
    }
}

fn add_to_hand(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "ST7-11",
    name: "ロイヤルセーバー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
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
                "[Main] 1 of your Digimon gets +2000 DP for the turn. Then, if the number of cards in your security stack is less than or equal to your opponent's, 1 of your Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【メイン】このターンの間、自分のデジモン1体のDPを+2000する。その後、自分のセキュリティの枚数が相手のセキュリティ以下のとき、このターンの間、自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+2000。之後，我方安全區的卡片張數少於對方安全區的卡片張數時，在這個回合，我方1隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【主要】本回合中，我方的1只数码宝贝DP+2000。此后，当我方的安防卡牌张数不多于对方的安防卡牌时，本回合中，我方的1只数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| lightning_joust(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_to_hand(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }
    fn has_secatk_buff(inst: &Instance) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(1))))
    }

    #[test]
    fn buffs_and_grants_when_security_le_opponent() {
        let reg = Registry::new(vec![&CARD, &RED, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // headroom so paying the cost-1 doesn't flip the turn (which would age
        // out the ThisTurn buffs the assertions check)
        g.players[0].battle.push(stack_of(1, &["T-RED"])); // single Digimon ⇒ both picks forced
        g.players[0].hand = vec!["ST7-11".into()];
        g.players[0].security = vec!["T-OPT".into()]; // 1
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()]; // 2 ⇒ 1 <= 2
        let mut e = Engine::new(g, &reg);
        // Two forced picks (the +2000, then the conditional grant), both on the sole Digimon.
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
        assert_eq!(
            effective_dp(e.game(), &reg, 1),
            4000,
            "DP applies before the grant question"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // grant target
        let d = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("digimon")
            .clone();
        assert!(has_dp_buff(&d, 2000));
        assert!(has_secatk_buff(&d)); // condition met ⇒ grant applied
    }

    #[test]
    fn no_grant_when_security_greater_than_opponent() {
        let reg = Registry::new(vec![&CARD, &RED, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // headroom so paying the cost doesn't flip the turn (see grant test)
        g.players[0].battle.push(stack_of(1, &["T-RED"]));
        g.players[0].hand = vec!["ST7-11".into()];
        g.players[0].security = vec!["T-OPT".into(), "T-OPT".into(), "T-OPT".into()]; // 3
        g.players[1].security = vec!["T-OPT".into()]; // 1 ⇒ 3 > 1
        let mut e = Engine::new(g, &reg);
        // Only the +2000 pick fires (condition fails ⇒ no grant pick).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // +2000 target
        let d = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("digimon")
            .clone();
        assert!(has_dp_buff(&d, 2000));
        assert!(!has_secatk_buff(&d)); // condition failed ⇒ no grant
    }

    #[test]
    fn security_returns_this_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-RED"])); // attacker
        g.players[1].security = vec!["ST7-11".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|c| c == "ST7-11")); // returned to hand
        assert!(!c.players[1].trash.iter().any(|c| c == "ST7-11")); // not trashed
    }
}
