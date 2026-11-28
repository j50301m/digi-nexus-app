//! BT4-102 Aqua Viper（アクア・バイパー） — Blue Option, play cost 3.
//! Effect: [Main] Return 1 of your Digimon to its owner's hand to return up to 2 of your opponent's
//!         level 4 or lower Digimon to their owners' hands. Trash all of the digivolution cards of
//!         those Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): a §15-7 "by returning 1 of your Digimon to the hand"
//!   COST → then the benefit. The cost is MANDATORY (not "you may"): the §15-7-2 cost must be paid
//!   for the benefit, so with no friendly Digimon to return, the whole effect does nothing. Pick 1
//!   of YOUR Digimon (`Op::ReturnToHand`), then return UP TO 2 opponent Lv.4-or-lower Digimon
//!   (mass-style "up to N" — labeled, not gated) (`Op::ReturnToHand` each). §4-7-8: a return trashes
//!   the bounced Digimon's digivolution + link cards automatically, so "Trash all of the
//!   digivolution cards" needs no extra op (Q1265/Q1266: a token bounced is removed from the game,
//!   but it satisfies the cost — handled by the shared return op).
//! - effect[1] `[Security]`: add the revealed card to its owner's hand
//!   (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_102::COST_PICK;
use crate::decision::prompt::catalog::bt4_102::MAIN_GATE;
use crate::decision::prompt::catalog::bt4_102::OPP_PICK;

const AQUA_VIPER_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToHand {
        candidates: |ctx| {
            // §15-7-2: the "by returning 1 of your Digimon" cost must be payable for the benefit.
            if ctx.all_digimons(Filter::your_digimon()).is_empty() {
                return Vec::new();
            }
            // §15-7-4: the return is an optional cost — the gate is the run's first question, ahead of
            // the pick that chooses WHICH of your Digimon pays it.
            ctx.all_digimons(Filter::your_digimon())
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "up to 2" of your opponent's Lv.4-or-lower Digimon — a labeled mass pick (0..=2).
        // §4-7-8 trashes each bounced Digimon's digivolution + link cards.
        let opp =
            ctx.pick_digimons_prompt(Filter::opponent_digimon().max_level(4), 0, 2, &OPP_PICK)?;
        Ok(ops_or_nothing(
            Simultaneous::ReturnToHand { targets: opp }.into_ops(),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT4-102",
    name: "アクア・バイパー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Return 1 of your Digimon to its owner's hand to return up to 2 of your opponent's level 4 or lower Digimon to their owners' hands. Trash all of the digivolution cards of those Digimon.",
                "【メイン】自分のデジモン1体を手札に戻すことで、Lv.4以下の相手のデジモンを2体までを手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】將我方1隻數碼寶貝放回手牌，並將對方至多2隻LV4以下的數碼寶貝放回手牌。廢除該數碼寶貝持有的進化元卡。",
                "【主要】可将我方的1只数码宝贝放回到手牌中，并将对方最多2只等级不高于Lv.4的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &AQUA_VIPER_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BSRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Blue Source",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Return 1 of yours (cost) → return up to 2 opponent Lv.4-or-lower Digimon, trashing their
    // digivolution cards (§4-7-8). A Lv.5 opponent is NOT eligible.
    #[test]
    fn returns_own_then_two_low_opponents() {
        let reg = Registry::new(vec![&CARD, &BSRC, &MINE, &EGG, &LOW, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT4-102".into()];
        g.players[0].battle.push(inst(1, &["T-BSRC"])); // blue colour + cost target
        g.players[0].battle.push(inst(2, &["T-MINE"]));
        // Opponent: two Lv.4-or-lower (one with a digivolution card) + one Lv.5 (ineligible).
        g.players[1].battle.push(inst(10, &["T-EGG", "T-LOW"])); // Lv.4, has EGG under
        g.players[1].battle.push(inst(11, &["T-MINE"])); // Lv.3
        g.players[1].battle.push(inst(12, &["T-HIGH"])); // Lv.5 — not eligible
        let mut e = Engine::new(g, &reg);
        // Cost pick (choose own iid 2), then up to 2 opponents (10 and 11).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // activation gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        // The opponent pick must NOT offer the Lv.5.
        match e.decision().expect("opp pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(options.contains(&10) && options.contains(&11) && !options.contains(&12));
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        // Own iid 2 returned; opponents 10 and 11 returned; 12 stays.
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11)
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 12));
        // §4-7-8: the EGG under iid 10 was trashed (it does NOT return to hand with the top).
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
        assert!(c.players[1].hand.iter().any(|x| x == "T-LOW"));
        assert!(!c.players[1].hand.iter().any(|x| x == "T-EGG"));
    }

    // effect[1] [Security]: adds this card to its owner's hand off a security check.
    #[test]
    fn security_returns_this_card_to_hand() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT4-102".into()];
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
            c.players[0].hand.iter().any(|x| x == "BT4-102"),
            "the card was added to its owner's hand"
        );
        assert!(!c.players[0].security.iter().any(|x| x == "BT4-102"));
    }

    // "up to 2" is a real range: returning just 1 opponent (or 0) is legal even with two eligible.
    #[test]
    fn up_to_two_allows_returning_one() {
        let reg = Registry::new(vec![&CARD, &BSRC, &MINE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT4-102".into()];
        g.players[0].battle.push(inst(1, &["T-BSRC"])); // blue source + the sole cost target
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        g.players[1].battle.push(inst(11, &["T-MINE"]));
        let mut e = Engine::new(g, &reg);
        // Cost pick is forced (only iid 1), then choose to return just ONE opponent.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // activation gate
        // forced cost pick shown first
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the second eligible opponent was left in play (up to 2, returned 1)"
        );
    }

    // §15-7-4: declining the gate returns neither your own Digimon nor the opponent's.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BSRC, &MINE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT4-102".into()];
        g.players[0].battle.push(inst(1, &["T-BSRC"]));
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "your own Digimon stayed on the field"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's Digimon stayed on the field"
        );
    }
}
