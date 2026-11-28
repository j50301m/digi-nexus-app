//! BT15-077 LadyDevimon（レディーデビモン） — Digimon / Purple / Lv.5 / DP 6000 / play 6 / digivolve Purple 3 from Lv.4
//!   / Ultimate / Virus / [Fallen Angel].
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 2 level 6 or higher cards among them to
//!           the hand. Return the rest to the bottom of the deck.
//!         [End of Your Turn] By deleting 1 of your Digimon, you may play 1 Digimon card with the [Dark
//!           Masters] trait from your hand to an empty space in your breeding area without paying the cost.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!           battled.)
//! Security: (none)
//! Q&A: Q2565 — if only 1 level-6+ card is revealed, you add that 1 (add as many as possible). Q2566 —
//!   the breeding-area play does NOT fire [On Play] effects. Q2567 — "when a Digimon is played" effects
//!   do NOT trigger for the breeding-area play. Q2568 — a Digimon played into breeding still can't
//!   attack the turn it came into play even if moved out. Q2569 — a "can't be played by effects" lock
//!   blocks even the breeding-area play.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT15-077",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
                    |_, _| Ok(Some(&crate::card_query::catalog::bt15_077::TRAIT_EXACT_1)),
                    &DARK_MASTERS_BREED,
                )
                .stage(),
            },
        ),
    ],
    // inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV7: CardDef = CardDef {
        number: "T-L7",
        name: "Lv7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 = Lv6 + Lv7 + Lv4 + Lv4 → add both Lv6+ cards to hand, rest to deck bottom.
    #[test]
    fn on_play_adds_two_level_six_plus() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV7, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-077".into()];
        // top 4 (tail = top): LV6(o0), LV7(o1), LV4(o2), LV4(o3).
        g.players[0].deck = vec!["T-L4".into(), "T-L4".into(), "T-L7".into(), "T-L6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0, 1])); // add the Lv6 + Lv7
        }
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-L6"), "Lv6 added");
        assert!(c.players[0].hand.iter().any(|x| x == "T-L7"), "Lv7 added");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-L4"),
            "Lv4 not added"
        );
    }

    // Q2565: only 1 Lv6+ revealed → add that 1 (forced max = 1).
    #[test]
    fn on_play_adds_one_when_only_one_eligible() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-077".into()];
        g.players[0].deck = vec!["T-L4".into(), "T-L4".into(), "T-L4".into(), "T-L6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-L6"),
            "the single Lv6 was added (Q2565)"
        );
    }

    // [End of Your Turn]: delete 1 of your Digimon to play a [Dark Masters] from hand to the empty
    // breeding area for free (M-BREED shared helper).
    #[test]
    fn eot_plays_dark_masters_to_breeding() {
        static DM: CardDef = CardDef {
            number: "T-DM77",
            name: "メタルシードラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            traits: &[crate::TypeTrait::DARK_MASTERS],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DM]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn ending → [End of Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0; // pass ends the turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-077"])); // a Digimon to delete (cost)
        g.players[0].hand = vec!["T-DM77".into()]; // the [Dark Masters] to play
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
                DecisionKind::ChooseCards { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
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
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-DM77"))
                .count(),
            1,
            "the [Dark Masters] was played into the breeding area"
        );
        assert!(c.players[0].hand.is_empty(), "it left the hand");
    }

    // inherited ＜Retaliation＞: a buried LadyDevimon grants ＜Retaliation＞ to the carrier above.
    #[test]
    fn inherited_retaliation_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-077", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "the carrier gained ＜Retaliation＞ from the buried LadyDevimon"
        );
    }
}
