//! BT20-061 Impmon（インプモン） — Digimon / Purple·Red / Lv.3 / DP 1000 / play 3 /
//!   digivolve Purple,Red 1 from Lv.2 / Rookie / Virus / [Evil]/[LIBERATOR].
//! [Special Digivolution Condition]
//!   [Digivolve] [Yaamon]: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Evil], [Dark Dragon] or
//!     [Evil Dragon] trait and 1 [Yuuki] among them to the hand. Return the rest to the bottom of the
//!     deck.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: (none) — the per-group add follows the established reveal-add-two convention (BT15-055): each
//!   group is independent (one kind missing → still add the other; both present → add as many as
//!   possible, no decline-to-keep-the-return).

use crate::card_query::catalog::bt20_061 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_061::GROUP_EVIL_DARK_DRAGON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_061::GROUP_YUUKI;

use crate::decision::prompt::catalog::bt20_061::ADD_PICK;

/// "a card with the [Evil], [Dark Dragon] or [Evil Dragon] trait" (any card type).
fn evil_or_dark_dragon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt20_061::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt20_061::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt20_061::TRAIT_EXACT_3.matches(&d)
}

/// "1 [Yuuki]" — a card named Yuuki (the [Yuuki] Tamer; name-contains, alias-aware §A7).
fn is_yuuki(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let trait_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, evil_or_dark_dragon);
            let yuuki_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, is_yuuki);
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_EVIL_DARK_DRAGON.clone()),
                    eligible: trait_offsets,
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_YUUKI.clone()),
                    eligible: yuuki_offsets,
                    min: 1,
                    max: 1,
                },
            ];
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?;
            Ok(Outcome::Sequence(vec![
                Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: to_hand_offsets,
                },
                Op::ReturnRevealed {
                    batch,
                    to_top_offsets: Vec::new(),
                },
            ]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-061",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Purple, Red]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Yaamon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ヤーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Evil], [Dark Dragon] or [Evil Dragon] trait and 1 [Yuuki] among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つカード1枚と「ユウキ」1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵的卡片和1張「優希」加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的卡牌和1张“优希”加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EVIL: CardDef = CardDef {
        number: "T-EVIL",
        name: "Evilmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::EVIL],
        ..CardDef::EMPTY
    };
    static YUUKI: CardDef = CardDef {
        number: "T-YUUKI",
        name: "ユウキ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YAAMON: CardDef = CardDef {
        number: "T-YAA",
        name: "ヤーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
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

    // [On Play]: reveal 3 (Evil + Yuuki + filler) → add the Evil card and the Yuuki, filler to bottom.
    #[test]
    fn on_play_adds_evil_and_yuuki() {
        let reg = Registry::new(vec![&CARD, &EVIL, &YUUKI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-061".into()];
        // top 3 (offset 0..2): EVIL, YUUKI, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-YUUKI".into(), "T-EVIL".into()];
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
                DecisionKind::ChooseGrouped { .. } => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert!(e.game().players[0].hand.is_empty());
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-EVIL".to_string()),
            "added the Evil card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YUUKI".to_string()),
            "added the Yuuki Tamer"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the filler returned to the deck"
        );
    }

    // Only the Yuuki is revealed → add it; the trait group is empty (auto 0).
    #[test]
    fn on_play_adds_only_available_kind() {
        let reg = Registry::new(vec![&CARD, &YUUKI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-061".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-YUUKI".into()];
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
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YUUKI".to_string()),
            "added the only available Yuuki"
        );
    }

    #[test]
    fn special_yaamon_line_is_cost_0() {
        let _reg = Registry::new(vec![&CARD, &YAAMON]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("ヤーモン") && d.cost == 0),
            "the [Yaamon] special line is cost 0"
        );
    }

    // inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_grants_2000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-061", "T-CAR"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 2000,
            "+2000 on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
