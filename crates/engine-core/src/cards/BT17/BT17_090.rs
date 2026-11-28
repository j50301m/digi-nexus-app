//! BT17-090 Tomonori Ryusenji（龍泉寺智則） — Tamer / Purple / play 3 / [Abadin Electronics].
//! Effect: [Your Turn] When an effect places a Tamer card in one of your Digimon's digivolution
//!           cards, by suspending this Tamer, gain 1 memory.
//!         [End of Opponent's Turn] [Once Per Turn] If this Tamer is suspended, 1 of your Digimon
//!           with a Tamer card in its digivolution cards may digivolve into a Digimon card with [Dex]
//!           or [DeathX] in its name in the trash without paying the cost.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//! Q&A:
//!   Q2873 — the [End of Opponent's Turn] digivolve does NOT ignore digivolution requirements, so you
//!     can only digivolve into a trash card that meets them.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::card_query::catalog::bt17_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_090::EOOT_GATE;
use crate::decision::prompt::catalog::bt17_090::EOOT_PICK;
use crate::decision::prompt::catalog::bt17_090::EOOT_SOURCE;
use crate::decision::prompt::catalog::bt17_090::SUSPEND_COST;

/// "a Digimon card with [Dex] or [DeathX] in its name."
fn dex_or_deathx(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}

/// The trash slots `source` could digivolve into on the axes the op declares (Q2873: requirements
/// are enforced, only the cost is waived).
fn dex_trash_candidates(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt17_090::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &dex_or_deathx,
    )
}

/// Whether `iid`'s stack carries a Tamer card BELOW the top (a "Tamer card in its digivolution
/// cards").
fn has_tamer_under(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .map(|(_, d)| d)
        .any(|d| d.printed_card_type() == CardType::Tamer)
}

const TAMER_UNDER_PLACED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "[Your Turn]" — only on the controller's turn.
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        // §15-7 cost "by suspending this Tamer" — payable only if currently unsuspended.
        let suspended = ctx.game.instance(&me).is_some_and(|__i| __i.suspended());
        if suspended || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_COST),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

fn end_of_opponent_turn(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Tamer is suspended" — gate.
    let suspended = ctx.game.instance(&me).is_some_and(|__i| __i.suspended());
    if !suspended {
        return Ok(Outcome::Nothing);
    }
    // "1 of your Digimon WITH a Tamer card in its digivolution cards" that has at least one legal
    // trash [Dex]/[DeathX] target.
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| {
            has_tamer_under(ctx, src.clone()) && !dex_trash_candidates(ctx, src.clone()).is_empty()
        })
        .collect();
    // "may" — an optional compatible pair (skip the whole thing if nothing is legal).
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EOOT_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                dex_trash_candidates(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, source)) =
            ctx.pick_zone_card_host_pair_prompt(CardZone::Trash, &pairs, &EOOT_PICK, &EOOT_SOURCE)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt17_090::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-090",
    name: "龍泉寺智則",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ABADIN_ELECTRONICS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn] If this Tamer is suspended, 1 of your Digimon with a Tamer card in its digivolution cards may digivolve into a Digimon card with [Dex] or [DeathX] in its name in the trash without paying the cost.",
                "【相手のターン終了時】[ターンに1回]このテイマーがレスト状態なら、進化元にテイマーカードがある自分のデジモン1体をトラッシュの名称に「デクス」を含むデジモンカードにコストを支払わずに進化できる。",
                "【對方回合結束時】［每回合1次］若此馴獸師為休息狀態，我方1隻進化元中有馴獸師卡的數碼寶貝不需耗費消耗值即可進化成廢卡區中名稱包含「死X(死亡)」的數碼寶貝卡。",
                "【对方的回合结束时】[每回合1次]若此驯兽师处于休息状态，则可以不支付费用将我方1只进化源中存在驯兽师卡牌的数码宝贝进化成废弃区中的名称中包含“死X”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect places a Tamer card in one of your Digimon's digivolution cards, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】効果で自分のデジモンの進化元にテイマーカードが置かれたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】馴獸師卡因效果放置在我方數碼寶貝的進化元時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方数码宝贝的进化源中因效果被放置驯兽师卡牌时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::TamerUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TAMER_UNDER_PLACED_STAGES,
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_opponent_turn(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER2: CardDef = CardDef {
        number: "T-TMR2",
        name: "Tamer2mon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The trash [Dex]-named Lv.5 that a Lv.4 source can digivolve into.
    static DEXMON: CardDef = CardDef {
        number: "T-DEX",
        name: "デクスDoramon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A `[Main]` driver that Mind-Links the Tamer (iid 4) under the Digimon (iid 1).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MindLink {
                            tamer: ctx.game.test_reference(4),
                            host: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // N3 [Your Turn]: an effect places a Tamer under one of your Digimon → suspend Tomonori + +1 mem.
    // Tomonori (iid 3) is a SEPARATE board observer; a different Tamer (iid 4) is placed under the host.
    #[test]
    fn tamer_placed_under_suspends_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER2, &DRIVER]);
        for accept in [false, true] {
            let mut g = game();
            g.players[0].battle.push(inst(1, &["T-HOST"], false)); // the host receiving the Tamer
            g.players[0].battle.push(inst(2, &["T-DRV"], false)); // the driver
            g.players[0].battle.push(inst(3, &["BT17-090"], false)); // Tomonori (the observer, unsuspended)
            g.players[0].battle.push(inst(4, &["T-TMR2"], false)); // the Tamer that gets placed under the host
            let before = g.memory;
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(accept));
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.memory - before,
                i32::from(accept),
                "only a paid suspend earns memory"
            );
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .stack()
                    .iter()
                    .any(|c| c == "T-TMR2")
            );
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 4),
                "the preceding MindLink stays completed after either cost answer"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .is_some_and(|i| i.suspended),
                accept,
                "Tomonori suspended itself only when accepting the cost"
            );
        }
    }

    // N3 REVERT-PROOF: an already-suspended Tomonori can't pay the suspend cost → no memory.
    #[test]
    fn tamer_placed_when_already_suspended_no_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER2, &DRIVER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-HOST"], false));
        g.players[0].battle.push(inst(2, &["T-DRV"], false));
        g.players[0].battle.push(inst(3, &["BT17-090"], true)); // already suspended
        g.players[0].battle.push(inst(4, &["T-TMR2"], false)); // the Tamer placed under the host
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.memory, before,
            "no unsuspended Tamer to pay the cost → no memory"
        );
    }

    // [End of Opponent's Turn][OPT]: a suspended Tomonori, a source with a Tamer under it + a trash
    // [Dex] whose line accepts the source → digivolve into the trash card for free (reqs enforced).
    #[test]
    fn eoot_digivolves_into_trash_dex() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER2, &DEXMON]);
        let mut g = game();
        g.turn = 1; // opponent's turn → [End of Opponent's Turn] is for p0
        g.memory = -3; // on the opponent's side (their turn)
        // p0's source: a Lv.4 Digimon WITH a Tamer card under it.
        g.players[0]
            .battle
            .push(inst(1, &["T-TMR2", "T-HOST"], false));
        // Tomonori, suspended.
        g.players[0].battle.push(inst(2, &["BT17-090"], true));
        g.players[0].trash = vec!["T-DEX".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        // End the opponent's turn (fires [End of Opponent's Turn]).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        vec![options[0]]
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the [End of Opponent's Turn] gate was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEX")),
            "the source digivolved into the trash [Dex] Digimon for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DEX"),
            "the trash [Dex] card was consumed"
        );
    }

    // box2 [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec!["BT17-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-090")),
            "Tomonori was played from security for free"
        );
    }
}
