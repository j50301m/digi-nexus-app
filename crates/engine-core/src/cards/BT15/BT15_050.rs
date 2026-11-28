//! BT15-050 Cherrymon（ジュレイモン） — Digimon / Green / Lv.5 / DP 6000 / play 6 / digivolve Green 3 from Lv.4
//!   / Ultimate / Virus
//! Traits: Vegetation / Dark Masters
//! [Effect]
//!   [On Play] Reveal the top 4 cards of your deck. Add 2 level 6 or higher cards among them to the
//!     hand. Return the rest to the bottom of the deck.
//!   [End of Your Turn] By deleting 1 of your Digimon, you may play 1 Digimon card with the [Dark
//!     Masters] trait from your hand to an empty space in your breeding area without paying the cost.
//! [Inherited Effect]
//!   ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs any
//!     security checks it normally would.)
//! [Security] (none)
//! Q&A: Q2529 — add as many as possible (1 / 0 level-6+ revealed is fine). Q2530/Q2531 — a Digimon
//!   PLAYED INTO THE BREEDING AREA does NOT fire `[On Play]` / "when a Digimon is played" triggers.
//!   Q2532 — it still has summoning sickness when it moves to the battle area. Q2533 — it can't be
//!   played if "can't be played by effects" applies.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT15-050",
    name: "ジュレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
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
        // [End of Your Turn] M-BREED: by deleting 1 of your Digimon, play 1 [Dark Masters]
        // from hand to the empty breeding area free (shared helper; Q2530/Q2531 suppress [On Play]).
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &Capture::new(
                    |_, _| Ok(Some(&crate::card_query::catalog::bt15_050::TRAIT_EXACT_1)),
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
            grants: &[Modifier::Keyword(Property::Piercing)],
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
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 (two Lv.6 + two Lv.3) → add the two Lv.6, the rest to the deck bottom.
    #[test]
    fn on_play_adds_two_level6() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-050".into()];
        // top 4 (offset 0..3): LV6, LV6, LV3, LV3.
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
            "added both Lv.6 cards"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-LV3"),
            "the Lv.3 fillers returned to the deck"
        );
    }

    // Q2529: only 1 Lv.6 revealed → add that one (the group's min is 0, max 2).
    #[test]
    fn on_play_adds_only_available_level6() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-050".into()];
        g.players[0].deck = vec![
            "T-LV3".into(),
            "T-LV3".into(),
            "T-LV3".into(),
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-LV6").count(),
            1,
            "added the only Lv.6"
        );
    }

    static DM: CardDef = CardDef {
        number: "T-DM50",
        name: "ムゲンドラモン50",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };

    // [End of Your Turn]: delete a battle Digimon → play the [Dark Masters] from hand into empty
    // breeding (free, no [On Play]).
    #[test]
    fn eot_plays_dark_masters_to_breeding() {
        let reg = Registry::new(vec![&CARD, &DM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0; // pass ends the turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-050"])); // a Digimon to delete (cost)
        g.players[0].hand = vec!["T-DM50".into()];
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
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-DM50"))
                .count(),
            1,
            "the [Dark Masters] was played into the breeding area"
        );
    }

    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22), and
    // §16-22 is open to ANY deletion, including the controller's own cost.
    static EVADER: CardDef = CardDef {
        number: "T-EVA50",
        name: "Evademon50",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2 (Q4775): the chosen sacrifice evades, so the "by deleting 1 of your Digimon"
    // cost is not paid and the free breeding play does not follow. The play card is never asked for —
    // that pick lives inside the `Outcome::paid_sequence` continuation.
    #[test]
    fn an_evaded_sacrifice_gives_no_breeding_play() {
        let reg = Registry::new(vec![&CARD, &DM, &EVADER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-050"])); // the carrier of the [End of Your Turn] box
        g.players[0].battle.push(inst(2, &["T-EVA50"])); // the sacrifice — unsuspended, so it may evade
        g.players[0].hand = vec!["T-DM50".into()];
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
                // the activation gate, then the ＜Evade＞ offer — both accepted
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0].breeding.is_empty(),
            "§15-7-2: an unpaid cost gives no breeding play"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-DM50".to_string()],
            "the [Dark Masters] never left the hand"
        );
    }

    // inherited ＜Piercing＞ on the carrier.
    #[test]
    fn inherited_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-050", "T-LV6"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "carrier gains inherited ＜Piercing＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
