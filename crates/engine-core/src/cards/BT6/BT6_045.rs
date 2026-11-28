//! BT6-045 Bakomon（バコモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mutant], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking] If your opponent has 2 or more suspended Digimon, gain 1 memory.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (`When::WhenAttacking`, `ActiveAt::Inherited`): "this Digimon" = the
//! carrier (the attacker the box sits under). A board gate — the opponent has ≥ 2 suspended Digimon
//! (count `Filter::opponent_digimon().suspended(true)`) → gain 1 memory (`Op::GainMemory { 1 }`). No
//! decision (a flat conditional gain).

use crate::cards::prelude::*;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let suspended = ctx
        .all_digimons(Filter::opponent_digimon().suspended(true))
        .len();
    if suspended < 2 {
        return Ok(Outcome::Nothing); // "If your opponent has 2 or more suspended Digimon"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-045",
    name: "バコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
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
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Inherited [When Attacking]: with 2 suspended opponent Digimon, gain 1 memory. The attack hits
    // the player (an attack must declare a legal target — here a player attack).
    #[test]
    fn inherited_gains_memory_when_opponent_has_two_suspended() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        // Attacker carrier with Bakomon buried (entered earlier → can attack).
        g.players[0]
            .battle
            .push(inst(1, &["BT6-045", "T-CARRY"], false));
        // Opponent has 2 suspended Digimon (+ a player to attack).
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].battle.push(inst(11, &["T-OPP"], true));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            1,
            "gained 1 memory (opponent had 2 suspended)"
        );
    }

    // Only 1 suspended opponent Digimon → no gain.
    #[test]
    fn inherited_no_gain_below_two_suspended() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["BT6-045", "T-CARRY"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // only 1 suspended
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 0, "no gain below 2 suspended");
    }
}
