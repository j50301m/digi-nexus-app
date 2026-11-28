//! BT7-070 Wendigomon（ウェンディモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beastkin], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [When Digivolving] You may reveal the top 5 cards of your deck. Trash all Tamer cards
//!         among them. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When you play a Tamer, ＜Draw 1＞. (Draw 1 card from your
//!            deck.)
//! Security: (none)
//!
//! Whole-card ownership: two boxes.
//!
//! - `[When Digivolving]` (M9 the owned reveal batch): "you may reveal" → a labeled yes/no gate
//!   first (Q1624 — optional). Once revealed, trashing ALL Tamer cards among them is MANDATORY
//!   (Q1625, deterministic — no player pick), and the rest go to the deck bottom. The `run` computes
//!   which revealed offsets are Tamers; the op trashes those and bottoms the rest. Skipped (no
//!   reveal) when the deck is empty.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_070::REVEAL_GATE;

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing); // nothing to reveal
    }
    // "You may reveal …" — a labeled yes/no gate (Q1624 optional).
    if !ctx.activation_gate(&REVEAL_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // Determine which of the top 5 are Tamer cards (deterministic — "trash ALL Tamers", Q1625).
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let trash_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, |d| d.card_type() == CardType::Tamer);
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Trash(trash_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_on_your_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "YOU play a Tamer"
        }
        true
    })
}

fn inherited_on_your_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-070",
    name: "ウェンディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may reveal the top 5 cards of your deck. Trash all Tamer cards among them. Place the remaining cards at the bottom of your deck in any order.",
                "【進化時】自分のデッキの上から5枚オープンできる。その中のテイマーカード全てを破棄する。残ったカードは好きな順番でデッキの下に戻す。",
                "【進化時】從我方卡組最上面可翻開5張卡片。將其中的馴獸師卡全數廢除。其餘卡片依任意順序放回卡組下面。",
                "【进化时】可以翻开我方卡组最上方的5张卡牌。丢弃其中所有的驯兽师卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】［ターンに1回］自分のテイマーが登場したとき、≪1ドロー≫(自分のデッキからカードを1枚引く)。",
                "【我方回合】［每回合1次］我方馴獸師登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当我方的驯兽师登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    inherited_on_your_tamer_played_trigger,
                )),
                run: |ctx| inherited_on_your_tamer_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: opt in → reveal 5, trash all Tamers among them, rest to the deck bottom.
    #[test]
    fn when_digivolving_trashes_revealed_tamers() {
        let reg = Registry::new(vec![&CARD, &BASE, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-BASE"])); // Lv.3 purple source
        g.players[0].hand = vec!["BT7-070".into()];
        // The §8-1-3 digivolve draw takes the deck TOP first; put a filler on top for it, then the
        // 5 reveal targets below: offsets after the draw = TAMER, FILLER, TAMER, FILLER, FILLER.
        // deck (bottom→top): [F, F, TAMER, F, TAMER, <draw filler>] — `Vec` tail = top.
        g.players[0].deck = vec![
            "T-F".into(), // ends at bottom
            "T-F".into(),
            "T-TMR".into(),
            "T-F".into(),
            "T-TMR".into(),
            "T-F".into(), // §8-1-3 draw consumes this top card first
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // yes: reveal + (the digivolve mode etc.)
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Both revealed Tamers trashed; the digivolve draw took 1 filler to hand, leaving fillers
        // in the deck (returned to the bottom).
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-TMR").count(),
            2,
            "both Tamers trashed"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-TMR".to_string()),
            "no Tamer left in deck"
        );
    }

    // [When Digivolving]: declining the "you may reveal" gate does nothing.
    #[test]
    fn when_digivolving_decline_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT7-070".into()];
        g.players[0].deck = vec!["T-TMR".into(), "T-TMR".into()]; // 1 drawn, the rest revealable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the reveal
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Declined → nothing trashed (the §8-1-3 draw took 1 Tamer to hand, the other stays in deck).
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-TMR")
                .count(),
            0
        );
    }

    // Inherited [Your Turn][Once Per Turn]: playing a Tamer ＜Draw 1＞.
    #[test]
    fn inherited_draws_on_your_tamer_play() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        // Filler over Wendigomon — its inherited box is live.
        g.players[0].battle.push(stack_of(1, &["BT7-070", "T-F"]));
        g.players[0].hand = vec!["T-TMR".into()];
        g.players[0].deck = vec!["T-F".into()]; // ＜Draw 1＞ source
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
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-F"),
            "drew 1 from the inherited box"
        );
    }
}
