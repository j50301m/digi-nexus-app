//! BT3-095 Joe Kido（城戸丈） — Black Tamer, play cost 2.
//! Effect: [Start of Your Turn] If you have a Digimon with ＜Blocker＞ in play, gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - box0 `[Start of Your Turn]` (`When::StartOf(Phase::Unsuspend)`, §6-2-1-1): a board read — if
//!   the controller has at least one Digimon with EFFECTIVE ＜Blocker＞ in play (printed or granted,
//!   read via `Filter::has_keyword` through the single `collect_modifiers` fold), `Op::GainMemory{1}`.
//! - `[Security]`: `Op::PlayThisSecurityCard` (the Tamer itself, free; BT2-087 idiom).

use crate::cards::prelude::*;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // "If you have a Digimon with <Blocker> in play" — any of your field Digimon with the keyword.
    if ctx
        .all_digimons(Filter::your_digimon().has_keyword(Property::Blocker))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-095",
    name: "城戸丈",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have a Digimon with ＜Blocker＞ in play, gain 1 memory.",
                "【自分のターン開始時】≪ブロッカー≫を持つ自分のデジモンがいるとき、メモリーを+1する。",
                "【我方回合開始時】場上存在我方持有《格擋》的數碼寶貝時，記憶體+1。",
                "【我方的回合开始时】当我方场上存在拥有《阻挡者》效果的数码宝贝时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black Digimon with printed ＜Blocker＞.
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
    // A plain Digimon with NO ＜Blocker＞.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn] with a ＜Blocker＞ Digimon in play → +1 memory.
    #[test]
    fn start_of_turn_gains_memory_with_blocker() {
        let reg = Registry::new(vec![&CARD, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT3-095")); // Joe (Tamer)
        g.players[0].battle.push(on_field(2, "T-BLK")); // a ＜Blocker＞ Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "+1 memory: a ＜Blocker＞ Digimon is in play"
        );
    }

    // No ＜Blocker＞ Digimon → no memory.
    #[test]
    fn start_of_turn_no_blocker_no_memory() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT3-095"));
        g.players[0].battle.push(on_field(2, "T-PLN"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "no ＜Blocker＞ → no memory");
    }

    // [Security]: a checked Joe is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-PLN")); // attacker
        g.players[0].security = vec!["BT3-095".into()];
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT3-095".to_string()]),
            "Joe entered the field as a Tamer from security"
        );
    }
}
