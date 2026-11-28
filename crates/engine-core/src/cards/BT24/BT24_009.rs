//! BT24-009 Shamanmon（シャーマモン） — Digimon / Red·Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Demon]/[Titan]/[TS].
//! Digivolve: Red·Purple Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Tsunomon]/Lv.2 w/[TS] trait: Cost 0
//!   ("[Tsunomon]" = a bare-bracket EXACT name line; the "/" OR = two lines).
//! [Effect]
//!   [On Play] By trashing 1 card with the [Demon], [Shaman] or [Titan] trait from your hand,
//!     ＜Draw 2＞.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait
//!     Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the
//!     digivolution cost reduced by 1.
//! [Security] (none)
//!
//! References: Q1871, Q5579, §15-7, §15-8-5, §8-1-2.

use crate::card_query::catalog::bt24_009 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_009::TRASH_GATE;
use crate::decision::prompt::catalog::bt24_009::TRASH_PICK;

/// The [On Play] trait filter — a [Demon], [Shaman] or [Titan] card (any card type).
fn demon_shaman_titan(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt24_009::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_009::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_009::TRAIT_EXACT_3.matches(&d)
}

// ───────────────────── shared M3 inherited digivolve body (owned here) ─────────────────────

/// Shared with BT24-013/021/026 (the gate half of the identical inherited box).
pub(crate) use crate::decision::prompt::catalog::bt24_009::TITAN_TRASH_DIGIVOLVE_GATE;
/// Shared with BT24-013/021/026 (the pick half of the identical inherited box).
pub(crate) use crate::decision::prompt::catalog::bt24_009::TITAN_TRASH_DIGIVOLVE_PICK;

/// The inherited `[Your Turn][Once Per Turn]` body, SHARED verbatim by BT24-009/013/021/026: when
/// your hand is trashed from (by one of your effects — the engine's `HandTrashedByEffect` choke),
/// this [Demon]/[Titan] host may digivolve into a trash [Titamon] / [Titan]-trait Digimon card,
/// cost -1. Uses the M3 requirement-RESPECTING `Op::EffectDigivolveFromTrash`.
pub fn titan_hand_trashed_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "your hand"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this [Demon] or [Titan] trait Digimon" — the HOST's top must carry the trait.
    let host_ok = top_card_def(ctx.game, ctx.registry, &me).is_some_and(|d| {
        d.is_digimon()
            && (crate::card_query::catalog::bt24_009::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt24_009::TRAIT_EXACT_3.matches(&d))
    });
    if host_ok {
        titan_trash_digivolve(ctx, me)
    } else {
        Ok(Outcome::Nothing)
    }
}

/// The candidate/pick/op tail of the shared inherited box: trash [Titamon]-named or [Titan]-trait
/// Digimon cards `host` can digivolve into, via M3 at line cost − 1 (the op re-validates + opens
/// the WouldDigivolve window; the discount 1 is passed raw).
fn titan_trash_digivolve(ctx: &ActivationCtx, host: Iid) -> RunResult {
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt24_009::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && (query::NAME_EXACT_TITAMON.matches(&d)
                    || crate::card_query::catalog::bt24_009::TRAIT_EXACT_3.matches(&d))
        },
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&TITAN_TRASH_DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
            .collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &TITAN_TRASH_DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_index) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: host,
            trash_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt24_009::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-009",
    name: "シャーマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    effect_texts: &[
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
                "[On Play] By trashing 1 card with the [Demon], [Shaman] or [Titan] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴に「鬼人型」/「神人型」/「タイタン族」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「鬼人型」/「神人型」/「泰坦族」特徵的卡片，並《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“鬼人型”/“神人型”/“泰坦族”特征的卡牌，并《抽2张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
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
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| demon_shaman_titan(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| titan_hand_trashed_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Titan] Lv.5 target for the inherited trash-digivolve; accepts a red Lv.4 host for cost 3.
    static TITAN5: CardDef = CardDef {
        number: "T-TITAN5",
        name: "Titan5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The red Lv.4 host top (a [Demon] Digimon) — accepts TITAN5's line, carries [Demon] for the
    // host gate.
    static DEMON4: CardDef = CardDef {
        number: "T-DEMON4",
        name: "Demon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    static DEMONHAND: CardDef = CardDef {
        number: "T-DH",
        name: "DemonHandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::DEMON],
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
    // A [Main] driver: trash 1 chosen card from your own hand (fires HandTrashedByEffect).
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
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 1)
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

    // [On Play]: trash a [Demon] hand card → ＜Draw 2＞.
    #[test]
    fn on_play_trashes_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &DEMONHAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-009".into(), "T-DH".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-DH"),
            "the [Demon] card was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 2 (hand emptied of the cost, then +2)"
        );
        assert_eq!(c.players[0].deck.len(), 1, "2 cards left the deck");
    }

    // [On Play]: no [Demon]/[Shaman]/[Titan] card in hand → the gate is not even offered.
    #[test]
    fn on_play_not_offered_without_match() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-009".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("no matching card → the by-cost gate must not fire")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "only Shamanmon left the hand — no draw"
        );
    }

    // Inherited M3: an own effect trashes a hand card → the [Demon]-trait host may digivolve into
    // the trash [Titan] card at line cost 3 − 1 = 2 (requirements respected).
    #[test]
    fn inherited_m3_hand_trash_digivolves_host_from_trash() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &TITAN5, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Host: Demon4mon (a [Demon] Digimon) with Shamanmon as its digivolution card.
        g.players[0].battle.push(inst(1, &["BT24-009", "T-DEMON4"]));
        g.players[0].hand = vec!["T-TRASH".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TITAN5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            Some("T-TITAN5"),
            "the host digivolved into the trash [Titan] card"
        );
        assert_eq!(
            c.memory,
            6 - 2,
            "line cost 3 reduced by 1 → 2 paid (M3 discount)"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-TITAN5"),
            "the target left the trash"
        );
    }
}
