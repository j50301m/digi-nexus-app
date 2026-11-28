//! BT15-070 DemiDevimon（ピコデビモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / digivolve Purple 0 from Lv.2
//!   / Rookie / Virus / [Evil].
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Myotismon] in its text
//!           among them to the hand. Return the rest to the bottom of the deck. If you added cards,
//!           trash 1 card in your hand.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!           battled.)
//! Security: (none)
//!
//! "[Myotismon] in its text" (Q5846) is the whole printed card — name, traits, effects, inherited,
//! (Rule), security, every requirement line — so a card that names [Myotismon] only in its rules
//! text qualifies.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_070::ADD_PICK;
use crate::decision::prompt::catalog::bt15_070::TRASH_PICK;

/// "[Myotismon] in its text" (Q5846).
fn myotismon_in_text(r: &RevealedCard) -> bool {
    crate::card_query::catalog::bt15_070::TEXT_MYOTISMON.matches(r)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        add_revealed,
    ))
}

fn add_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let chosen = pick_one_revealed_where(ctx, &reveal, myotismon_in_text, &ADD_PICK)?;
    let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
    if to_hand_offsets.is_empty() {
        return return_then_trash(batch, false);
    }
    Ok(Outcome::then_sequence(
        vec![Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: to_hand_offsets,
        }],
        move |_, applied| return_then_trash(batch, applied.count(0) > 0),
    ))
}

fn return_then_trash(batch: RevealBatch, added: bool) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: Vec::new(),
        }],
        move |ctx, _| {
            if !added {
                return Ok(Outcome::Nothing);
            }
            let hand = ctx.game.own_hand().to_vec();
            let indices = ctx.pick_from_cards_prompt(hand, 1, 1, &TRASH_PICK)?;
            Ok(if indices.is_empty() {
                Outcome::Nothing
            } else {
                Outcome::Sequence(vec![Op::TrashFromHand {
                    player: ctx.controller,
                    indices,
                }])
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-070",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Myotismon] in its text among them to the hand. Return the rest to the bottom of the deck. If you added cards, trash 1 card in your hand.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の「ヴァンデモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。加えたなら、自分の手札を1枚破棄する。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張有記載「吸血魔獸」的卡片加入手牌。其餘卡片放回卡組下面。若有加入手牌，廢除我方手牌1張。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张记述有“吸血魔兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。若加入了手牌，则丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    // inherited ＜Retaliation＞ (a digivolution card grants it to the carrier above).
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

    static MYOTISMON: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static VENOM: CardDef = CardDef {
        number: "T-VEN",
        name: "ヴェノムヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier (Lv.4) to bury DemiDevimon under, for the inherited ＜Retaliation＞ test.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 = Myotismon + filler×3 → add Myotismon, then trash 1 hand card.
    #[test]
    fn on_play_adds_myotismon_then_trashes() {
        let reg = Registry::new(vec![&CARD, &MYOTISMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-070".into(), "T-FILL".into()]; // a spare to trash
        // top 4 (tail = top): MYOTISMON(o0), FILLER(o1), FILLER(o2), FILLER(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MYO".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } if d.prompt.label.as_ref() == Some(&ADD_PICK) => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0])) // add Myotismon
                }
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0]
                            .hand
                            .iter()
                            .any(|c| c == MYOTISMON.number)
                    );
                    assert_eq!(
                        e.game().players[0].deck.len(),
                        3,
                        "rest returned before the hand-trash question"
                    );
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0])) // trash the spare
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MYO"),
            "Myotismon added to hand"
        );
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "trashed exactly 1 hand card after adding"
        );
    }

    // [On Play]: VenomMyotismon (name CONTAINS Myotismon) is a valid add.
    #[test]
    fn venom_myotismon_is_addable() {
        let reg = Registry::new(vec![&CARD, &VENOM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-070".into(), "T-FILL".into()]; // a spare to trash so T-VEN survives
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-VEN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ADD: revealed offset 0 = T-VEN (the only [Myotismon]).
                DecisionKind::ChooseCards { .. } if d.prompt.label.as_ref() == Some(&ADD_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                // TRASH: index 0 of the candidate list = the spare T-FILL (the just-added T-VEN trails).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEN"),
            "VenomMyotismon added (name contains Myotismon)"
        );
    }

    // [On Play]: no [Myotismon] revealed → no add, no trash, all 4 to the deck bottom.
    #[test]
    fn no_myotismon_revealed_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-070".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let hand_before = 1; // after playing DemiDevimon, 1 card (the spare filler) remains
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Indices(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "nothing trashed (nothing added)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "hand unchanged (no add)"
        );
    }

    // inherited ＜Retaliation＞: a buried DemiDevimon grants ＜Retaliation＞ to the carrier above.
    #[test]
    fn inherited_retaliation_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-070", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "the carrier gained ＜Retaliation＞ from the buried DemiDevimon"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
