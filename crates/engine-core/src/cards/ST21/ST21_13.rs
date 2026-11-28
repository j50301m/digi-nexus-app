//! ST21-13 Matt Ishida & T.K. Takaishi（石田ヤマト＆高石タケル） — Purple/Yellow Tamer, play cost 3, [ADVENTURE].
//! Effect: [Your Turn] When any Digimon cards with the [ADVENTURE] trait would be played from
//!         your hand, by suspending this Tamer, reduce the play cost by 1.
//!         [Your Turn] All of your level 5 or higher Digimon with the [ADVENTURE] trait gain
//!         ＜Rush＞. (This Digimon can attack the turn it was played.)
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_13::SUSPEND_GATE;

/// "All of your level 5 or higher Digimon with the [ADVENTURE] trait" — a battle-area field
/// Digimon (§4-3-1 incl. egg) carrying the trait AND printed Lv.5+ on its top card. A levelless
/// card (Tamer/Option top) never qualifies (`is_some_and`, not a default).
fn lv5_plus_adventure_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && adventure(d, &crate::card_query::catalog::st21_13::TRAIT_EXACT_1)
        && d.is_level_at_least(5)
}

pub static CARD: CardDef = CardDef {
    number: "ST21-13",
    name: "石田ヤマト＆高石タケル",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Yellow],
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
                            &crate::card_query::catalog::st21_13::TRAIT_EXACT_1,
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
        scope: Scope::YourMatching(lv5_plus_adventure_field_digimon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [ADVENTURE] Digimon — the Rush recipient.
    static ADV5: CardDef = CardDef {
        number: "T-ADV5",
        name: "Advfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Lv.4 [ADVENTURE] Digimon — below the Lv.5+ bound.
    static ADV4: CardDef = CardDef {
        number: "T-ADV4",
        name: "Advfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Lv.5 trait-less Digimon — right level, wrong trait.
    static PLAIN5: CardDef = CardDef {
        number: "T-PLN5",
        name: "Plainfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.3 [ADVENTURE] Digimon — the reducer's played card.
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // An effect-less Tamer card to fill the opponent's security in the attack test.
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Some Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ADV5, &ADV4, &PLAIN5, &ADV3, &TAMER])
    }

    // The grant is live: a Lv.5 [ADVENTURE] Digimon played THIS turn drives a real attack
    // (＜Rush＞ waives §7-1-2-1 summoning sickness) and checks the opponent's security.
    #[test]
    fn rush_lets_a_lv5_adventure_digimon_attack_the_turn_it_was_played() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "ST21-13", false));
        let mut adv5 = inst(2, "T-ADV5", false);
        adv5.played_this_turn = true; // entered play THIS turn
        adv5.entered_turn = 2;
        g.players[0].battle.push(adv5);
        g.players[1].security = vec!["T-TAM".into()]; // effect-less → the check just trashes it
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Rush),
            "the grant is live on the controller's turn"
        );
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                }),
            "＜Rush＞ makes the same-turn attack legal"
        );
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty(), "the check happened");
        assert!(c.players[1].trash.iter().any(|x| x == "T-TAM"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the attacker suspended to attack"
        );
    }

    // A Lv.4 [ADVENTURE] Digimon is below the Lv.5+ bound — no Rush, summoning sickness
    // keeps the same-turn attack illegal. (The easiest delta to miss vs ST20-13.)
    #[test]
    fn lv4_adventure_digimon_gets_no_rush_and_cannot_attack_same_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "ST21-13", false));
        let mut adv4 = inst(2, "T-ADV4", false);
        adv4.played_this_turn = true;
        adv4.entered_turn = 2;
        g.players[0].battle.push(adv4);
        g.players[1].security = vec!["T-TAM".into()];
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "Lv.4 is out of the Lv.5+ scope"
        );
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                }),
            "summoning sickness stands without ＜Rush＞"
        );
    }

    // A Lv.5 trait-less Digimon is out of scope — the trait bound holds too.
    #[test]
    fn lv5_non_adventure_digimon_gets_no_rush() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, "ST21-13", false));
        let mut plain5 = inst(2, "T-PLN5", false);
        plain5.played_this_turn = true;
        plain5.entered_turn = 2;
        g.players[0].battle.push(plain5);
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "no [ADVENTURE] trait → no ＜Rush＞"
        );
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                })
        );
    }

    // [Your Turn] only: on the opponent's turn the grant is off.
    #[test]
    fn no_rush_on_the_opponents_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, "ST21-13", false));
        g.players[0].battle.push(inst(2, "T-ADV5", false));
        g.turn = 0;
        assert!(crate::has_keyword(&g, &reg, 2, Property::Rush));
        g.turn = 1; // the controller is NOT the turn player
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "[Your Turn] only"
        );
    }

    // The shared M6 body also works from this card (own gate prompt; −1, suspend paid).
    #[test]
    fn reducer_yes_from_this_tamer_too() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(6, "ST21-13", false));
        g.players[0].hand = vec!["T-ADV3".into()];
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
        assert_eq!(c.memory, 10 - 1, "paid 2 - 1 = 1");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 6)
                .is_some_and(|i| i.suspended),
            "the suspend cost was paid"
        );
    }

    #[test]
    fn security_plays_the_tamer_for_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ADV3", false));
        g.players[1].security = vec!["ST21-13".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST21-13".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|x| x == "ST21-13"));
    }
}
