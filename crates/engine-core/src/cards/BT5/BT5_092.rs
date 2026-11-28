//! BT5-092 Nokia Shiramine（白峰ノキア） — White Tamer, play cost 3.
//! Effect: [On Play] You may play 1 [Agumon] or [Gabumon] from your hand without paying its memory
//!           cost.
//!         [Main] When digivolving one of your Digimon into a Digimon card in your hand with
//!           [Garurumon], [Omnimon], or [Greymon] (other than [DoruGreymon], [BurningGreymon], or
//!           [DexDoruGreymon]) in its name, you may suspend this Tamer to reduce the memory cost of
//!           the digivolution by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[0] `[On Play]`: optionally play 1 [Agumon] OR [Gabumon] (an OR over names the AND-only
//!   filter can't express) from hand for free — a gated "you may" via `play_one_card_from_zones_gated`.
//! - effect[1] `[Main]` `When::WouldDigivolve` (the §16-10 ＜Digisorption＞-shape window, but the cost
//!   is "suspend THIS Tamer"): when one of your Digimon would digivolve INTO an in-hand card whose
//!   name holds 「ガルルモン」/「オメガモン」/「グレイモン」, you may suspend this Tamer to reduce
//!   the digivolve cost by 1 (`Outcome::Prevent { cost_sequence: Suspend(self), ReduceDigivolveCost(1) }`).
//!   The window's `Event::WouldDigivolve` carries the in-hand target card id (`into`).
//! - effect[2] `[Security]`: play this Tamer for free.

use crate::card_query::catalog::bt5_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_092::AGU_GABU_GATE;
use crate::decision::prompt::catalog::bt5_092::SUSPEND_GATE;

// "[Agumon] or [Gabumon]" — bare-name (exact, alias-aware) Digimon.
fn agumon_or_gabumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_AGUMON.matches(&d) || query::NAME_EXACT_GABUMON.matches(&d))
}

// The §2-3-1-3 target-name predicate: the name holds 「ガルルモン」, 「オメガモン」 or 「グレイモン」.
fn target_name_ok(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GARURUMON.matches(&d)
        || query::NAME_CONTAINS_OMNIMON.matches(&d)
        || greymon_named(&d, &crate::card_query::catalog::bt5_092::NAME_CONTAINS_1)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], agumon_or_gabumon, &AGU_GABU_GATE)
}

static WOULD_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller || !your_digimon_is_digivolving(ctx) {
            return false;
        }
        let Event::WouldDigivolve {
            into,
            origin: DigivolveOrigin::Hand,
            ..
        } = &ctx.event
        else {
            return false;
        };
        // "into a Digimon card in your hand holding 「ガルルモン」/「オメガモン」/「グレイモン」".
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
    number: "BT5-092",
    name: "白峰ノキア",
    card_type: CardType::Tamer,
    colors: &[Color::White],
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
                "[On Play] You may play 1 [Agumon] or [Gabumon] from your hand without paying its memory cost.",
                "【登場時】自分の手札から、「アグモン」か「ガブモン」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，使1張「亞古獸」或「加布獸」不需耗費消耗值即可登場。",
                "【登场时】可以不支付费用从我方的手牌中登场1只“亚古兽”或“加布兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] When digivolving one of your Digimon into a Digimon card in your hand with [Garurumon], [Omnimon], or [Greymon] (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]), in its name, you may suspend this Tamer to reduce the memory cost of the digivolution by 1.",
                "【メイン】自分のデジモンが手札の名称に「グレイモン」か「ガルルモン」か「オメガモン」を含むデジモンカードに進化するとき、このテイマーをレストさせることで、支払う進化コストを-1する。",
                "【主要】我方的數碼寶貝進化成手牌中名稱含有「暴龍獸」或「加魯魯獸」或「奧米加獸」的數碼寶貝時，使此馴獸師休息，並耗費進化消耗值-1。",
                "【主要】当我方数码宝贝将要进化成手牌中名称中包含“暴龙兽”或“加鲁鲁兽”或“奥米加兽”的数码宝贝卡牌时，可将此驯兽师转换为休息状态，并使需支付的进化费用-1。",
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
                turn: TurnScope::Unmarked,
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

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 base that can digivolve into Greymon (the target).
    static AGUMON_BASE: CardDef = CardDef {
        number: "T-AGB",
        name: "AguBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GRY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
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
    // ドルグレモン — an English "Greymon" that holds no 「グレイモン」.
    static DORU: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルグレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1: [On Play] plays an Agumon from hand for free.
    #[test]
    fn on_play_plays_agumon_free() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT5-092".into(), "T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AGU")),
            "Agumon was played for free"
        );
    }

    // box2: digivolving into Greymon offers the suspend-discount; paying reduces the cost by 1.
    #[test]
    fn digivolve_into_greymon_discounted_by_suspending_tamer() {
        let reg = Registry::new(vec![&CARD, &AGUMON_BASE, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT5-092")); // Tamer (unsuspended)
        g.players[0].battle.push(on_field(2, "T-AGB")); // the Lv.4 base
        g.players[0].hand = vec!["T-GRY".into()]; // Greymon (cost 3 line)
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
        // memory: before − (3 − 1 discount) = before − 2.
        assert_eq!(c.memory, before - 2, "digivolve cost reduced by 1 (3 → 2)");
    }

    // box2 negative: an EXCLUDED name (DoruGreymon) does NOT open the discount window.
    #[test]
    fn excluded_greymon_no_discount() {
        let reg = Registry::new(vec![&CARD, &AGUMON_BASE, &DORU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT5-092"));
        g.players[0].battle.push(on_field(2, "T-AGB"));
        g.players[0].hand = vec!["T-DORU".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        // No suspend window — the digivolve resolves at full cost with no decision.
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(r, StepResult::Idle, "no discount offer for ドルグレモン");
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

    // box #2 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &AGUMON_BASE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-AGB")); // attacker
        g.players[0].security = vec!["BT5-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT5-092".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }
}
