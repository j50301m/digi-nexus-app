//! BT9-061 Monochromon（モノクロモン） — Black/Red Digimon, Lv.4, DP 6000, play cost 5, Champion, [Ankylosaur], Data.
//! Digivolve: Black/Red Lv.3: Cost 2 (an OR — a Black OR a Red Lv.3 source).
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [When Attacking] Lose 3 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Blocker＞ is a printed §16-5 constant keyword → `Property::Blocker` (engine-fixed; the block
//!   declaration window consults it, no per-card body).
//! - effect[0] `[When Attacking]` (self-trigger on this attacker): "Lose 3 memory" — a memory cost to
//!   its own controller, `Op::GainMemory { delta: -3 }` (the marker moves 3 toward the opponent's
//!   side). Mandatory.

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -3,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-061",
    name: "モノクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    // "BlackRed 2 from Lv.3" — a Lv.3 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANKYLOSAUR],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Lose 3 memory.",
            "【アタック時】メモリー-3。",
            "【攻擊時】記憶體-3。",
            "【攻击时】内存值-3。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [When Attacking]: declaring an attack loses 3 memory.
    #[test]
    fn attacking_loses_three_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2; // not the played turn (can attack)
        g.memory = 3; // p0's side
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, "BT9-061"));
        g.players[1].battle.push(inst(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        // Attack the opponent player (Monochromon → opponent's security). Drive to completion,
        // declining/answering any incidental security-check prompt.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            r = e.answer_choice(Answer::Bool(false));
            guard += 1;
        }
        let c = e.committed();
        // Memory started at +3 (p0 side); losing 3 moves it to 0 / the opponent's side.
        assert!(
            c.memory <= 0,
            "lost 3 memory (was +3, now ≤ 0): {}",
            c.memory
        );
    }

    #[test]
    fn has_blocker_property() {
        assert!(
            CARD.properties.contains(&Property::Blocker),
            "prints ＜Blocker＞"
        );
    }
}
