//! BT15-055 Hagurumon（ハグルモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / digivolve Black 0 from Lv.2 /
//!   Rookie / Virus / [Machine].
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Machine] or [Cyborg] trait
//!     and 1 black Tamer card among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! [Security] (none)
//! Q&A: Q2539 — if only ONE of the two target kinds is revealed, you may still add it (the add is
//!   per-group, each independent). Q2540 — if BOTH kinds are present you MUST add as many as possible
//!   (you can't decline one to keep the deck-bottom return) → each group's min == its eligible count
//!   (mandatory-as-possible).

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_055::GROUP_MACHINE_CYBORG;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_055::GROUP_BLACK_TAMER;

use crate::decision::prompt::catalog::bt15_055::ADD_PICK;

/// "a card with the [Machine] or [Cyborg] trait" (any card type, Q2539).
fn machine_or_cyborg(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt15_055::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt15_055::TRAIT_EXACT_2.matches(&d)
}

/// "a black Tamer card".
fn black_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.printed_colors().contains(&Color::Black)
}
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` so the index is safe.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Two disjoint groups; "add as many as possible" (Q2540) → min == max == 1 (capped to eligible).
            let mc_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, machine_or_cyborg);
            let tamer_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, black_tamer);
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_MACHINE_CYBORG.clone()),
                    eligible: mc_offsets,
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_BLACK_TAMER.clone()),
                    eligible: tamer_offsets,
                    min: 1,
                    max: 1,
                },
            ];
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-055",
    name: "ハグルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Machine] or [Cyborg] trait and 1 black Tamer card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「マシーン型」/「サイボーグ型」を持つカードと黒のテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「機械型」/「生化型」特徵的卡片和黑色馴獸師卡各1張加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“机械型”/“改造型”特征的卡牌和1张黑色驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACHINE: CardDef = CardDef {
        number: "T-MCH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static BTAMER: CardDef = CardDef {
        number: "T-BTM",
        name: "Blackmaster",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 (Machine + black Tamer + filler) → add the Machine and the Tamer, the
    // filler returns to the deck bottom.
    #[test]
    fn on_play_adds_machine_and_black_tamer() {
        let reg = Registry::new(vec![&CARD, &MACHINE, &BTAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-055".into()];
        // top 3 (offset 0..2): MACHINE, BTAMER, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-BTM".into(), "T-MCH".into()];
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
                // offsets 0 (Machine) and 1 (Tamer).
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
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
                .any(|card| card.number() == &"T-MCH".to_string()),
            "added the Machine card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BTM".to_string()),
            "added the black Tamer"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the filler returned to the deck"
        );
    }

    // Q2539: only the Machine is revealed → add it; the black-Tamer group is empty (auto 0).
    #[test]
    fn on_play_adds_only_available_kind() {
        let reg = Registry::new(vec![&CARD, &MACHINE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-055".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-MCH".into()];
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Machine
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
                .any(|card| card.number() == &"T-MCH".to_string()),
            "added the only available Machine card"
        );
    }

    // inherited ＜Reboot＞: a buried Hagurumon grants ＜Reboot＞ to its carrier.
    #[test]
    fn inherited_grants_reboot() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-055", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "carrier gains inherited ＜Reboot＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
