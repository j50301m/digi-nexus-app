//! BT16-004 Minomon（ミノモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Larva].
//! Effect: (none)
//! Inherited: [All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!            if this Digimon has 2 or more colors, gain 1 memory.
//! Security: (none)
//!
//! References: §14.

use crate::cards::prelude::*;

fn inherited_battle_win_two_color_memory(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has 2 or more colors" — the surviving winner's effective colours.
    if ctx.game.effective_colors(ctx.registry, &me).len() < 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-004",
    name: "ミノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LARVA],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, if this Digimon has 2 or more colors, gain 1 memory.",
            "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、このデジモンが2色以上なら、メモリー+1。",
            "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，若此數碼寶貝2色以上，記憶體+1。",
            "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，若此数码宝贝的颜色为2种或更多，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_battle_win_two_color_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 2-colour carrier (green+blue, 9000 DP) that buries Minomon and wins battles.
    static TWO_COLOR: CardDef = CardDef {
        number: "T-2C",
        name: "Twocolortop",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A mono-colour carrier (green only, 9000 DP) — <2 colours → no memory on a battle win.
    static ONE_COLOR: CardDef = CardDef {
        number: "T-1C",
        name: "Onecolortop",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A weaker opponent Digimon that loses the battle (gets deleted).
    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: a 2-colour carrier wins a battle → +1 memory.
    #[test]
    fn two_color_battle_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TWO_COLOR, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut atk = stack_of(1, &["BT16-004", "T-2C"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-WK"], true)); // suspended → a legal target
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weak opp was deleted in battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 2-colour winner survives"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            1,
            "≥2 colours on battle win → +1 memory"
        );
    }

    // [All Turns]: a mono-colour carrier wins a battle → NO memory.
    #[test]
    fn one_color_battle_win_no_memory() {
        let reg = Registry::new(vec![&CARD, &ONE_COLOR, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut atk = stack_of(1, &["BT16-004", "T-1C"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-WK"], true));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weak opp was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            0,
            "1 colour → no memory gain"
        );
    }
}
