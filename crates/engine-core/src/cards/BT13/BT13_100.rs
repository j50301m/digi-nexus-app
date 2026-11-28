//! BT13-100 Yoshino Fujieda（藤枝淑乃） — Tamer / Green / play 4
//! Traits: (none)
//! [Effect]
//!   [Start of Your Turn] If you have 2 or fewer memory, set it to 3.
//!   [Your Turn] When one of your Digimon digivolves into a Digimon with [Vegetation], [Plant], or
//!     [Fairy] in one of its traits, by suspending this Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: §15-7, §15-7-2.

use crate::card_query::catalog::bt13_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_100::SUSPEND_GATE;

/// 「特徴に「植物型」か「妖精型」を含む」.
fn has_veg_plant_fairy(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
        || d.matches_trait(&query::TRAIT_CONTAINS_FAIRY)
}

fn start_of_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Turn]
    }
    // "If you have 2 or fewer memory, set it to 3."
    if crate::memory_from(ctx.game, ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const DIGIVOLVE_INTO_VEG_PLANT_FAIRY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return false;
        };
        let dgm = iid.clone();
        // "one of YOUR Digimon digivolves into a Digimon with [Vegetation]/[Plant]/[Fairy]" — read the new
        // top (the digivolved-into card).
        if crate::find_instance(ctx.game, &dgm).is_none_or(|(o, _)| o != ctx.controller) {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, dgm).is_some_and(|d| has_veg_plant_fairy(&d)) {
            return false;
        }
        // §15-7-2: the suspend cost must be payable.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-100",
    name: "藤枝淑乃",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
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
                "[Security] Play this card without paying the cost.",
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
                "[Start of Your Turn] If you have 2 or fewer memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into a Digimon with [Vegetation], [Plant], or [Fairy] in one of its traits, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンが特徴に「植物型」か「妖精型」を含むデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方數碼寶貝進化成含有「植物型」或「妖精型」特徵的數碼寶貝時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方数码宝贝进化成特征中包含“植物型”或“妖精型”的数码宝贝时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| start_of_turn_set_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_INTO_VEG_PLANT_FAIRY_STAGES,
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

    static LALAMON: CardDef = CardDef {
        number: "T-LALA",
        name: "ララモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SUNFLOWMON: CardDef = CardDef {
        number: "T-SUN",
        name: "サンフラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::VEGETATION],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_3() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-100"]));
        let mut e = Engine::new(g, &reg);
        e.act(Action::AdvancePhase);
        assert_eq!(crate::memory_from(e.committed(), 0), 3, "memory set to 3");
    }

    // [Start of Your Turn]: >2 memory → unchanged.
    #[test]
    fn start_of_turn_no_change_above_2() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-100"]));
        let mut e = Engine::new(g, &reg);
        e.act(Action::AdvancePhase);
        assert_eq!(crate::memory_from(e.committed(), 0), 5, "memory unchanged");
    }

    // [Your Turn]: digivolve into a [Plant] Digimon → suspend the Tamer, gain 1 memory.
    #[test]
    fn digivolve_into_plant_suspends_and_gains() {
        let reg = Registry::new(vec![&CARD, &LALAMON, &SUNFLOWMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-100"])); // the Tamer
        g.players[0].battle.push(inst(2, &["T-LALA"])); // the source
        g.players[0].hand = vec!["T-SUN".into()];
        g.players[0].deck = vec!["T-LALA".into(); 3];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 2 + 1,
            "−2 line cost, +1 from the box"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // [Your Turn]: digivolve into a NON-Veg/Plant/Fairy Digimon → no trigger.
    #[test]
    fn digivolve_into_plain_no_trigger() {
        let reg = Registry::new(vec![&CARD, &LALAMON, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-100"]));
        g.players[0].battle.push(inst(2, &["T-LALA"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-LALA".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(r, StepResult::Idle, "no trigger on a non-Plant target");
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer did not suspend"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-FOE"]));
        g.players[0].security = vec!["BT13-100".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-100")),
            "the Tamer played from security for free"
        );
    }
}
