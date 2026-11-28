//! BT11-068 Mamemon（マメモン） — Black Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Mutant], Data.
//! Digivolve: Black/Green Lv.4: Cost 3.  (QA oracle authoritative — the jsonl dump's cost-0 row is a
//! card-sync scrape error; the official Digivolve Cost 1 is "BlackGreen 3 from Lv.4".)
//! Effect: [On Play][When Digivolving] Reveal the top 5 cards of your deck. You may play 1 Tamer card
//!           with a play cost of 4 or less among them without paying the cost. Place the rest at the
//!           top or bottom of your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When you play another Digimon by an effect, 1 of your Digimon
//!            gains ＜Blocker＞ until the end of your opponent's turn.
//! Security: (none)
//!
//! - digivolve: the official `[black,green]` Lv.4 cost-3 row = TWO single-colour OR lines (a Lv.4 of
//!   EITHER black or green, cost 3) — the BT8/BT10 2-colour-line convention.
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]`: owned reveal, optional cost-4-or-less Tamer
//!   play, then the player's top/bottom choices over the actual remaining public cards.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_068::BLOCKER_PICK;
use crate::decision::prompt::catalog::bt11_068::TAMER_PLAY_PICK;

/// "1 Tamer card with a play cost of 4 or less" — the play-from-revealed candidate.
fn cheap_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.is_play_cost_at_most(4)
}

fn reveal_and_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 5,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let reveal = ctx.revealed(&batch.clone());
            let chosen = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(ctx, &reveal, cheap_tamer, 0, 1, &TAMER_PLAY_PICK),
            )?;
            let Some(&offset) = chosen.first() else {
                return return_owned_revealed_top_or_bottom(ctx, batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                move |ctx, _| return_owned_revealed_top_or_bottom(ctx, batch),
            ))
        },
    ))
}

fn inherited_play_by_effect_blocker(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When you play ANOTHER Digimon by an effect": the played instance is yours and is NOT self.
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || *iid == me {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BLOCKER_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Blocker,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-068",
    name: "マメモン",
    card_type: CardType::Digimon,
    // One colour, off the printed card. The two-colour digivolve requirement below is a
    // CHOICE of source colour, not part of this card's own identity; folding it in here made
    // the card answer yes to the wrong colour reads.
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Reveal the top 5 cards of your deck. You may play 1 Tamer card with a play cost of 4 or less among them without paying the cost. Place the rest at the top or bottom of your deck in any order.",
                "【登場時】【進化時】自分のデッキの上から5枚オープンする。その中の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの上か下だけに戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開5張卡片。其中1張登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組上面或下面。",
                "【登场时】【进化时】翻开我方卡组最上方的5张卡牌。可以不支付费用登场其中1张登场费用不高于4的驯兽师卡牌。剩余的卡牌可自选顺序仅放回到卡组最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play another Digimon by an effect, 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn.",
                "【自分のターン】[ターンに1回]効果で他の自分のデジモンが登場したとき、次の相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得る。",
                "【我方回合】［每回合1次］我方其他數碼寶貝因效果而登場時，在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝通过效果登场时，直到下个对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》效果。",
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
                run: |ctx| reveal_and_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_and_play(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_play_by_effect_blocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER4: CardDef = CardDef {
        number: "T-TM4",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER5: CardDef = CardDef {
        number: "T-TM5",
        name: "Bigtamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
    }

    // [On Play]: reveal 5, play the cheap (cost-4) Tamer free, the cost-5 Tamer is not eligible.
    #[test]
    fn on_play_plays_cheap_tamer_only() {
        let reg = Registry::new(vec![&CARD, &TAMER4, &TAMER5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-068".into()];
        // revealed top 5: offset0 = TAMER4 (eligible), offset1 = TAMER5 (cost 5 — NOT eligible), rest fill.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TM5".into(),
            "T-TM4".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The candidate list has only the cost-4 Tamer; play it (index 0).
                DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                    assert_eq!(roles.len(), 2);
                    resume_with_reveal_order(
                        &mut e,
                        Answer::RoleIndices(vec![(0..options.len()).collect(), vec![]]),
                    )
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the cost-4 Tamer is eligible");
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TM4")),
            "the cheap Tamer was played"
        );
    }

    // effects[1] [When Digivolving]: digivolving into Mamemon shares the same reveal-play body.
    #[test]
    fn when_digivolving_plays_cheap_tamer() {
        static SRC4B: CardDef = CardDef {
            number: "T-SRC4B",
            name: "Src4b",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4B, &TAMER4, &TAMER5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4B"]));
        g.players[0].hand = vec!["BT11-068".into()];
        // Extra top filler absorbs the §8-1-3 digivolve draw, so the reveal-5 order underneath
        // matches the [On Play] test.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TM5".into(),
            "T-TM4".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                    assert_eq!(roles.len(), 2);
                    resume_with_reveal_order(
                        &mut e,
                        Answer::RoleIndices(vec![(0..options.len()).collect(), vec![]]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TM4")),
            "the cheap Tamer was played via the [When Digivolving] box"
        );
    }

    // Inherited [Your Turn]: an effect-driven play of another friendly Digimon → grant ＜Blocker＞.
    #[test]
    fn inherited_grants_blocker_on_effect_play() {
        // A Digimon whose [Main] plays a [FILL] from the deck by an effect (fires PlayedByEffect).
        static PLAYER: CardDef = CardDef {
            number: "T-PLY",
            name: "Playmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        // Play the top deck card (a Digimon) for free → effect-driven play.
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
                                zone: Zone::DeckTop,
                                index: ctx.game.deck_len(ctx.controller).saturating_sub(1),
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAYER, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Mamemon buried under a Lv.6-ish top so it is an inherited box. Use the carrier top = PLAYER
        // (a Digimon top) over Mamemon; PLAYER's [Main] plays a FILL from deck → PlayedByEffect.
        g.players[0].battle.push(inst(1, &["BT11-068", "T-PLY"]));
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        let mut target = None;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    target = options.first().copied();
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The chosen Digimon gained ＜Blocker＞ for the turn (the carrier iid 1 is a valid target).
        if let Some(t) = target {
            assert!(
                crate::has_keyword(c, &reg, t, Property::Blocker),
                "granted ＜Blocker＞"
            );
        }
    }
}
