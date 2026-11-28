//! BT19-076 Luminamon（ルミナモン） — Digimon / White / Lv.5 / DP 4000 / play 5 / Ultimate / Vaccine /
//!   [Fairy]·[Xros Heart].
//! Digivolve: [Shademon]: Cost 2 (Special Digivolution Condition — no printed cost-area line).
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Xros Heart], [Blue Flare] or
//!     [Twilight] trait among them to the hand. Return the rest to the bottom of the deck. Then, you
//!     may play 1 Tamer card with a play cost of 4 or less from your hand without paying the cost.
//!   [On Deletion] ＜Save＞
//! [Inherited] (none)
//! [Security] (none)

use crate::card_query::catalog::bt19_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_076::ADD_PICK;

/// A card with the [Xros Heart], [Blue Flare] or [Twilight] trait (§A7 rule-trait view).
fn xros_blue_or_twilight(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_XROS_HEART)
        || r.matches_trait(&query::TRAIT_EXACT_BLUE_FLARE)
        || r.matches_trait(&query::TRAIT_EXACT_TWILIGHT)
}
/// A Tamer card with a play cost of 4 or less.
fn tamer_le4(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.is_play_cost_at_most(4)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch.clone());
            let offset = pick_one_revealed_where(ctx, &revealed, xros_blue_or_twilight, &ADD_PICK)?;
            let mut ops = Vec::new();
            if let Some(offset) = offset {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            Ok(Outcome::then_sequence(ops, |ctx, _| play_tamer(ctx)))
        },
    ))
}

