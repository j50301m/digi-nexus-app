//! BT24-042 Goblimon（ゴブリモン） — Digimon / Green·Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Demon]/[Titan]/[TS].
//! Digivolve: Green·Purple Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Tsunomon]/Lv.2 w/[TS] trait: Cost 0
//!   ("[Tsunomon]" = a bare-bracket EXACT name line; the OR = two lines).
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Demon] or
//!     [Titan] trait, reduce the digivolution cost by 1.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait
//!     Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the
//!     digivolution cost reduced by 1.
//! [Security] (none)
//! Q&A: Q5630 — the [Your Turn] reduction does NOT trigger for a digivolve in the BREEDING area.
//!   Q5631 — the official answer text is empty in the scrape (data-quality note).
//!
//! - the inherited box (shared verbatim with BT24-045 Ogremon — the body is `pub` here, the
//!   BT16-072/073 "owned here, reused by" pattern): a `When::HandTrashedByEffect` +
//!   `ActiveAt::Inherited` field reactor gated `[Your Turn]` + host-has-[Demon]/[Titan]; the
//!   candidates are trash [Titamon]-named or [Titan]-trait Digimon cards whose printed digivolve
//!   line accepts the HOST's top (`ctx.digivolve_line_cost`, requirements ENFORCED), paid at that
//!   line cost - 1 (floored 0) via `Op::EffectDigivolveFromTrash` (the BT22-102 idiom).
//! - the `[Your Turn]` cost reducer is the DECLARATIVE `digivolve_cost_mods` (ST10-04) rather than
//!   an imperative `When::WouldDigivolve` responder: widened that Σ from the standard §8-1
//!   line pricing to all eleven paid digivolve paths, which was the only thing the responder form
//!   still bought. Migrating gains the drag preview (the quote now shows the discounted line) and
//!   drops the hand-written gates: "this Digimon" is implicit because the Σ is scanned per
//!   digivolve SOURCE, `[Your Turn]` is `TurnScope::YourTurn`, and the §3-4-7-3 breeding exclusion
//!   plus the §1-3-9 floor live inside the shared pricing answer.
//!   This card is the second Q5586 case and the reason the widening had to come first: its own
//!   inherited box digivolves via `Op::EffectDigivolveFromTrash`, one of the paths the declarative Σ
//!   could not reach — migrating earlier would have charged that line full price.

use crate::cards::prelude::*;

/// The inherited `[Your Turn][Once Per Turn]` box "when your hand is trashed from, this
/// [Demon]/[Titan] Digimon may digivolve into [Titamon]/[Titan] in the trash, cost -1" is IDENTICAL
/// on BT24-009/013/021/026/042/045 — owned once in BT24-009 (the M3 `EffectDigivolveFromTrash`
/// body) and reused here (the BT16-072/073 "owned there, reused here" pattern; no duplicate body).
use crate::cards::card_bt24_009::titan_hand_trashed_digivolve;

pub static CARD: CardDef = CardDef {
    number: "BT24-042",
    name: "ゴブリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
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
        // [Special Digivolution Condition] "[Tsunomon]" = a bare-bracket EXACT name line …
        DigivolveReq {
            cost: 0,
            name_exact: Some("ツノモン"),
            ..DigivolveReq::EMPTY
        },
        // … OR Lv.2 w/[TS] trait, both cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the digivolution cost reduced by 1.",
            "【自分のターン】[ターンに1回]自分の手札が破棄されたとき、特徴に「鬼人型」/「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴に「タイタン族」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方回合】［每回合1次］我方手牌被廢除時，擁有「鬼人型」/「泰坦族」特徵的此數碼寶貝可以耗費進化消耗值-1進化成廢卡區的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方的手牌被丢弃时，可以将拥有“鬼人型”/“泰坦族”特征的此数码宝贝以需支付的进化费用-1进化成废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| titan_hand_trashed_digivolve(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |d| {
            d.printed_card_type() == CardType::Digimon
                && (crate::card_query::catalog::bt24_042::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt24_042::TRAIT_EXACT_2.matches(&d))
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Demon]-trait Lv.4 that digivolves from a green Lv.3 for 3.
    static DEMON4: CardDef = CardDef {
        number: "T-D4",
        name: "Demon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEMON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A traitless Lv.4 with the same line — the reduction must NOT apply to it.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Titan] Lv.5 target for the inherited trash-digivolve (accepts the green Lv.4 host for 3).
    static TITAN4: CardDef = CardDef {
        number: "T-T4",
        name: "Titan5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A hand-trash driver: [Main] trash 1 chosen card from your own hand.
    fn trash_one(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let indices = ctx.pick_cards(p, CardZone::Hand, 1, 1)?;
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand { player: p, indices },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trasher",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_one(ctx),
        })],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ツノモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(2) && r.cost == 0)
        );
    }

    // [Your Turn]: a battle-area digivolve into a [Demon] card costs 3 - 1 = 2.
    #[test]
    fn battle_digivolve_into_demon_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-042"]));
        g.players[0].hand = vec!["T-D4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-D4")
        );
        assert_eq!(c.memory, 5 - 2, "cost 3 reduced by 1 → 2 paid");
    }

    // The reduction is target-gated: a traitless card pays the full cost.
    #[test]
    fn digivolve_into_plain_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-042"]));
        g.players[0].hand = vec!["T-P4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory,
            5 - 3,
            "no [Demon]/[Titan] → full cost 3"
        );
    }

    // Q5630 regression: a BREEDING-area Goblimon digivolving into a [Demon] card pays the FULL
    // cost — the [Your Turn] box does not trigger in the breeding area.
    #[test]
    fn q5630_breeding_digivolve_gets_no_discount() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(1, &["BT24-042"]));
        g.players[0].hand = vec!["T-D4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .breeding
                .first()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-D4"),
            "the breeding digivolve itself is legal (§3-4-6)"
        );
        assert_eq!(
            c.memory,
            5 - 3,
            "Q5630: no -1 in the breeding area — full cost 3"
        );
    }

    // Inherited: an own effect trashes a hand card → the [Demon]-trait host (with Goblimon
    // buried) may digivolve into the trash [Titan] card at cost 3 - 1 = 2.
    #[test]
    fn inherited_hand_trash_digivolves_host_from_trash() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &TITAN4, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Host: Demon4mon (a [Demon] Digimon) with Goblimon as its digivolution card.
        g.players[0].battle.push(inst(1, &["BT24-042", "T-D4"]));
        g.players[0].hand = vec!["T-TRASH".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-T4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-T4"),
            "the host digivolved into the trash [Titan] card"
        );
        assert_eq!(c.memory, 6 - 2, "line cost 3 reduced by 1 → 2 paid");
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-T4"),
            "the target left the trash"
        );
    }

    // The inherited box is host-gated: a host WITHOUT [Demon]/[Titan] never offers the gate.
    #[test]
    fn inherited_requires_demon_or_titan_host() {
        let reg = Registry::new(vec![&CARD, &TITAN4, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Host: a traitless filler top with Goblimon buried.
        g.players[0].battle.push(inst(1, &["BT24-042", "T-FILL"]));
        g.players[0].hand = vec!["T-TRASH".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-T4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("no [Demon]/[Titan] host → no digivolve gate")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let host = &e.committed().players[0].battle[0];
        assert_eq!(host.stack_top().map(String::as_str), Some("T-FILL"));
    }
}
