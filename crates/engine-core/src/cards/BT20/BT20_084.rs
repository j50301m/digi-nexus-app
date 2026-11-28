//! BT20-084 Sistermon Ciel (Awakened)（シスタモン シエル（覚醒）） — Digimon / White / Lv.4 / DP 6000 / play cost 5 / Champion /
//!   Data / [Puppet].
//! Digivolve: (none printed)
//! [Special Digivolution Condition] [Digivolve] [Sistermon Ciel]: Cost 1.
//! [Effect]
//!   [Trash] [All Turns] When any of your Digimon are played, 1 of your [Sistermon Ciel]s may digivolve
//!     into this card without paying the cost.
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until the end of
//!     their turn.
//!   [End of All Turns] Place this Digimon's top stacked card as the top security card.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q4412 — a [Trash] effect triggers/activates only while its card is in the trash.
//!   Q4413 — when you play a [Sistermon Ciel], its [On Play] and THIS card's [Trash][All Turns] trigger
//!     simultaneously; the player chooses the activation order.
//!   Q4414 — you CANNOT activate this [Trash] effect first, digivolve the played [Sistermon Ciel] into
//!     this card, then activate that (now-buried) [Sistermon Ciel]'s [On Play] (the play's [On Play]
//!     resolves on the card that was played, not after it digivolves away).

use crate::card_query::catalog::bt20_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_084::NO_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt20_084::TRASH_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt20_084::TRASH_DIGIVOLVE_SOURCE;

/// effect[0] `[Trash][All Turns]`: ANY of YOUR Digimon was played → a board [Sistermon Ciel] may
/// digivolve into THIS trash copy free.
fn trash_digivolve_reactor(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        // "any of YOUR Digimon are played."
        if player != ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // THIS copy must still be in the controller's trash (Q4412 — it acts from the trash).
    let Some(trash_index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    // "1 of your [Sistermon Ciel]" field Digimon — the digivolve sources (live name read,
    // alias-aware), kept to the ones the engine will actually let digivolve into THIS trash copy
    // (Q1740: free is not a waiver — the printed [Sistermon Ciel] line is what admits the source).
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_SISTERMON_CIEL))
        .filter(|iid| {
            ctx.effect_digivolve_candidates(
                iid,
                CardZone::Trash,
                &crate::effect_evolution::catalog::bt20_084::RESPECT.mode(),
                LineScope::PrintedRequirements,
                None,
                &|_| true,
            )
            .contains(&trash_index)
        })
        .collect();
    // "may" — a labeled yes/no gate, offered only when a legal source exists.
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&TRASH_DIGIVOLVE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(sources, 1, 1, &TRASH_DIGIVOLVE_SOURCE)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target,
            trash_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt20_084::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The opponent's battle-area "Digimon or Tamer" instances (field Digimon incl. egg §4-3-1, or a
/// Tamer) — the targeting set the AND-only `Filter` can't express.
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon/Tamer can't suspend until the end of their turn.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let dur = until_their_turn_end(ctx);
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &NO_SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Suspend,
        duration: dur,
    }]))
}

