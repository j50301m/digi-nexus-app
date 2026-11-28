//! BT15-027 Scorpiomon（アノマロカリモン） — Blue Digimon, Lv.5, DP 6000, play cost 6, Ultimate, [Ancient Crustacean], Data.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect:
//!   [On Play] Reveal the top 4 cards of your deck. Add 2 level 6 or higher cards among them to the
//!     hand. Return the rest to the bottom of the deck.
//!   [End of Your Turn] By deleting 1 of your Digimon, you may play 1 Digimon card with the [Dark
//!     Masters] trait from your hand to an empty space in your breeding area without paying the cost.
//! Inherited: ＜Blocker＞
//! Security: (none)
//!
//! Q&A references: Q2508, Q2509, Q2510, Q2511.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT15-027",
    name: "アノマロカリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANCIENT_CRUSTACEAN],
    effect_texts: &[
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
                "[On Play] Reveal the top 4 cards of your deck. Add 2 level 6 or higher cards among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から4枚オープンする。その中のLv.6以上のカード2枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中2張Lv.6以上的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中2张Lv.6或更高等级的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By deleting 1 of your Digimon, you may play 1 Digimon card with the [Dark Masters] trait from your hand to an empty space in your breeding area without paying the cost.",
                "【自分のターン終了時】自分のデジモン1体を消滅させることで、自分の手札から、特徴に「ダークマスターズ」を持つデジモンカード1枚を空いている自分の育成エリアにコストを支払わずに登場できる。",
                "【我方回合結束時】消滅我方1隻數碼寶貝，並從我方手牌中，1張擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
                "【我方的回合结束时】可消灭我方的1只数码宝贝，并可以从我方的手牌中，不支付费用将1张拥有“黑暗四天王”特征的数码宝贝卡牌登场到我方空闲的养成区中。",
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
                run: |ctx| reveal_top4_add_up_to_2_level6(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &Capture::new(
                    |_, _| Ok(Some(&crate::card_query::catalog::bt15_027::TRAIT_EXACT_1)),
                    &DARK_MASTERS_BREED,
                )
                .stage(),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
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

    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Megamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Dark Masters] Lv.6 in hand (the breeding-play target).
    static DM: CardDef = CardDef {
        number: "T-DM",
        name: "メタルシードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        traits: &[crate::TypeTrait::DARK_MASTERS],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A [Dark Masters] whose [On Play] would DRAW 1 — used to prove the breeding play SUPPRESSES it
    // (Q2509/Q2510: a Digimon played into the breeding area does not fire [On Play] / "when played").
    static DM_ONPLAY: CardDef = CardDef {
        number: "T-DMP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        traits: &[crate::TypeTrait::DARK_MASTERS],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 (two Lv.6 + two Lv.3) → add both Lv.6, rest to deck bottom.
    #[test]
    fn on_play_adds_two_level6() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-027".into()];
        g.players[0].deck = vec![
            "T-LV3".into(),
            "T-LV3".into(),
            "T-LV6".into(),
            "T-LV6".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-LV6").count(),
            2,
            "added both Lv.6"
        );
    }

    // [End of Your Turn]: delete a battle Digimon → play the [Dark Masters] from hand into empty
    // breeding (free, no [On Play]).
    #[test]
    fn eot_plays_dark_masters_to_breeding() {
        let reg = Registry::new(vec![&CARD, &DM]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn ending → [End of Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0; // pass ends the turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-027"])); // a Digimon to delete (cost)
        g.players[0].hand = vec!["T-DM".into()]; // the [Dark Masters] to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost Digimon was deleted"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-DM"))
                .count(),
            1,
            "the [Dark Masters] was played into the breeding area"
        );
        assert!(c.players[0].hand.is_empty(), "it left the hand");
    }

    #[test]
    fn paid_deletion_can_decline_breeding_play_after_restore() {
        let reg = Registry::new(vec![&CARD, &DM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-027"]));
        g.players[0].hand = vec!["T-DM".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);

        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert!(e.game().players[0].battle.is_empty());
        assert_eq!(e.game().players[0].trash, vec!["BT15-027"]);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        let mut restored = Engine::restore(e.snapshot(), &reg);
        assert_eq!(restored.decision(), e.decision());
        assert_eq!(
            restored.answer_choice(Answer::Indices(vec![])),
            StepResult::Idle
        );
        assert!(restored.committed().players[0].breeding.is_empty());
        assert_eq!(restored.committed().players[0].hand, vec!["T-DM"]);
        assert_eq!(restored.committed().players[0].trash, vec!["BT15-027"]);
    }

    #[test]
    fn occupied_breeding_with_a_candidate_still_allows_the_cost() {
        for pay in [false, true] {
            let reg = Registry::new(vec![&CARD, &DM, &LV3]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 7;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[CARD.number]));
            g.players[0].breeding.push(inst(2, &[LV3.number]));
            g.players[0].hand = vec![DM.number.into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
            let r = e.answer_choice(if pay {
                Answer::Iids(vec![1])
            } else {
                Answer::Bool(false)
            });
            assert_eq!(r, StepResult::Idle);
            assert_eq!(e.committed().players[0].battle.is_empty(), pay);
            assert_eq!(e.committed().players[0].hand, vec![DM.number]);
            assert_eq!(e.committed().players[0].breeding[0].stack(), &[LV3.number]);
        }
    }

    #[test]
    fn inherited_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-027", "T-LV6"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "carrier gains inherited ＜Blocker＞"
        );
    }

    // Q2509/Q2510: a [Dark Masters] played into the breeding area by the EOT effect does NOT fire its
    // [On Play] (here a draw). The played card's [On Play] would draw "T-LV3" if it fired; assert it does
    // not — proving `play_hand_card_to_breeding` suppresses the trigger.
    #[test]
    fn eot_breeding_play_suppresses_on_play() {
        let reg = Registry::new(vec![&CARD, &DM_ONPLAY, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-027"])); // a Digimon to delete (cost)
        g.players[0].hand = vec!["T-DMP".into()]; // the [Dark Masters] with an [On Play] draw
        g.players[0].deck = vec!["T-LV3".into()]; // if [On Play] wrongly fired, it would draw this
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DMP")),
            "the [Dark Masters] reached the breeding area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-LV3"),
            "the breeding play did NOT fire the [On Play] draw (Q2509/Q2510)"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-LV3"),
            "T-LV3 stayed in the deck (no draw)"
        );
    }

    // §15-7-2 (Q4775): the sacrifice is immune to deletion by effects, so the "by deleting 1
    // of your Digimon" cost is never paid — and an unpaid "by" condition gives no free breeding play.
    // The play card is not even asked for: that pick lives inside the `Outcome::paid_sequence` continuation.
    #[test]
    fn a_cost_that_cannot_be_paid_gives_no_breeding_play() {
        let reg = Registry::new(vec![&CARD, &DM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 30;
        let mut payer = inst(1, &["BT15-027"]);
        payer.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(payer);
        g.players[0].hand = vec!["T-DM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the immune sacrifice survived — the cost was not paid"
        );
        assert!(
            c.players[0].breeding.is_empty(),
            "§15-7-2: an unpaid cost gives no breeding play"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-DM".to_string()],
            "the [Dark Masters] never left the hand"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
