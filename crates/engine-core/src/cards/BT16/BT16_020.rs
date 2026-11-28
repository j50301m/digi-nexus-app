//! BT16-020 GaoGamon（ガオガモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 /
//!   digivolve Blue 3 from Lv.3 (cost 2) / Champion / Data / [Beast]/[Night Claw].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Night Claw]/[Light Fang] trait: Cost 2
//!   [When Digivolving] Both players draw 1 card from their decks. Then, if your opponent has 8 or more
//!     cards in their hand or this Digimon has 3 or more digivolution cards, gain 1 memory.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//!
//! Q&A references: Q2344.

use crate::cards::prelude::*;

/// THIS Digimon's current digivolution-card count after the draw step.
fn self_has_3_plus_dv(ctx: &Ctx) -> bool {
    ctx.self_iid
        .clone()
        .clone()
        .is_some_and(|me| common::digivolution_card_count(ctx.game, me) >= 3)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::Draw {
                player: 1 - ctx.controller,
                n: 1,
            },
        ],
        |ctx, _| {
            if ctx.game.hand_len(1 - ctx.controller) >= 8 || self_has_3_plus_dv(ctx) {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            } else {
                Ok(Outcome::Nothing)
            }
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-020",
    name: "ガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Night Claw] trait: Cost 2 (colour-agnostic).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Light Fang] trait: Cost 2 (colour-agnostic).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::NIGHT_CLAW],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Both players draw 1 card from their decks. Then, if your opponent has 8 or more cards in their hand or this Digimon has 3 or more digivolution cards, gain 1 memory.",
            "【進化時】お互いはデッキからカードを1枚引く。その後、相手の手札が8枚以上か、このデジモンの進化元が3枚以上なら、メモリー+1。",
            "【進化時】雙方從卡組抽取1張卡片。之後，若對方手牌8張以上、或此數碼寶貝的進化元卡3張以上，記憶體+1。",
            "【进化时】双方各从卡组上方抽取1张卡牌。此后，若对方持有8张或更多手牌，或此数码宝贝持有3张或更多进化源，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_lines_and_inherited_jamming() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.traits == ["ナイトクロウ"] && d.cost == 2),
            "the [Night Claw] special line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.traits == ["ライトファング"] && d.cost == 2),
            "the [Light Fang] special line"
        );
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-020", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞"
        );
    }

    // [When Digivolving]: both players draw; with 3+ digivolution cards on self, gain 1 memory.
    #[test]
    fn both_draw_and_memory_on_3_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &SRC3, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // A source stack with 2 under-cards; digivolving GaoGamon onto it → 3 digivolution cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "T-S3"]));
        g.players[0].hand = vec!["BT16-020".into()];
        g.players[0].deck = vec!["T-S3".into(); 3]; // own draws (digivolve draw + effect draw)
        g.players[1].deck = vec!["T-S3".into(); 3]; // opponent's draw
        let opp_hand_before = g.players[1].hand.len();
        let my_hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. }
                    if e.decision().unwrap().prompt.intent == PickIntent::DigivolveCost =>
                {
                    e.answer_choice(Answer::Number(0))
                }
                other => panic!("unexpected question {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // controller hand: -1 digivolved away, +1 §8-1-3 digivolve bonus draw, +1 the effect's
        // "both players draw 1" → net +1 vs before. Opponent only gets the effect draw (+1).
        assert_eq!(
            c.players[1].hand.len(),
            opp_hand_before + 1,
            "opponent drew 1 (the effect draw)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            my_hand_before + 1,
            "controller: §8-1-3 draw + effect draw, minus the digivolved card"
        );
        // self had 3 digivolution cards after digivolving → +1 memory (started at 5; cost 2 → 3; +1 → 4).
        assert_eq!(
            c.memory,
            5 - 2 + 1,
            "gained 1 memory from the 3+ digivolution cards condition"
        );
    }

    // [When Digivolving]: with <3 digivolution cards AND opponent <8 hand, no memory gained.
    #[test]
    fn no_memory_when_neither_condition() {
        let reg = Registry::new(vec![&CARD, &SRC3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"])); // bare source → 1 digivolution card after digivolve
        g.players[0].hand = vec!["BT16-020".into()];
        g.players[0].deck = vec!["T-S3".into(); 3];
        g.players[1].deck = vec!["T-S3".into(); 3];
        g.players[1].hand = vec![]; // opponent has 0 + draw 1 = 1 < 8
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. }
                    if e.decision().unwrap().prompt.intent == PickIntent::DigivolveCost =>
                {
                    e.answer_choice(Answer::Number(0))
                }
                other => panic!("unexpected question {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 2, "no memory gained (neither condition met)");
    }
    #[test]
    fn actual_opponent_draw_crosses_eight_only_with_a_card() {
        for available in [false, true] {
            let reg = Registry::new(vec![&CARD, &SRC3, &FILLER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[SRC3.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![FILLER.number.into(); 3];
            g.players[1].hand = vec![FILLER.number.into(); 7];
            if available {
                g.players[1].deck.push(FILLER.number.into());
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.intent,
                PickIntent::DigivolveCost
            );
            assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
            assert_eq!(
                e.committed().players[1].hand.len(),
                7 + usize::from(available)
            );
            assert_eq!(e.committed().memory, 3 + i32::from(available));
        }
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
