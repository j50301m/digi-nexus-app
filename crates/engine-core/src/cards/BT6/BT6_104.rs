//! BT6-104 Parabolic Junk（パラボリックジャンク） — Black Option, play cost 0.
//! Effect: [Main] 1 of your Digimon gains "[On Deletion] Gain 2 memory" until the end of your
//!         opponent's next turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): a mandatory labeled pick of 1 of YOUR Digimon →
//!   `Op::GrantEffect` installs effect[1] (the granted `[On Deletion]` body) until the end of your
//!   opponent's next turn (`Duration::UntilEndOfOpponentsNextTurn`, resolved against the holder = you).
//!   No friendly Digimon ⇒ nothing happens.
//! - effect[1] `[On Deletion]` `ActiveAt::Granted` — the GRANTED body (never live as a printed
//!   effect, `Granted` sentinel). On the recipient's deletion, ITS controller (you) gains 2 memory:
//!   `Op::GainMemory { player: ctx.controller, delta: 2 }` (BT5-091 idiom — `ctx.controller` is the
//!   recipient's owner).
//! - effect[2] `[Security]`: add the revealed card to its owner's hand (`Op::ReturnThisSecurityCard`,
//!   M3) — not trashed by the §13 check.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_104::GRANT_PICK;

fn main_grant(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "BT6-104".to_string(),
        effect_idx: 1, // the granted [On Deletion] body below
        expires: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

// Granted [On Deletion] body: the recipient's controller (you) gains 2 memory.
fn granted_gain_two(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-104",
    name: "パラボリックジャンク",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(0),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[2],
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
                "[Main] 1 of your Digimon gains \"[On Deletion] Gain 2 memory\" until the end of your opponent's next turn.",
                "【メイン】次の相手のターン終了時まで、自分のデジモン1体は「【消滅時】メモリーを+2する」の効果を得る。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝獲得「【消滅時】記憶體+2」的效果。",
                "【主要】直到下个对方的回合结束时为止，我方的1只数码宝贝获得“【消灭时】内存值+2”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 2 memory",
                "【消滅時】メモリーを+2する",
                "【消滅時】記憶體+2",
                "【消灭时】内存值+2",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_gain_two(ctx),
            },
        ),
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

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: grant your Digimon the [On Deletion] gain-2 body.
    #[test]
    fn main_grants_on_deletion_to_your_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-MINE"], false));
        g.players[0].hand = vec!["BT6-104".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let mine = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            mine.installed()
                .iter()
                .any(|i| i.source == "BT6-104" && i.effect_idx == 1),
            "the granted [On Deletion] is installed"
        );
    }

    // The granted [On Deletion]: when your Digimon dies (on the opponent's turn), you gain 2 memory.
    #[test]
    fn deletion_gains_you_two_memory() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; they attack
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        // Your 3000 carries the granted body; suspended so the opponent's 9000 can kill it.
        let mut mine = stack_of(1, &["T-MINE"], true);
        mine.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT6-104".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilEndOfOpponentsNextTurn,
        });
        g.players[0].battle.push(mine);
        g.players[1].battle.push(stack_of(20, &["T-OPP"], false)); // 9000 attacker
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory; // p0-signed
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "your Digimon died"
        );
        // p0 gaining 2 moves the p0-signed memory by +2.
        assert_eq!(c.memory, before + 2, "you gained 2 memory");
    }

    // [Security]: add this card to its owner's hand (not trashed).
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(stack_of(1, &["T-OPP"], false));
        g.players[0].security = vec!["BT6-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT6-104"),
            "returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT6-104"),
            "not trashed"
        );
    }
}