fn play_tamer(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Hand], |card| tamer_le4(&card))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-076",
    name: "ルミナモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // [Special Digivolution Condition] [Digivolve] [Shademon]: Cost 2 (bare-bracket name line).
        DigivolveReq {
            name_exact: Some("シェイドモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞",
                "【消滅時】≪セーブ≫",
                "【消滅時】《儲存》",
                "【消灭时】《保存》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Xros Heart], [Blue Flare] or [Twilight] trait among them to the hand. Return the rest to the bottom of the deck. Then, you may play 1 Tamer card with a play cost of 4 or less from your hand without paying the cost.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「クロスハート」/「ブルーフレア」/「トワイライト」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分の手札から、登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「Xros Heart」/「Blue Flare」/「Twilight」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，從我方手牌中，1張登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“Xros Heart”/“蓝色闪耀”/“黑军”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，可以从我方的手牌中，不支付费用登场1张登场费用不高于4的驯兽师卡牌。",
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
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHADEMON: CardDef = CardDef {
        number: "T-SHADE",
        name: "シェイドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A revealed [Xros Heart] Digimon (the add target).
    static XROS: CardDef = CardDef {
        number: "T-XROS",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // A ≤4 Tamer (in hand) — the free-play candidate.
    static TAMER4: CardDef = CardDef {
        number: "T-TM4",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER5: CardDef = CardDef {
        number: "T-TM5",
        name: "Bigtamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_TAMER: CardDef = CardDef {
        number: "T-ST",
        name: "Savetamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn shademon_name_line_only() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("シェイドモン") && r.cost == 2)
        );
    }

    // [On Play]: reveal 3 (Xros + 2 filler) → add the [Xros Heart] card, rest to deck bottom; then play
    // a ≤4 Tamer from the existing hand for free (a ≤5 Tamer is NOT a candidate).
    #[test]
    fn on_play_adds_and_plays_le4_tamer() {
        let reg = Registry::new(vec![&CARD, &SHADEMON, &XROS, &TAMER4, &TAMER5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-076".into(), "T-TM4".into(), "T-TM5".into()];
        // deck top: offset0 = XROS (added), offset1/2 = filler (to bottom).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-XROS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_add = false;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                DecisionKind::ChooseCards { options, .. } if !saw_add => {
                    saw_add = true;
                    assert_eq!(
                        options,
                        vec!["T-XROS".to_string()],
                        "the add candidate is the [Xros Heart] card"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-TM4".to_string()],
                        "only the ≤4 Tamer is a play candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XROS"),
            "the [Xros Heart] card was added"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TM4")),
            "the ≤4 Tamer was played free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TM5"),
            "the ≤5 Tamer stayed in hand"
        );
        assert!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "the rest returned to the deck"
        );
    }

    // [On Deletion] ＜Save＞: a deleted Luminamon may be placed under a pre-existing Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SAVE_TAMER, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks & deletes p0's Luminamon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        let mut lum = inst(1, &["BT19-076"]);
        lum.suspended = true; // the attack target
        g.players[0].battle.push(lum);
        g.players[0].battle.push(inst(2, &["T-ST"])); // a Tamer to ＜Save＞ under
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 9000 > 4000 → deletes Luminamon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    *options.first().expect("Tamer destination"),
                ])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT19-076"),
            "Luminamon ＜Save＞d under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-076"),
            "saved card not left in trash"
        );
    }
    static REVEALED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RevealedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    #[test]
    fn owned_reveal_finishes_before_fresh_hand_play_and_survives_restore() {
        for reveal_match in [false, true] {
            for accept in [false, true] {
                let reg = Registry::new(vec![&CARD, &REVEALED_TAMER, &TAMER4, &FILLER]);
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 10;
                g.next_iid = 50;
                g.players[0].hand = vec!["BT19-076".into()];
                if !reveal_match {
                    g.players[0].hand.push("T-TM4".into());
                }
                g.players[0].deck = vec!["T-FILL".into(); 3];
                g.players[0]
                    .deck
                    .push(if reveal_match { "T-RT" } else { "T-FILL" }.into());
                let mut e = Engine::new(g, &reg);
                let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
                let target = if reveal_match { "T-RT" } else { "T-TM4" };
                let mut saw_play = false;
                for _ in 0..25 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("decision").clone();
                    if d.prompt.label.as_ref() == Some(&ADD_PICK) {
                        assert_eq!(
                            e.game().players[0].deck.len(),
                            1,
                            "three cards are held outside the deck"
                        );
                        assert!(e.game().players[0].hand.is_empty());
                    }
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&GATED_PLAY_PICK_PROMPT)
                    {
                        saw_play = true;
                        assert_eq!(e.game().players[0].hand, vec![target.to_string()]);
                        assert_eq!(
                            e.game().players[0].deck.len(),
                            if reveal_match { 3 } else { 4 }
                        );
                        assert!(
                            d.prompt.revealed.is_empty(),
                            "the hand choice does not reuse a reveal prompt"
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                        result =
                            e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
                        continue;
                    }
                    result = match d.kind.selection_kind().clone() {
                        DecisionKind::OrderCards {
                            constraints,
                            selected,
                            ..
                        } => e.answer_choice(Answer::Indices(
                            constraints
                                .complete_order(&selected, &selected)
                                .expect("valid default order"),
                        )),
                        DecisionKind::ChooseCards { .. } => {
                            e.answer_choice(Answer::Indices(vec![0]))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        other => panic!("unexpected decision: {other:?}"),
                    };
                }
                assert!(saw_play);
                assert_eq!(result, StepResult::Idle);
                assert_eq!(e.committed().memory, 5);
                assert_eq!(
                    e.committed().players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == target),
                    !accept
                );
                assert_eq!(
                    e.committed().players[0].battle.iter().any(|i| i
                        .stack()
                        .last()
                        .map(String::as_str)
                        == Some(target)),
                    accept
                );
            }
        }
    }

    #[test]
    fn empty_reveal_still_offers_existing_hand_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER4]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-076".into(), "T-TM4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .expect("play gate")
                .prompt
                .processing_label
                .as_ref()
                .or(e.decision().expect("play gate").prompt.label.as_ref()),
            Some(GATED_PLAY_PICK_PROMPT.text())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, vec!["T-TM4".to_string()]);
    }
}
