//! ST20-13 Tai Kamiya & Izzy Izumi（八神太一＆泉光子郎） — Black/Green Tamer, play cost 3, [ADVENTURE].
//! Effect: [Your Turn] When any Digimon cards with the [ADVENTURE] trait would be played from
//!         your hand, by suspending this Tamer, reduce the play cost by 1.
//!         [Opponent's Turn] All of your Digimon with the [ADVENTURE] trait gain ＜Blocker＞.
//!         (This Digimon can block in the blocker timing.)
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_13::SUSPEND_GATE;

/// "All of your Digimon with the [ADVENTURE] trait" — the grant recipient must be a field
/// Digimon (§4-3-1 incl. egg), so an [ADVENTURE] Tamer never gains ＜Blocker＞.
fn adventure_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && adventure(d, &crate::card_query::catalog::st20_13::TRAIT_EXACT_1)
}

pub static CARD: CardDef = CardDef {
    number: "ST20-13",
    name: "八神太一＆泉光子郎",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ADVENTURE],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any Digimon cards with the [ADVENTURE] trait would be played from your hand, by suspending this Tamer, reduce the play cost by 1.",
                "【自分のターン】自分の手札から、特徴に「アドベンチャー」を持つデジモンカードが登場するとき、このテイマーをレストさせることで、支払う登場コスト-1。",
                "【我方回合】從我方手牌中，擁有「大冒險」特徵的數碼寶貝卡登場時，使此馴獸師休息，耗費登場消耗值-1。",
                "【我方的回合】当将要从我方的手牌中，登场拥有“大冒险”特征的数码宝贝卡牌时，可将此驯兽师转换为休息状态，并使需支付的登场费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| {
                        adventure_play_discount_available(
                            ctx,
                            &crate::card_query::catalog::st20_13::TRAIT_EXACT_1,
                        )
                    },
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&SUSPEND_GATE),
                        payment: CostPlan::One(CostPart::SuspendSelf),
                        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(1)),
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
        scope: Scope::YourMatching(adventure_field_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // The ＜Blocker＞ grant is live only on the opponent's turn, lands only on [ADVENTURE]
    // field Digimon, and never on the (itself [ADVENTURE]) Tamer.
    #[test]
    fn blocker_only_on_opponents_turn_and_only_adventure_digimon() {
        let reg = Registry::new(vec![&CARD, &ADV3, &PLAIN3]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, "ST20-13", false));
        g.players[0].battle.push(inst(2, "T-ADV3", false));
        g.players[0].battle.push(inst(3, "T-PLN3", false));
        g.turn = 1; // [Opponent's Turn] relative to p0, the Tamer's controller
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "the [ADVENTURE] Digimon gains ＜Blocker＞ on the opponent's turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "a trait-less Digimon gets nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the Tamer itself (not a Digimon) gets nothing"
        );
        g.turn = 0; // the controller's own turn → the grant is off
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "[Opponent's Turn] only"
        );
    }

    // The shared M6 body also works from this card (own gate prompt; −1, suspend paid).
    #[test]
    fn reducer_yes_from_this_tamer_too() {
        let st20_02 = crate::cards::card("ST20-02").expect("ST20-02 registered");
        let reg = Registry::new(vec![&CARD, st20_02]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(6, "ST20-13", false));
        g.players[0].hand = vec!["ST20-02".into()]; // empty deck → its [On Play] auto-resolves
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("decision").prompt.label.as_ref(),
            Some(SUSPEND_GATE.text()),
            "the gate names THIS Tamer"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid 3 - 1 = 2");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 6)
                .is_some_and(|i| i.suspended),
            "the suspend cost was paid"
        );
    }

    // §16-10 overlap with real cards: ST20-12 AND ST20-13 both ready → two gates, −2 total.
    #[test]
    fn both_tamers_stack_to_minus_two() {
        let st20_02 = crate::cards::card("ST20-02").expect("ST20-02 registered");
        let st20_12 = crate::cards::card("ST20-12").expect("ST20-12 registered");
        let reg = Registry::new(vec![&CARD, st20_12, st20_02]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, "ST20-12", false));
        g.players[0].battle.push(inst(6, "ST20-13", false));
        g.players[0].hand = vec!["ST20-02".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "paid 3 - 2 = 1");
        assert!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.iid == 5 || i.iid == 6)
                .all(|i| i.suspended),
            "both Tamers paid their suspend"
        );
    }

    // Box coverage: effect[1] `[Security]` — the checked Tamer is played for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ADV3]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, "T-ADV3", false)); // the attacker
        g.players[0].security = vec!["ST20-13".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST20-13".to_string()]),
            "the Tamer entered the field from security"
        );
        assert!(c.players[0].security.is_empty(), "the security card left");
    }
}
