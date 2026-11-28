//! BT2-088 Taiga（タイガ） — Green Tamer, play cost 3.
//! Effect: [Your Turn] All of your Digimon with [Tyrannomon] in their names gain ＜Piercing＞.
//!         (When this Digimon attacks and deletes an opponent's Digimon and survives the
//!         battle, it performs any security checks it normally would.)
//!         [Your Turn] When digivolving one of your Digimon into a Digimon card in your hand
//!         with [Tyrannomon] in its name, you may suspend this Tamer to reduce the memory cost
//!         of the digivolution by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::card_query::catalog::bt2_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_088::REDUCE_GATE;

/// "w/[Tyrannomon] in its name" (§2-3-1-3 contains, alias-aware).
fn tyrannomon_named(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_TYRANNOMON)
}
// [Your Turn] (N1 pool-2): by suspending this Tamer, reduce a digivolve into a [Tyrannomon]
// Digimon card in hand by 1.

pub static CARD: CardDef = CardDef {
    number: "BT2-088",
    name: "タイガ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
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
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When digivolving one of your Digimon into a Digimon card in your hand with [Tyrannomon] in its name, you may suspend this Tamer to reduce the memory cost of the digivolution by 1.",
                "【自分のターン】自分のデジモンが手札の名称に「ティラノモン」を含むデジモンカードに進化するとき、このテイマーをレストさせることで、支払う進化コストを-1する。",
                "【我方回合】我方的數碼寶貝進化成手牌中名稱包含「巨龍獸」的數碼寶貝卡時，使此馴獸師休息，並耗費進化消耗值-1。",
                "【我方的回合】当我方数码宝贝进化成手牌中的名称中包含“巨龙兽”的数码宝贝卡牌时，可将此驯兽师转换为休息状态，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| {
                        tamer_digivolve_discount_available(ctx, |card| tyrannomon_named(&card))
                    },
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&REDUCE_GATE),
                        payment: CostPlan::One(CostPart::SuspendSelf),
                        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
                    }),
                },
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|d| tyrannomon_named(d)),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Tyrannomon]-named Digimon (gets ＜Piercing＞ on your turn).
    static TYRANNO4: CardDef = CardDef {
        number: "T-TYR4",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The Lv.5 [Tyrannomon] hand target (printed line: green Lv.4, cost 3).
    static METAL_TYR: CardDef = CardDef {
        number: "T-MTYR",
        name: "メタルティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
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
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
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

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TYRANNO4, &METAL_TYR, &PLAIN, &FILLER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g
    }

    // Box1: [Your Turn] all your [Tyrannomon]-name Digimon gain ＜Piercing＞ (others don't).
    #[test]
    fn grants_piercing_to_tyrannomon_named_on_your_turn() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT2-088"])); // Taiga
        g.players[0].battle.push(inst(2, &["T-TYR4"])); // [Tyrannomon] → Piercing
        g.players[0].battle.push(inst(3, &["T-PLAIN"])); // not → no Piercing
        assert!(has_keyword(&g, &reg, 2, Property::Piercing));
        assert!(!has_keyword(&g, &reg, 3, Property::Piercing));
        // [Your Turn]: dormant on the opponent's turn.
        g.turn = 1;
        assert!(!has_keyword(&g, &reg, 2, Property::Piercing));
    }

    // Box2 (N1 pool-2): digivolving a [Tyrannomon] source into a [Tyrannomon] hand card, with
    // Taiga in play, offers "suspend Taiga to reduce by 1"; paying it cuts 3 − 1 = 2 and
    // suspends Taiga.
    #[test]
    fn pool2_reducer_suspends_taiga_to_cut_one() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-TYR4"])); // the digivolving source
        g.players[0].battle.push(inst(5, &["BT2-088"])); // Taiga (the reducer carrier)
        g.players[0].hand = vec!["T-MTYR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(REDUCE_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "3 − 1 = 2 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "Taiga was suspended as the cost"
        );
    }

    // effect[1] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].security = vec!["BT2-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-088")),
            "the Tamer played from security for free"
        );
    }

    // Box2 negative: digivolving into a NON-[Tyrannomon] hand card never opens the window.
    #[test]
    fn pool2_reducer_skips_non_tyrannomon_target() {
        // A Lv.4 [Tyrannomon] source digivolves into a Lv.5 NON-[Tyrannomon] hand target.
        let reg = Registry::new(vec![&CARD, &TYRANNO4, &PLAIN5, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-TYR4"]));
        g.players[0].battle.push(inst(5, &["BT2-088"]));
        g.players[0].hand = vec!["T-PLAIN5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle, // no window — not a [Tyrannomon] target
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "full printed line cost");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| !i.suspended)
        );
    }

    // A non-[Tyrannomon] Lv.5 hand target for the negative test.
    static PLAIN5: CardDef = CardDef {
        number: "T-PLAIN5",
        name: "Plainfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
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
}
