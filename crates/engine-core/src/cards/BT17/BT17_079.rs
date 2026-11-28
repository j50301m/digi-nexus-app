//! BT17-079 Takuya Kanbara（神原拓也） — Tamer / Red / play cost 3.
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP. While this Digimon has 10000 DP or more, it
//!   gains ＜Piercing＞.
//! [Security] (the [Security] above)
//! Q2852: Security checks from an already activated Piercing continue if a Security effect lowers
//!   this Digimon below 10000 DP.

use crate::cards::prelude::*;

fn start_of_main(ctx: &Ctx) -> RunResult {
    // [Start of Your Main Phase]: only the turn player; gain 1 memory if the opponent has a Digimon.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT17-079",
    name: "神原拓也",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
    ],
    // Inherited `[Your Turn]`: +2000 DP, and ＜Piercing＞ while effective DP ≥10000. Two persistents:
    // the DP grant (DpAndKeyword) is a SIBLING of the threshold grant, so its +2000 IS counted by the
    // threshold's base-DP read (which only skips threshold grants).
    persistent: &[
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpThresholdKeyword {
                min_dp: 10000,
                grants: &[Property::Piercing],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 red Digimon to carry the Takuya inherited box (8000 + 2000 = 10000 → threshold met).
    static REDLV5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // 7000 + 2000 = 9000 → below threshold.
    static REDLV5_LOW: CardDef = CardDef {
        number: "T-R5L",
        name: "Red5lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: opponent has a Digimon → +1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing lands on Main → fires the trigger
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-079"]));
        g.players[1].battle.push(inst(2, &["T-FOE"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "+1 memory (opponent has a Digimon)"
        );
    }

    // REVERT-PROOF: no opponent Digimon → no memory.
    #[test]
    fn start_of_main_no_memory_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-079"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            before,
            "no opponent Digimon → no memory"
        );
    }

    // Inherited (M11): on YOUR turn, an 8000-DP carrier with Takuya buried → +2000 = 10000 → ＜Piercing＞;
    // a 7000-DP carrier → 9000 < 10000 → no ＜Piercing＞.
    #[test]
    fn inherited_dp_and_piercing_threshold() {
        let reg = Registry::new(vec![&CARD, &REDLV5, &REDLV5_LOW]);
        let mut g = Game::new();
        g.turn = 0; // YOUR turn → the [Your Turn] inherited is live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-079", "T-R5"]));
        g.players[0].battle.push(inst(2, &["BT17-079", "T-R5L"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 10000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000,
            "+2000 on your turn"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "≥10000 → ＜Piercing＞"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 9000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 9000, "+2000 on your turn");
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "<10000 → no ＜Piercing＞"
        );
    }

    // Off-turn the inherited [Your Turn] +2000 is gone → 8000 < 10000 → no ＜Piercing＞.
    #[test]
    fn inherited_inactive_off_turn() {
        let reg = Registry::new(vec![&CARD, &REDLV5]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-079", "T-R5"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "no +2000 off your turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "8000 < 10000 → no ＜Piercing＞"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-079".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-079")),
            "Takuya was played from security for free"
        );
    }
}
