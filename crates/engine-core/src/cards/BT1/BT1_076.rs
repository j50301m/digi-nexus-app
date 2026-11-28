//! BT1-076 MegaKabuterimon（アトラーカブテリモン） — Green Lv.5 Digimon, DP 6000, play cost 7, Ultimate, [Insectoid], Vaccine.
//! Digivolve: Lv.4 Green: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] If your opponent has 2 or more suspended Digimon, gain 1 memory.
//! Security: (none)
//!
//! Inherited `[When Attacking]` trigger (`When::WhenAttacking`, `ActiveAt::Inherited`, live while
//! this card is a digivolution card under the attacking Digimon). When THIS Digimon attacks and
//! the opponent has 2+ suspended Digimon, gain 1 memory (`Op::GainMemory`). No `[Your Turn]`
//! bracket: an attack only happens on your turn, so the count read + gain is unconditional.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-076",
    name: "アトラーカブテリモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If your opponent has 2 or more suspended Digimon, gain 1 memory.",
            "【アタック時】レスト状態の相手のデジモンが2体以上いるとき、メモリーを+1する。",
            "【攻擊時】場上存在對方休息狀態的數碼寶貝2隻以上時，記憶體+1。",
            "【攻击时】当对方场上存在2只或更多休息状态的数码宝贝时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // "If your opponent has 2 or more suspended Digimon" — count the opponent's
                // suspended battle-area Digimon (static instance read).
                if ctx
                    .all_digimons(Filter::opponent_digimon().suspended(true))
                    .len()
                    >= 2
                {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 green top over MegaKabuterimon so the stack reads as the attacking Digimon while
    // the inherited box is live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn two_suspended_opponents_gain_one_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-076", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-FOE"], true)); // suspended (attack target)
        g.players[1].battle.push(stack_of(11, &["T-FOE"], true)); // 2nd suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 1); // p0 gained 1 memory
    }

    #[test]
    fn one_suspended_opponent_no_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-076", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-FOE"], true)); // only 1 suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 0); // < 2 suspended ⇒ no gain
    }
}
