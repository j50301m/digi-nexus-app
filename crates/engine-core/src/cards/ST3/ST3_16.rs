//! ST3-16 Seven Heavens（セブンヘブンズ） — Yellow Option, play cost 7.
//! Effect: [Main] 1 of your opponent's Digimon gets -10000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main] and [Security] share one body: -10000 DP `ThisTurn` to 1 chosen opponent
//! Digimon (a §17-1-3-1 rule check then deletes it if that dropped its DP to 0).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st3_16::DEBUFF_PROMPT;

/// Shared [Main]/[Security] body: -10000 DP for the turn to 1 opponent Digimon.
fn seven_heavens(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -10000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST3-16",
    name: "セブンヘブンズ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(7),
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
                "[Main] 1 of your opponent's Digimon gets -10000 DP for the turn.",
                "【メイン】このターンの間、相手のデジモン1体のDPを-10000する。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-10000。",
                "【主要】本回合中，对方1只数码宝贝的DP-10000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| seven_heavens(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| seven_heavens(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YDIGI: CardDef = CardDef {
        number: "T-YDG",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_drops_opponent_by_10000_and_deletes_it() {
        let reg = Registry::new(vec![&CARD, &YDIGI, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // cost 7 paid; stay on p0's side
        g.players[0].hand = vec!["ST3-16".into()];
        g.players[0].battle.push(on_field(1, "T-YDG")); // §4-22 Yellow source
        g.players[1].battle.push(on_field(10, "T-BIG")); // 10000 → 0 → deleted
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only opponent Digimon (iid 10) is the forced -10000 target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // deleted (Dp→0)
        assert_eq!(e.committed().memory, 3); // 10 - 7 = 3
    }

    #[test]
    fn security_activates_the_main_body() {
        let reg = Registry::new(vec![&CARD, &YDIGI, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BIG")); // p0 attacker (10000)
        g.players[1].security = vec!["ST3-16".into()];
        let mut e = Engine::new(g, &reg);
        // p0 attacks the player; the revealed [Security] runs the [Main] body, deleting
        // p0's lone (forced) eligible Digimon.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p0's lone Digimon (iid 1) is the forced -10000 target for the [Security] body.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 0); // attacker deleted by [Security]
    }
}
