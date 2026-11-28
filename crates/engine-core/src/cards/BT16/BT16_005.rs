//! BT16-005 Dorimon（ドリモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Lesser]/[X Antibody].
//! Effect: (none)
//! Inherited: [All Turns] [Once Per Turn] When another Digimon with ＜Blocker＞ is deleted, gain 1
//!            memory.
//! Security: (none)
//! Q&A:
//!   Q2601 — a ＜Blocker＞ GRANTED to an opponent's Digimon (that didn't originally have it) DOES
//!     count: if both lose the battle and are deleted, this inherited box triggers.
//!   Q2602 — if the Digimon carrying THIS card is itself deleted at the same time (both lost), the
//!     box can't activate (the carrier — and so this inherited box — is gone before it would).
//!   Q2603 — if both battling Digimon lose and are deleted at the same time, the box triggers ONCE
//!     (simultaneous deletion).

use crate::cards::prelude::*;

fn inherited_blocker_deleted_memory(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts
                .as_ref()
                .is_some_and(|f| f.is_digimon && f.has_blocker)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-005",
    name: "ドリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::X_ANTIBODY],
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
            "[All Turns] [Once Per Turn] When another Digimon with ＜Blocker＞ is deleted, gain 1 memory.",
            "【お互いのターン】[ターンに1回]≪ブロッカー≫を持つ他のデジモンが消滅したとき、メモリー+1。",
            "【雙方回合】［每回合1次］其他持有《格擋》的數碼寶貝消滅時，記憶體+1。",
            "【双方的回合】[每回合1次]当其它拥有《阻挡者》效果的数码宝贝被消灭时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_blocker_deleted_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (9000 DP) sitting over Dorimon.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A printed ＜Blocker＞ opponent Digimon (2000 DP) — dies in battle, has ＜Blocker＞ → triggers.
    static BLOCKER_FOE: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // A non-Blocker opponent Digimon (2000 DP) — dies in battle but no ＜Blocker＞ → no trigger.
    static PLAIN_FOE: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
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

    // [All Turns]: an opponent ＜Blocker＞ Digimon is deleted → +1 memory.
    #[test]
    fn blocker_deleted_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &BLOCKER_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // p0 carrier (over Dorimon) attacks the suspended ＜Blocker＞ foe and deletes it in battle.
        let mut atk = stack_of(1, &["BT16-005", "T-HOST"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-BLK"], true)); // suspended → legal target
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
            "the ＜Blocker＞ foe was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            1,
            "a deleted ＜Blocker＞ Digimon → +1 memory"
        );
    }

    // [All Turns]: a NON-＜Blocker＞ opponent Digimon is deleted → NO memory.
    #[test]
    fn non_blocker_deleted_no_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &PLAIN_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut atk = stack_of(1, &["BT16-005", "T-HOST"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-PLN"], true));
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
            "the plain foe was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            0,
            "a non-＜Blocker＞ deletion → no memory"
        );
    }
}
