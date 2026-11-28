//! EX10-002 Koromon（コロモン） — Digi-Egg / Black / Lv.2 / In-Training / [Lesser].
//! Number: EX10-002 · Name: Koromon · Card Type: Digi-Egg · Colour: Black · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Lesser].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [All Turns] [Once Per Turn] When attack targets change, ＜Draw 1＞.
//! [Security] (none)
//!
//! - inherited `[All Turns][OPT]` `When::TargetSwitched` (`ActiveAt::Inherited`, `once_per_turn`):
//!   the A0 broadcast reactor. `When::TargetSwitched` is emitted once per ACTUAL attack-target switch
//!   (a §11-2-7-2 target change, e.g. a ＜Blocker＞ redirect). "[All Turns]" → no turn gate. The controller
//!   (the host this egg sits under) draws 1 (`Op::Draw`). Mirrors ST15-02's `inherited_target_switched`
//!   but draws instead of gaining memory.

use crate::cards::prelude::*;

/// inherited `[All Turns][OPT]`: when an attack target is switched, the host's controller draws 1.
fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-002",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[All Turns] [Once Per Turn] When attack targets change, ＜Draw 1＞.",
            "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、≪1ドロー≫。",
            "【雙方回合】［每回合1次］攻擊對象變更時，《1抽》。",
            "【双方的回合】[每回合1次]当攻击对象被变更时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_target_switched(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A defender ＜Blocker＞ to force a target switch.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DRAWCARD: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-002");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(CARD.form.as_trait() == Form::InTraining.as_trait());
        assert!(test_base_traits(&CARD).any(|t| t == "レッサー型"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.effects[0].when, When::TargetSwitched));
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
    }

    // [All Turns] inherited: p0 attacks p1's player; p1 blocks → target switches → the host carrying
    // Koromon draws 1 for its controller (p0). A real-action drive through the block redirect.
    #[test]
    fn inherited_draws_on_target_switch() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &HOST, &ATTACKER, &DRAWCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2; // p0-signed
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // attacker
        // Koromon sits UNDER T-HOST → its inherited (under-top) box is live.
        g.players[0]
            .battle
            .push(stack_of(3, &["EX10-002", "T-HOST"]));
        g.players[0].deck = vec!["T-DRAW".into()]; // a card to draw
        g.players[1].battle.push(stack_of(2, &["T-BLK"])); // ＜Blocker＞ (unsuspended)
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // p1 declares the block with the Blocker (iid 2) → the attack target switches.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "the target switch drew 1 for the host's controller"
        );
    }
}
