//! BT3-108 Dark Despair（ダークディスパイア） — Purple Option, play cost 2.
//! Effect: [Main] 1 of your Digimon gains ＜Retaliation＞ (When this Digimon is deleted after
//!         losing a battle, delete the Digimon it was battling) until the end of your opponent's
//!         next turn.
//! Inherited: (none)
//! Security: [Security] Add this card to your hand.
//!
//! - `[Main]`: a mandatory labeled pick of 1 of your Digimon, granted ＜Retaliation＞ (§16-13) via
//!   `Op::GrantKeyword{Kw::Retaliation}` for the A3 "until end of opponent's next turn" window. No
//!   candidate ⇒ no-op (do-what-you-can).
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_108::GRANT_PICK;

fn dark_despair(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Retaliation,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-108",
    name: "ダークディスパイア",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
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
                "[Security] Add this card to your hand.",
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
                "[Main] 1 of your Digimon gains ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was battling) until the end of your opponent's next turn.",
                "【メイン】次の相手のターン終了時まで、自分のデジモン1体は、≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）を得る。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝獲得《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）。",
                "【主要】直到下个对方的回合结束时为止，我方的1只数码宝贝获得《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dark_despair(ctx),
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

    // A purple source on p0's field satisfies the §4-22 colour requirement and is the grant target.
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] grants ＜Retaliation＞ to the chosen Digimon.
    #[test]
    fn grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-MINE"]));
        g.players[0].hand = vec!["BT3-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "the grant target gained ＜Retaliation＞"
        );
    }

    // [Security] adds this card to its owner's hand.
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-MINE"]));
        g.players[1].security = vec!["BT3-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT3-108"));
    }
}
