//! ST9-15 Hell Masquerade（ヘルマスカレード） — Green Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +2000 DP for the turn. Then, if you have a blue
//!         Digimon in play, 1 of your Digimon gains ＜Piercing＞ for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! `[Main]`: buff one of your Digimon +2000 DP for the turn (`Op::ModifyDp`); then, if you have
//! a blue Digimon in play, one of your Digimon gains `<Piercing>` for the turn
//! (`Op::GrantKeyword`). `[Security]` returns the revealed card to its owner's hand
//! (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st9_15::BUFF_2000;
use crate::decision::prompt::catalog::st9_15::GRANT_PIERCING;

fn hell_masquerade(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(t1) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_2000)? {
        ops.push(Op::ModifyDp {
            iid: t1,
            delta: 2000,
            duration: Duration::ThisTurn,
        });
    }
    let after = |ctx: &Ctx| {
        let mut ops = Vec::new();
        if !ctx
            .all_digimons(Filter::your_digimon().color(Color::Blue))
            .is_empty()
            && let Some(t2) =
                ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PIERCING)?
        {
            ops.push(Op::GrantKeyword {
                targets: vec![t2],
                keyword: Kw::Piercing,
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

fn security_to_hand(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "ST9-15",
    name: "ヘルマスカレード",
    card_type: CardType::Option,
    colors: &[Color::Green],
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
                "[Main] 1 of your Digimon gets +2000 DP for the turn. Then, If you have a blue Digimon in play, 1 of your Digimon gains ＜Piercing＞ for the turn. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)",
                "【メイン】このターンの間、自分のデジモン1体のDPを+2000する。その後、青の自分のデジモンがいるとき、このターンの間、自分のデジモン1体は≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+2000。之後，場上存在我方藍色數碼寶貝時，在這個回合，我方1隻數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段只消滅對方數碼寶貝時，此數碼寶貝將進行確認安全區）。",
                "【主要】本回合中，我方1只数码宝贝的DP+2000。此后，当我方的场上存在蓝色数码宝贝时，本回合中，我方的1只数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，此数码宝贝将判定安防卡牌）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| hell_masquerade(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_to_hand(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_buffs_dp_and_grants_piercing_with_a_blue() {
        let reg = Registry::new(vec![&CARD, &GREEN, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-GRN"])); // §4-22 green source + a target
        g.players[0].battle.push(stack_of(2, &["T-BLUE"])); // enables the Piercing clause
        g.players[0].hand = vec!["ST9-15".into()];
        let mut e = Engine::new(g, &reg);
        // +2000 target pick, then Piercing target pick (two of your Digimon to choose from).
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
        ); // +2000 → iid 1
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // Piercing → iid 1
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000); // 4000 + 2000
        assert!(crate::has_keyword(c, &reg, 1, Property::Piercing));
    }

    #[test]
    fn no_piercing_clause_without_a_blue() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-GRN"]));
        g.players[0].hand = vec!["ST9-15".into()];
        let mut e = Engine::new(g, &reg);
        // Only the +2000 pick (sole Digimon iid 1 ⇒ forced); no blue ⇒ no Piercing pick.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000);
        assert!(!crate::has_keyword(c, &reg, 1, Property::Piercing));
    }

    #[test]
    fn security_adds_this_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        g.players[1].security = vec!["ST9-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "ST9-15"));
        assert!(!c.players[1].trash.iter().any(|x| x == "ST9-15"));
    }
}
