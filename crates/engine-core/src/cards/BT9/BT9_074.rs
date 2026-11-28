//! BT9-074 Meicoomon（メイクーモン） — Purple/Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Unknown],
//! Unknown.
//! Digivolve: Purple/Yellow Lv.3: Cost 3.
//! Effect: [Security] At the end of the battle, play this Digimon without paying its memory cost.
//! Inherited: [On Deletion] If this Digimon has 2 or more colors, gain 2 memory.
//! Security: (none)
//!
//! - colours: purple + yellow (a 2-colour Digimon); the printed cost-area line is a Purple/Yellow
//!   Lv.3 line.
//! - effect[0] `[Security]` (O3, BT5-065 idiom): `Op::PlayThisSecurityCardEndOfBattle` — the revealed
//!   Meicoomon fights its §13-1-8-3 Security-Digimon battle (4000 DP, never itself deleted §14-2-3),
//!   then at the end of that battle is played to the field for free, firing its `[On Play]` (none).
//!   Q-analogue: it plays regardless of win/loss, AFTER that battle and BEFORE the next check — all
//!   automatic via the op (so authored under `When::Security` / `ActiveAt::Security`).
//! - Q1868: the inherited deletion effect reads the host's effective colors at deletion,
//!   including colors added by effects.

use crate::cards::prelude::*;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

fn inherited_on_deletion_two_color_memory(ctx: &Ctx) -> RunResult {
    let Some(facts) = ctx.acting_card_facts() else {
        return Ok(Outcome::Nothing);
    };
    let two_color = facts.colors.len() >= 2;
    if !two_color {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-074",
    name: "メイクーモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::Purple, Color::Yellow],
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon has 2 or more colors, gain 2 memory.",
                "【消滅時】このデジモンが2色以上だったとき、メモリー+2。",
                "【消滅時】此數碼寶貝曾有2色以上時，記憶體+2。",
                "【消灭时】当此数码宝贝的颜色为2种或更多时，内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this Digimon without paying its memory cost.",
                "【セキュリティ】バトル終了時、このデジモンをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，此數碼寶貝不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_at_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_two_color_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A weaker attacker that loses the §13-1-8-3 security battle to Meicoomon (4000).
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 2-colour Champion that buries Meicoomon and dies (its [On Deletion] inherited fires).
    static TWO_COLOR_TOP: CardDef = CardDef {
        number: "T-2C",
        name: "Twocolortop",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A 1-colour top (NOT ≥2 colours → no memory on deletion).
    static ONE_COLOR_TOP: CardDef = CardDef {
        number: "T-1C",
        name: "Onecolortop",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security]: the revealed Meicoomon wins its security battle, then is played to the field free.
    #[test]
    fn security_battle_then_play_for_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-ATK"])); // 3000 attacker
        g.players[0].security = vec!["BT9-074".into()]; // Meicoomon (4000) defends
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-074")),
            "Meicoomon was played to the field at the end of the battle"
        );
    }

    // inherited [On Deletion]: a 2-colour Digimon over a buried Meicoomon dies → +2 memory.
    #[test]
    fn inherited_two_color_deletion_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &TWO_COLOR_TOP, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // p0's 2-colour Champion (1000 DP) over a buried Meicoomon attacks p1's 3000 Digimon → dies.
        g.players[0].battle.push(stack_of(1, &["BT9-074", "T-2C"]));
        let mut def = stack_of(10, &["T-ATK"]);
        def.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(def);
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 2-colour attacker died"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            2,
            "≥2 colours on deletion → +2 memory"
        );
    }

    // inherited [On Deletion]: a 1-colour Digimon over a buried Meicoomon dies → NO memory.
    #[test]
    fn inherited_one_color_deletion_no_memory() {
        let reg = Registry::new(vec![&CARD, &ONE_COLOR_TOP, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT9-074", "T-1C"]));
        let mut def = stack_of(10, &["T-ATK"]);
        def.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(def);
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 1-colour attacker died"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            0,
            "1 colour → no memory gain"
        );
    }
}
