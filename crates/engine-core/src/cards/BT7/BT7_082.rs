//! BT7-082 Sistermon Blanc (Awakened)（シスタモン ブラン（覚醒）） — White Digimon, Lv.3, DP 5000, play cost 5, Rookie, [Puppet],
//! Vaccine.
//! Digivolve: White Lv.3: Cost 2.
//! Effect: [On Play] You may place 1 [Sistermon Blanc] from your hand or trash at the bottom of this
//!         Digimon's digivolution cards to ＜Recovery +1 (Deck)＞. (Place the top card of your deck on
//!         top of your security stack.)
//!         [On Deletion] Return 1 card with [Jesmon], [Huckmon], or [Sistermon] in its name other
//!         than [Sistermon Blanc (Awakened)] from your trash to your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: a you-may §15-7 cost "place 1 [Sistermon Blanc] from hand OR trash at the
//!   BOTTOM of THIS Digimon's digivolution cards" → then ＜Recovery +1 (Deck)＞ (`Op::ToSecurityFromDeck
//!   {n:1}`). Q1646: the placeable card is EXACTLY [Sistermon Blanc] — NOT [Sistermon Blanc
//!   (Awakened)] (name-exact via `name_is`, which `name_contains` would wrongly admit). A labeled gate
//!   FIRST (offered only when ≥1 such card exists in hand+trash), then the source pick; the placement
//!   uses `Op::PlaceHandCardUnderAsDigivolution {bottom:true}` (hand) or `Op::PlaceTrashCardsUnder
//!   {below_top:false}` (trash). Recovery runs only if the placement cost was paid (§15-7-2).
//! - effect[1] `[On Deletion]`: a MANDATORY return of 1 [Jesmon]/[Huckmon]/[Sistermon]-name card
//!   OTHER THAN [Sistermon Blanc (Awakened)] from the trash to the hand (Q1647: BaoHuckmon /
//!   SaviorHuckmon / Sistermon Ciel (Awakened) all qualify). Forced when exactly one matches; skipped
//!   if none. `name: "シスタモン ブラン（覚醒）"` so `name_is` excludes this card itself.

use crate::card_query::catalog::bt7_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_082::PLACE_GATE;
use crate::decision::prompt::catalog::bt7_082::PLACE_PICK;
use crate::decision::prompt::catalog::bt7_082::RETURN_PICK;

/// EXACTLY [Sistermon Blanc] (Q1646 — NOT [Sistermon Blanc (Awakened)]; name-exact via `name_is`).
fn sistermon_blanc_exact(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// A card with [Jesmon]/[Huckmon]/[Sistermon] in its name OTHER THAN [Sistermon Blanc (Awakened)].
fn jhs_name_not_self(d: LiveCard<'_>) -> bool {
    (query::NAME_CONTAINS_JESMON.matches(&d)
        || query::NAME_CONTAINS_HUCKMON.matches(&d)
        || query::PRINTED_2.matches(&d))
        && !query::NAME_EXACT_3.matches(&d)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: sistermon_blanc_exact,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        {
            // ＜Recovery +1 (Deck)＞
            Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                player: p,
                n: 1,
            }]))
        }
    }),
});

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Mandatory return of 1 matching trash card (forced when exactly one; skipped if none).
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(jhs_name_not_self))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&idx) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-082",
    name: "シスタモン ブラン（覚醒）",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::White],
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
    traits: &[crate::TypeTrait::PUPPET],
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
                "[On Play] You may place 1 [Sistermon Blanc] from your hand or trash at the bottom of this Digimon's digivolution cards to ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【登場時】自分の手札かトラッシュから、「シスタモン ブラン」1枚をこのデジモンの進化元の1番下に置くことで、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【登場時】從我方的手牌或廢卡區中，將1張「修女獸 白」放置在此數碼寶貝的進化元最下面，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【登场时】可从我方的手牌或废弃区中，将1张“修女兽白”置于此数码宝贝的进化源最下方，并《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return 1 card with [Jesmon], [Huckmon], or [Sistermon] in its name other than [Sistermon Blanc (Awakened)] from your trash to your hand.",
                "【消滅時】自分のトラッシュから、「シスタモン ブラン（覚醒）」以外の名称に「ジエスモン」か「ハックモン」か「シスタモン」を含むカード1枚を手札に戻す。",
                "【消滅時】從我方廢卡區中，將「修女獸 白（覺醒）」以外的1張名稱包含「傑斯獸」或「哈克獸」或「修女獸」的卡片放回手牌。",
                "【消灭时】从我方的废弃区中，将1张“修女兽白（觉醒）”以外名称中包含“杰斯兽”或“哈克兽”或“修女兽”的卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLANC: CardDef = CardDef {
        number: "T-BLANC",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A [Huckmon]-name card for the [On Deletion] return (Q1647-style).
    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "バオハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // [On Play]: place a [Sistermon Blanc] from hand under this Digimon → ＜Recovery +1 (Deck)＞ (deck
    // top → security top).
    #[test]
    fn on_play_places_blanc_and_recovers() {
        let reg = Registry::new(vec![&CARD, &BLANC, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT7-082".into(), "T-BLANC".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // the card ＜Recovery＞ pushes to security
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the placement
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Blanc
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top() == Some(&"BT7-082".to_string()))
            .expect("host");
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-BLANC".to_string()),
            "[Sistermon Blanc] placed at the BOTTOM of the digivolution cards"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
        assert_eq!(
            c.players[0]
                .security
                .last()
                .map(|s| s.card.number().clone()),
            Some("T-FILL".to_string())
        );
    }

    // [On Deletion]: return a [Huckmon]-name card from the trash to the hand (mandatory).
    #[test]
    fn on_deletion_returns_jhs_name_card() {
        let reg = Registry::new(vec![&CARD, &HUCK, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-082"]));
        g.players[0].battle.push(on_field(2, &["T-SDEL"])); // the [Main] that deletes this card
        g.players[0].trash = vec!["T-HUCK".into()]; // the card to return
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete Sistermon Blanc (Awakened)
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HUCK".to_string()),
            "BaoHuckmon returned to hand"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-HUCK".to_string()),
            "left the trash"
        );
    }

    // A [Main] Digimon whose effect deletes this card (to fire [On Deletion]).
    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdelmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let cands = ctx.all_digimons(crate::FilterData::your_digimon().matches_name(
                        const { &crate::NameRef::test_contains("シスタモン ブラン") },
                    ));
                    match cands.first() {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: iid.clone(),
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
}
