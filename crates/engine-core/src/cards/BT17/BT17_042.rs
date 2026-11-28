//! BT17-042 Argomon（アルゴモン） — Digimon / Green·Purple / Lv.3 / DP 2000 / play 3 / digivolve Green·Purple 1
//!   from Lv.2 / Rookie / Virus / [Mutant].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 [Argomon]: Cost 0
//!         [On Play] Reveal the top 3 cards of your deck. Add 1 [Argomon] and 1 [Rhythm] among them
//!           to the hand. Return the rest to the bottom of the deck.
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//! Q&A:
//!   Q2795 — even if the 3 revealed cards include only ONE of the two categories (just an [Argomon]
//!     OR just a [Rhythm]), you still add that 1 card.
//!   Q2796 — if BOTH an [Argomon] and a [Rhythm] are revealed, you MUST add as many as possible
//!     (each slot is mandatory once a candidate is present — not a "you may decline one").
//!
//! - effect[0] `[On Play]` (BT17-020 two-distinct-grouped-pick idiom): reveal top 3; slot 1 = 1
//!   [Argomon] (a Digimon whose name contains "Argomon", mandatory if present — Q2796), slot 2 = 1
//!   [Rhythm] (a DIFFERENT revealed card named [Rhythm], mandatory if present). Each slot is its own
//!   grouped pick so Q2795/Q2796 fall out (add as many as possible). Rest → deck BOTTOM.
//!
//! References: Q2965.

use crate::card_query::catalog::bt17_042 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_042::GROUP_ARGOMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_042::GROUP_RHYTHM;

use crate::decision::prompt::catalog::bt17_042::ADD_ARGOMON;
use crate::decision::prompt::catalog::bt17_042::ADD_RHYTHM;

/// "[Argomon]" — a card whose name contains "Argomon" (alias-aware, §A7).
fn argomon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_ARGOMON)
}
/// "[Rhythm]" — a card named [Rhythm] (alias-aware, §A7).
fn rhythm(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_2)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe.
            // ONE window: slot 1 an [Argomon], slot 2 a [Rhythm] — each mandatory when present
            // (Q2795/Q2796); "a DIFFERENT revealed card" is the window's unconditional cross-role exclusion.
            let argomon_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, argomon);
            let rhythm_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, rhythm);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_ARGOMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ARGOMON.clone()),
                            eligible: argomon_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_RHYTHM.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RHYTHM.clone()),
                            eligible: rhythm_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// inherited `[On Deletion]`: gain 1 memory.
fn on_deletion_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-042",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] [Digivolve] Lv.2 [Argomon]: Cost 0
        DigivolveReq {
            level: Some(2),
            cost: 0,
            name_exact: Some("アルゴモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Argomon] and 1 [Rhythm] among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「アルゴモン」と「リズム」1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中「阿爾戈獸」和「莉茲姆」各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中的1张“阿耳戈兽”和1张“莉兹姆”加入手牌。剩余的卡牌放回到卡组最下方。",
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
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARGO_LV2: CardDef = CardDef {
        number: "T-ARG2",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RHYTHM_T: CardDef = CardDef {
        number: "T-RHY",
        name: "リズム",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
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

    fn drive_grouped(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [On Play]: reveal Argomon + Rhythm + Plain → add both; the Plain returns to bottom (Q2796).
    #[test]
    fn on_play_adds_argomon_and_rhythm() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV2, &RHYTHM_T, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-042".into()];
        // top→bottom: top = last element. offsets 0/1/2 = ARGO2 / RHYTHM / PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-RHY".into(), "T-ARG2".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ARG2"),
            "[Argomon] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RHY"),
            "[Rhythm] added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    // Q2795: only an [Argomon] revealed → add just that 1 card.
    #[test]
    fn on_play_adds_only_argomon_when_no_rhythm() {
        let reg = Registry::new(vec![&CARD, &ARGO_LV2, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-042".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-ARG2".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ARG2"),
            "[Argomon] added (Q2795)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RHY"),
            "no [Rhythm] to add"
        );
    }

    // inherited [On Deletion]: a buried Argomon's controller gains 1 memory when its stack is deleted
    // in battle. A stronger opponent attacks the (suspended) carrier and deletes it → +1 memory to p0.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks and deletes p0's carrier (Argomon buried → inherited box live)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        let mut carrier = inst(1, &["BT17-042", "T-CAR"]);
        carrier.suspended = true; // a legal attack target
        g.players[0].battle.push(carrier);
        g.players[1].battle.push(inst(2, &["T-ATK"]));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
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
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier (Argomon stack) was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before + 1,
            "[On Deletion] gained 1 memory"
        );
    }
}
