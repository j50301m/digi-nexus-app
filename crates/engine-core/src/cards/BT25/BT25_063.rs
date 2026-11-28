//! BT25-063 Commandramon（コマンドラモン） — Digimon / Black·Purple / Lv.3 / DP 2000 / play 3 / Rookie / Virus /
//!   [Cyborg]/[D-Brigade]/[ACCEL].
//! Digivolve: Black·Purple Lv.2: Cost 1 (§4-24 dual colour = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Missimon]/Lv.2 w/[ACCEL] trait: Cost 0
//!   (a name/trait OR = TWO alternative lines).
//! [Effect]
//!   [When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Chaosmon] in
//!     its name or the [D-Brigade] or [ACCEL] trait among them to the hand. Return the rest to
//!     the top or bottom of the deck.
//! [Inherited Effect]
//!   [All Turns] This Digimon gets +1000 DP.
//! (ja) 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の名称に「カオスモン」を
//!   含むか特徴「D-ブリガード」/「アクセル」を持つカード1枚を手札に加える。残りはデッキの上か
//!   下だけに戻す。[進化元効果]【お互いのターン】このデジモンをDP+1000。
//! Security: (none) · Q&A: none published.

use crate::card_query::catalog::bt25_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_063::ADD_PICK;
use crate::decision::prompt::catalog::bt25_063::MODE_BOTTOM_DECK;
use crate::decision::prompt::catalog::bt25_063::MODE_TOP_DECK;
use crate::decision::prompt::catalog::bt25_063::REST_MODE;

/// Whether a revealed card matches the tutor filter: name contains "Chaosmon" (§A7 alias-aware)
/// or has the [D-Brigade] / [ACCEL] trait.
fn tutor_match(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_CONTAINS_1)
        || r.matches_trait(&query::TRAIT_EXACT_D_BRIGADE)
        || r.matches_trait(&query::TRAIT_EXACT_ACCEL)
}