/// `[End of All Turns]`: place this Digimon's top stacked card as the top security card.
fn end_of_turn_top_to_security(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // No-op if this instance is no longer a field Digimon (e.g. already left).
    if crate::find_instance(ctx.game, &me).is_none() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TopCardToSecurity { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-084",
    name: "シスタモン シエル（覚醒）",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // [Special Digivolution Condition] [Sistermon Ciel]: Cost 1 (colour/level-agnostic, name-exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("シスタモン シエル"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until the end of their turn.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3, 4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of All Turns]",
                "【お互いのターン終了時】",
                "【雙方回合結束時】",
                "【双方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of All Turns] Place this Digimon's top stacked card as the top security card.",
                "【お互いのターン終了時】このデジモンに重ねられているカードを上から1枚セキュリティの上に置く。",
                "【雙方回合結束時】將疊放在此數碼寶貝最上面的1張卡片放置在安全區上面。",
                "【双方的回合结束时】将重叠于此数码宝贝最上方的1张卡牌置于安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [All Turns]",
                "[トラッシュ]【お互いのターン】",
                "［廢卡區］【雙方回合】",
                "[废弃区]【双方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [All Turns] When any of your Digimon are played, 1 of your [Sistermon Ciel]s may digivolve into this card without paying the cost.",
                "[トラッシュ]【お互いのターン】自分のデジモンが登場したとき、自分の「シスタモン シエル」1体をこのカードにコストを支払わずに進化できる。",
                "［廢卡區］【雙方回合】我方數碼寶貝登場時，我方1隻「修女獸 天藍」不需耗費消耗值即可進化成這張卡片。",
                "[废弃区]【双方的回合】当我方的数码宝贝登场时，可以不支付费用将我方的1只“修女兽天蓝”进化成此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_digivolve_reactor(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        // [End of All Turns] = the EndOfTurn + EndOfOpponentTurn pair (not [Once Per Turn]).
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_top_to_security(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_top_to_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTERMON_CIEL: CardDef = CardDef {
        number: "T-SC",
        name: "シスタモン シエル",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppD",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAM: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A vanilla Digimon whose play (by p0) drives the [Trash][All Turns] AnyPlayed reactor.
    static PLAYED: CardDef = CardDef {
        number: "T-PLD",
        name: "Playedmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_line() {
        assert_eq!(CARD.digivolve.len(), 1, "the [Sistermon Ciel] special line");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("シスタモン シエル") && r.cost == 1)
        );
    }

    // [Trash][All Turns]: a YOUR Digimon is played → a board [Sistermon Ciel] digivolves into this card
    // from the trash for free; then the [When Digivolving] restricts an opponent.
    #[test]
    fn trash_reactor_digivolves_sistermon_ciel_into_self() {
        let reg = Registry::new(vec![&CARD, &SISTERMON_CIEL, &PLAYED, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        // p0 has a board [Sistermon Ciel] (the digivolve source) + this card in the trash.
        g.players[0].battle.push(inst(1, &["T-SC"]));
        g.players[0].hand = vec!["T-PLD".into()]; // a Digimon to hard-play (drives AnyPlayed)
        g.players[0].deck = vec!["T-SC".into(); 2]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["BT20-084".into()]; // the [Trash] reactor (the digivolve-into card)
        g.players[1].battle.push(inst(10, &["T-OPPD"])); // a [When Digivolving] restrict target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the trash digivolve
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("BT20-084"),
            "the board [Sistermon Ciel] digivolved into Sistermon Ciel (Awakened) from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT20-084"),
            "it left the trash"
        );
        // the [When Digivolving] restricted the opponent from suspending.
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Suspend)),
            "the opponent Digimon can't suspend"
        );
    }

    // [On Play]: an opponent Digimon OR Tamer can't suspend until their turn end (here a Tamer).
    #[test]
    fn on_play_restricts_opponent_tamer_from_suspending() {
        let reg = Registry::new(vec![&CARD, &OPP_TAM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-084".into()];
        g.players[1].battle.push(inst(10, &["T-OPPT"])); // an opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Suspend)),
            "the opponent Tamer can't suspend"
        );
    }

    // [End of All Turns]: this Digimon's top stacked card goes to the top of the owner's security stack
    // (with a digivolution card under it, the Digimon de-forms and survives).
    #[test]
    fn end_of_turn_places_top_card_on_security() {
        let reg = Registry::new(vec![&CARD, &SISTERMON_CIEL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        // Sistermon Ciel (Awakened) as the active top over a Sistermon Ciel digivolution card.
        g.players[0].battle.push(inst(1, &["T-SC", "BT20-084"]));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // Pass → ends the turn (§6-5-1); the [End of Your Turn] half fires for the turn player (p0).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the top card was placed on the security stack"
        );
        // The Digimon de-formed: its top is now the under-card (Sistermon Ciel), still on the field.
        let inst1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still a field Digimon");
        assert_eq!(
            inst1.stack_top().map(String::as_str),
            Some("T-SC"),
            "de-formed to the under-card"
        );
    }

    // box #4 [End of Opponent's Turn]: when the OPPONENT's turn ends, this Digimon's top stacked card
    // goes to the top of the owner's security stack.
    #[test]
    fn end_of_opponent_turn_places_top_card_on_security() {
        let reg = Registry::new(vec![&CARD, &SISTERMON_CIEL, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 (the opponent, from this Digimon's owner p0's perspective) is active
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3; // memory on p1's (the turn player's) side — the turn hasn't already ended
        g.next_iid = 30;
        // Sistermon Ciel (Awakened) as the active top over a Sistermon Ciel digivolution card.
        g.players[0].battle.push(inst(1, &["T-SC", "BT20-084"]));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // Pass → ends p1's turn (§6-5-1); the [End of Opponent's Turn] half fires for p0's card.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the top card was placed on the security stack"
        );
        let inst1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still a field Digimon");
        assert_eq!(
            inst1.stack_top().map(String::as_str),
            Some("T-SC"),
            "de-formed to the under-card"
        );
    }
    // Q1740: the free digivolution still needs a line. The effect's own restriction names the same
    // [Sistermon Ciel] the printed [Special Digivolution Condition] line names, so a board with a
    // Digimon of any OTHER name reaches neither — nothing is offered and nothing is paid.
    #[test]
    fn a_digimon_this_card_does_not_name_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &SISTERMON_CIEL, &PLAYED, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        // iid 1 is a white Lv.3 that is NOT a [Sistermon Ciel]; iid 2 IS one, so the effect has a
        // usable source and the gate is really asked.
        g.players[0].battle.push(inst(1, &["T-PLD"]));
        g.players[0].battle.push(inst(2, &["T-SC"]));
        g.players[0].hand = vec!["T-PLD".into()];
        g.players[0].deck = vec!["T-SC".into(); 2];
        g.players[0].trash = vec!["BT20-084".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&1),
                        "a Digimon this card's line does not name is not offered as a source"
                    );
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let refused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            refused.stack(),
            ["T-PLD"],
            "the rejected source never moved"
        );
        let usable = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Sistermon Ciel]");
        assert_eq!(usable.stack(), ["T-SC", "BT20-084"]);
        assert!(c.players[0].trash.is_empty(), "this copy left the trash");
    }
}
