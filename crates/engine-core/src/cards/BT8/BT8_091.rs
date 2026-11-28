//! BT8-091 Willis（ウォレス） — Green Tamer, play cost 3.
//! Effect: [On Play] You may hatch 1 Digi-Egg card to an empty space in your breeding area.
//!         [Your Turn] When one of your Digimon would digivolve into a Digimon with [Gargomon] or
//!           [Rapidmon] in its name, you may suspend this Tamer to reduce the digivolution cost by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//! - effect[0] `[On Play]` (F effect-driven breeding, the BT1-089 hatch arm): "you may hatch
//!   1 Digi-Egg" — a labeled yes/no gate (only when hatching is legal: breeding empty AND a Digi-Egg
//!   in the egg deck, §6-4), then `Op::HatchDigiEgg`. No move arm here.
//! - effect[1] `[Your Turn]` `When::WouldDigivolve` (A3 ＜Digisorption＞-shape window with the cost
//!   "suspend THIS Tamer", the BT5-092 idiom): when one of YOUR Digimon would digivolve INTO an
//!   in-hand card whose name CONTAINS [Gargomon] or [Rapidmon] (the window's `Event::WouldDigivolve`
//!   carries the target hand card id `into`), §15-7 "by suspending this Tamer" (fail-closed if already
//!   suspended) → labeled yes/no gate → `Outcome::Prevent { cost_sequence: Suspend(self),
//!   ReduceDigivolveCost(1) }`. `[Your Turn]` is gated explicitly (the window can open on either turn
//!   via an off-turn digivolve effect, but this clause is your-turn only).
//! - effect[2] `[Security]`: play this Tamer for free (`Op::PlayThisSecurityCard`).

use crate::card_query::catalog::bt8_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_091::HATCH_GATE;
use crate::decision::prompt::catalog::bt8_091::SUSPEND_GATE;

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "hatch 1 Digi-Egg to an EMPTY space" — §6-4: breeding must be empty AND the egg deck non-empty.
    let can_hatch = ctx.game.breeding(p).next().is_none() && ctx.game.egg_deck_len(p) > 0;
    if !can_hatch {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&HATCH_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::HatchDigiEgg { player: p }]))
}

/// "a Digimon card … with [Gargomon] or [Rapidmon] in its name" — the §2-3-1-3 target-name predicate
/// (CONTAINS, alias-aware).
fn target_name_ok(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GARGOMON.matches(&d) || query::NAME_CONTAINS_RAPIDMON.matches(&d)
}

static WOULD_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller || !your_digimon_is_digivolving(ctx) {
            return false; // [Your Turn], one of your Digimon
        }
        let Event::WouldDigivolve { into, .. } = &ctx.event else {
            return false;
        };
        if !ctx.registry.get(into).is_some_and(target_name_ok) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT8-091",
    name: "ウォレス",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may hatch 1 Digi-Egg card to an empty space in your breeding area.",
                "【登場時】空いている自分の育成エリアにデジタマカード1枚を孵化できる。",
                "【登場時】在我方空置的育成區可以孵化1張數碼蛋卡。",
                "【登场时】可以在我方空闲的养成区中孵化1张数码蛋卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon would digivolve into a Digimon with [Gargomon] or [Rapidmon] in its name, you may suspend this Tamer to reduce the digivolution cost by 1.",
                "【自分のターン】自分のデジモンが名称に「ガルゴモン」か「ラピッドモン」を含むデジモンに進化するとき、このテイマーをレストさせることで、支払う進化コスト-1。",
                "【我方回合】我方數碼寶貝進化成名稱包含「加魯哥獸」或「拉比獸」的數碼寶貝時，使此馴獸師休息，耗費進化消耗值-1。",
                "【我方的回合】当我方的数码宝贝将要进化成名称中包含“加鲁哥兽”或“拉比兽”的数码宝贝时，可将此驯兽师转换为休息状态，并使需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_DIGIVOLVE_STAGES,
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

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 base that digivolves into Gargomon.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose name contains "Gargomon" with a Lv.3 green digivolve line (cost 3).
    static GARGOMON: CardDef = CardDef {
        number: "T-GAR",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A Digimon NOT named Gargomon/Rapidmon with the same line (must NOT open the discount).
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: empty breeding + a Digi-Egg in the egg deck → opt in to hatch.
    #[test]
    fn on_play_hatches_digi_egg() {
        let reg = Registry::new(vec![&CARD, &EGG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT8-091".into()];
        g.players[0].egg_deck = vec!["T-EGG".into()];
        // breeding empty → hatching is legal.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in to hatch
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "a Digi-Egg was hatched into breeding"
        );
        assert!(c.players[0].egg_deck.is_empty(), "egg deck consumed");
    }

    // [On Play]: a non-empty breeding area → hatching is illegal, no prompt, no hatch.
    #[test]
    fn on_play_no_hatch_when_breeding_occupied() {
        let reg = Registry::new(vec![&CARD, &EGG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT8-091".into()];
        g.players[0].egg_deck = vec!["T-EGG".into()];
        g.players[0].breeding.push(inst(20, &["T-FILL"])); // breeding occupied
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(gates, 0, "no hatch gate when breeding is occupied");
        assert_eq!(
            e.committed().players[0].egg_deck.len(),
            1,
            "egg deck untouched"
        );
    }

    // [Your Turn]: digivolving into a Gargomon offers the suspend-discount; paying reduces cost by 1.
    #[test]
    fn digivolve_into_gargomon_discounted_by_suspending() {
        let reg = Registry::new(vec![&CARD, &BASE, &GARGOMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT8-091"])); // Tamer (unsuspended)
        g.players[0].battle.push(inst(2, &["T-BASE"])); // the Lv.3 base
        g.players[0].hand = vec!["T-GAR".into()]; // Gargomon (cost 3 line)
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true)); // suspend to discount
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        assert_eq!(c.memory, before - 2, "digivolve cost reduced by 1 (3 → 2)");
    }

    // [Your Turn]: digivolving into a NON-Gargomon/Rapidmon does NOT open the discount window.
    #[test]
    fn digivolve_into_other_no_discount() {
        let reg = Registry::new(vec![&CARD, &BASE, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT8-091"]));
        g.players[0].battle.push(inst(2, &["T-BASE"]));
        g.players[0].hand = vec!["T-OTH".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no discount offer for a non-matching name"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(e.committed().memory, before - 3, "full cost 3 paid");
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-BASE"]));
        g.players[0].security = vec!["BT8-091".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-091")),
            "Willis was played from security for free"
        );
    }
}