/// effect[0]/[1] shared body: reveal 3, add 1 matching card to the hand, rest to one deck end.
fn reveal_and_tutor(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let revealed = ctx.revealed(&batch.clone());
            let taken = pick_one_revealed_where(ctx, &revealed, tutor_match, &ADD_PICK)?;
            let to_hand_offsets: Vec<DeckOffset> = taken.into_iter().collect();
            // "Return the rest to the top or bottom of the deck" — one end for ALL leftovers (JA
            // 「上か下だけ」); the mode pick is skipped when nothing is left over.
            let rest = revealed.len().saturating_sub(to_hand_offsets.len());
            let to_deck_top = rest > 0
                && ctx.with_revealed(
                    &revealed,
                    ctx.pick_mode_prompt(&[&MODE_TOP_DECK, &MODE_BOTTOM_DECK], &REST_MODE),
                )? == 0;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: if to_deck_top {
                    RevealRemainder::DeckTop
                } else {
                    RevealRemainder::DeckBottom
                },
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-063",
    name: "コマンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            cost: 0,
            name_exact: Some("ミサイモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::ACCEL,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play]",
            "【移動時】【登場時】",
            "【移動時】【登場時】",
            "【移动时】【登场时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Chaosmon] in its name or the [D-Brigade] or [ACCEL] trait among them to the hand. Return the rest to the top or bottom of the deck.",
            "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の名称に「カオスモン」を含むか特徴「D-ブリガード」/「アクセル」を持つカード1枚を手札に加える。残りはデッキの上か下だけに戻す。",
            "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「混沌獸」或擁有「D-旅團」/「加速器」特徵的卡片加入手牌。其餘卡片只放回卡組上面或下面。",
            "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“混沌兽”或拥有“D-旅团”/“ACCEL”特征的卡牌加入手牌。剩余的卡牌仅放回到卡组最上方或最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_and_tutor(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_and_tutor(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BRIGADE: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static CHAOS: CardDef = CardDef {
        number: "T-CHAOS",
        name: "カオスモンValdur",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BRIGADE, &CHAOS, &PLAIN, &FILL])
    }

    #[test]
    fn empty_reveal_closes_its_batch_and_releases_later_batches() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec![CARD.number.into(), CARD.number.into()];
        let mut e = Engine::new(g, &reg);
        for expected_base in [1, 2] {
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle
            );
            let saved = serde_json::to_value(e.committed()).unwrap();
            assert_eq!(saved["owned_reveals"], serde_json::json!([]));
            assert_eq!(saved["owned_reveal_base"], expected_base);
        }
        assert_eq!(e.committed().players[0].battle.len(), 2);
    }

    // [On Play]: both the name-contains "Chaosmon" card and the [D-Brigade] card are candidates;
    // the rest go to the deck BOTTOM on mode 1.
    #[test]
    fn on_play_adds_a_match_and_rests_to_bottom() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-063".into()];
        // Deck Vec tail = top: top→down is [T-BRIG, T-CHAOS, T-PLN], with T-FILL beneath.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-PLN".into(),
            "T-CHAOS".into(),
            "T-BRIG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-BRIG".to_string(), "T-CHAOS".to_string()],
                        "the trait match AND the name-contains match are offered"
                    );
                    e.answer_choice(Answer::Indices(vec![1])) // take the Chaosmon-named card
                }
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(labels.len(), 2);
                    e.answer_choice(Answer::Number(1)) // bottom
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CHAOS".to_string()),
            "the picked card went to the hand"
        );
        assert_eq!(
            c.players[0].deck.last().map(|card| card.as_str()),
            Some("T-FILL"),
            "the untouched 4th card is now the deck top"
        );
        assert_eq!(c.players[0].deck.len(), 3, "2 rested + 1 untouched");
        assert!(
            c.players[0]
                .deck
                .iter()
                .take(2)
                .all(|x| x == "T-BRIG" || x == "T-PLN"),
            "the rest went to the deck BOTTOM"
        );
    }

    // [When Moving] (effect index 0): the §6-4 breeding→battle promotion runs the same body.
    #[test]
    fn when_moving_adds_a_match_and_rests_to_bottom() {
        let reg = registry();
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].breeding.push(inst(7, &["BT25-063"]));
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-PLN".into(),
            "T-CHAOS".into(),
            "T-BRIG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            // §6-4 choice with an empty egg deck is [nothing, move]; then the add pick + mode.
            &[
                Answer::Number(1),
                Answer::Indices(vec![1]),
                Answer::Number(1),
                Answer::Indices(vec![0, 1]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7) && c.players[0].breeding.is_empty(),
            "the breeding Digimon moved to the battle area"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CHAOS".to_string()),
            "the picked card went to the hand"
        );
    }

    // Mode 0 returns the rest to the deck TOP (the untouched 4th card stays beneath them).
    #[test]
    fn rest_can_go_to_the_deck_top() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-063".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-PLN".into(),
            "T-PLN".into(),
            "T-BRIG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // The lone match (T-BRIG) is a forced pick — only the mode pauses here if so.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // top
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BRIG".to_string())
        );
        assert_eq!(c.players[0].deck.len(), 3);
        assert!(
            c.players[0].deck.iter().rev().take(2).all(|x| x == "T-PLN"),
            "the rest sit on the deck TOP"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the untouched card stays at the bottom"
        );
    }

    // No match among the 3: nothing is added, only the top/bottom mode is asked.
    #[test]
    fn no_match_still_rests_the_reveal() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-063".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 4 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "nothing matched — nothing added"
        );
        assert_eq!(c.players[0].deck.len(), 3, "all 3 returned to the deck");
    }

    // The inherited [All Turns] +1000 DP feeds the stack it sits under.
    #[test]
    fn inherited_grants_1000_dp() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-063", "T-BRIG"]));
        let e = Engine::new(g, &reg);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            4000 + 1000,
            "the inherited box adds +1000 to the host's DP"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::Always, 1000);
    }
}
