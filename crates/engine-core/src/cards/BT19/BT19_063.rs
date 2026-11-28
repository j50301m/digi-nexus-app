//! BT19-063 DarkKnightmon（ダークナイトモン） — Digimon / Black·Purple / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Dark Knight]·[Twilight].
//! Digivolve: Black Lv.4: Cost 4 / Purple Lv.4: Cost 4 (the two single-colour OR lines of the printed
//!   "Black/Purple" cost-area requirement, §4-24 — NEVER one `&[Black,Purple]` AND line).
//! [Effect]
//!   ＜Material Save 1＞
//!   [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if DigiXrosing
//!     with 2 cards, you may delete 1 play cost 3 or lower Digimon or Tamer.
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with [Knightmon] in its text from under
//!     your Tamers without paying the cost.
//! [Special Play Condition] DigiXros -2: [SkullKnightmon]×[DeadlyAxemon]
//! [Inherited] [On Deletion] You may play 1 level 4 or lower Digimon card with [Knightmon] in its text
//!   from your trash without paying the cost.
//! [Security] (none)
//! Q&A: Q3124 — the "delete 1 play cost 3 or lower Digimon or Tamer" can target YOUR OWN Digimon/Tamer
//!   (either player's). Q3125 — a card placed under a Tamer by the ＜Material Save＞ during THIS deletion
//!   can then be played by the [On Deletion] effect (the save resolves before [On Deletion]).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_063::DEDIGI_PICK;

use crate::decision::prompt::catalog::bt19_063::DELETE_PICK;
// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt19_063::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt19_063::MAT_SAVE_PROMPT;
use crate::decision::prompt::catalog::bt19_063::TRASH_GATE;
use crate::decision::prompt::catalog::bt19_063::UNDER_GATE;
use crate::decision::prompt::catalog::bt19_063::UNDER_PICK;

/// A Lv≤4 Digimon with [Knightmon] in its text (the [On Deletion] play filter).
fn knightmon_text_lv4(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt19_063::TEXT_KNIGHTMON.matches(&d)
        && d.printed_level().matches(|l| l <= 4)
}

fn material_save_1(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 1, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

// [On Play] / [When Digivolving]: ＜De-Digivolve 1＞ 1 opp Digimon; then, if DigiXros-2, you may delete
// 1 play-cost-≤3 Digimon or Tamer (either player, Q3124).
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::DeDigivolve {
                iid: target,
                max: 1,
            }],
            |ctx, _| delete_after_digixros(ctx),
        ));
    }
    delete_after_digixros(ctx)
}

fn delete_after_digixros(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.event.digixros_material_count() == Some(2) {
        // "1 play cost 3 or lower Digimon or Tamer" — build the EITHER-player OR-pool (Tamers aren't
        // `Filter::*_digimon` targets), Q3124.
        let mut cands: Vec<Iid> = Vec::new();
        for p in 0..2 {
            for inst in ctx.game.battle(p) {
                let ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                    .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(3));
                if ok {
                    cands.push(inst.iid());
                }
            }
        }
        // "you may delete" → labeled yes/no gate, then a forced pick.
        if !cands.is_empty()
            && let Some(target) = ctx
                .pick_from_iids_prompt(cands, 0, 1, &DELETE_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Delete { iid: target });
        }
    }
    Ok(Outcome::Sequence(ops))
}

// [On Deletion]: you may play 1 Lv≤4 [Knightmon]-text Digimon stored under one of your Tamers for free.
fn on_deletion_play_from_under_tamer(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(p) {
        let is_tamer =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !is_tamer {
            continue;
        }
        for (stack_idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if knightmon_text_lv4(d) {
                cands.push((inst.iid(), stack_idx, source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNDER_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &UNDER_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderTamerCardAsDigimon {
            card,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// Inherited [On Deletion]: you may play 1 Lv≤4 [Knightmon]-text Digimon from your trash for free.
fn inherited_on_deletion_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], knightmon_text_lv4, &TRASH_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT19-063",
    name: "ダークナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_KNIGHT, crate::TypeTrait::TWILIGHT],
    properties: &[Property::MaterialSave(1)],
    // DigiXros -2: [SkullKnightmon] × [DeadlyAxemon] (two name slots, cost reduction 2).
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スカルナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["デッドリーアックスモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if DigiXrosing with 2 cards, you may delete 1 play cost 3 or lower Digimon or Tamer.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。その後、2枚デジクロスしていたなら、登場コスト3以下のデジモン/テイマー1体を消滅できる。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。之後，若2張卡片數碼合體，可以消滅1隻登場消耗值3以下的數碼寶貝/馴獸師。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。此后，若进行了2张卡牌的数码合体，则可以消灭1只登场费用不高于3的数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with [Knightmon] in its text from under your Tamers without paying the cost.",
                "【消滅時】自分のテイマーの下から、「ナイトモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方馴獸師下面，1張有記載「騎士獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方驯兽师的下方，不支付费用登场1张记述有“骑士兽”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with [Knightmon] in its text from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「ナイトモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張有記載「騎士獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张记述有“骑士兽”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 1＞",
                "≪マテリアルセーブ1≫",
                "《儲存資料1》",
                "《素材保存1》",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_1(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_from_under_tamer(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SKULL: CardDef = CardDef {
        number: "T-SKULL",
        name: "スカルナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DEADLY: CardDef = CardDef {
        number: "T-DEADLY",
        name: "デッドリーアックスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv≤4 [Knightmon]-named Digimon to play from under a Tamer / trash.
    static KNIGHT: CardDef = CardDef {
        number: "T-KN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // De-digivolve target with a 2-card stack; also a cost-3 opp Digimon for the conditional delete.
    static OPP_STACKED: CardDef = CardDef {
        number: "T-OPPS",
        name: "OppStacked",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_C3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3), // ≤3 → deletable
        ..CardDef::EMPTY
    };
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn knightmon_text_predicate() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon).matches(&KNIGHT),
            "name-contains Knightmon"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon).matches(&CARD),
            "DarkKnightmon itself"
        );
        // The shared text predicate answers "does its text name [Knightmon]", which a Tamer can
        // do; what this card needs is the Lv≤4 DIGIMON filter, and that is what excludes one.
        assert!(
            !knightmon_text_lv4(LiveCard::loose(&TAMER)),
            "a Tamer is not a Lv≤4 Digimon"
        );
        // A curated text-reference Digimon (Monitamon BT19-055) — name lacks Knightmon but text has it.
        assert!(
            matches!("BT19-055", n if crate::TextRef::test_family(crate::TextFamily::Knightmon).matches(&CardDef {
                number: n, name: "モニタモン", card_type: CardType::Digimon, colors: &[Color::Black],
                level: CardNumber::new(3), ..CardDef::EMPTY
            }))
        );
    }

    // [On Play] via a REAL DigiXros-2: ＜De-Digivolve 1＞ an opp Digimon AND optionally delete a cost-3
    // opp Digimon (the actual two-material receipt is present).
    #[test]
    fn on_play_digixros2_dedigivolves_and_deletes() {
        let reg = Registry::new(vec![&CARD, &SKULL, &DEADLY, &OPP_STACKED, &OPP_C3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-063".into(), "T-SKULL".into(), "T-DEADLY".into()];
        // De-digi target: a 2-card stack whose TOP is Lv.4 (§16-12 forbids ＜De-Digivolve＞ from a
        // Lv.3-or-lower top), so ＜De-Digivolve 1＞ can peel it (Lv.3 base under the Lv.4 top).
        g.players[1].battle.push(inst(10, &["T-OPP3", "T-OPPS"])); // de-digi target (2-card stack)
        g.players[1].battle.push(inst(11, &["T-OPP3"])); // cost-3 delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ],
        });
        let mut guard = 0;
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if digimon_picks > 0 {
                        assert!(
                            options.contains(&10),
                            "the freshly peeled cost-3 target is eligible"
                        );
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .unwrap()
                                .stack()
                                .len(),
                            1
                        );
                    }
                    let want = if digimon_picks == 0 { 10 } else { 11 };
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![want]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the delete
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the de-digivolve target lost its top card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-3 opp Digimon was deleted (DigiXros-2 gate met)"
        );
    }

    // Regression: "play cost 3 or lower" is the target's CURRENT play cost (N2, Q2647 —
    // a `Modifier::PlayCost` on the instance folds in). A printed-5 Digimon under a −2 buff costs
    // 3 NOW and is deletable. (The printed read saw 5 and offered nothing.)
    #[test]
    fn digixros2_delete_target_is_judged_by_its_current_play_cost() {
        let reg = Registry::new(vec![&CARD, &SKULL, &DEADLY, &OPP_STACKED, &OPP_C3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-063".into(), "T-SKULL".into(), "T-DEADLY".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3", "T-OPPS"])); // de-digi target (top cost 5)
        let mut cheap_now = inst(11, &["T-OPPS"]); // printed 5
        cheap_now.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-2),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(cheap_now);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ],
        });
        let mut guard = 0;
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    let want = if digimon_picks == 0 { 10 } else { 11 };
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![want]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "cost 5 − 2 = 3 NOW ⇒ deletable ⇒ deleted"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // effect[0] WouldBeDeletedSelf (＜Material Save 1＞): save 1 matching DigiXros under-card
    // under a Tamer when DarkKnightmon is deleted; the deletion still proceeds.
    #[test]
    fn material_save_1_saves_matching_under_card() {
        let reg = Registry::new(vec![&CARD, &SKULL, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's DarkKnightmon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SKULL", "BT19-063"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    != Some(MAT_SAVE_GATE.text())
            {
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials { options, .. } => {
                    assert_eq!(options, ["T-SKULL", "T-TAM"]);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The ＜Material Save 1＞ pick: save the SkullKnightmon under-card.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // Accept the §16-21 ＜Material Save＞ gate; decline the [On Deletion] plays
                // (Q3125: accepting would move the saved card back onto the field) so the
                // ＜Material Save＞ result is observable in isolation.
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let save_gate = d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&MAT_SAVE_GATE);
                    e.answer_choice(Answer::Bool(save_gate))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "DarkKnightmon deleted"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SKULL"),
            "SkullKnightmon saved under Tamer"
        );
    }

    // effect[2] [When Digivolving]: same de-digivolve-then-conditional-delete body, driven by a real
    // digivolve (not DigiXros — that fires [On Play], index 1).
    #[test]
    fn when_digivolving_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP_STACKED, &OPP_C3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4", "T-S4"])); // Lv.4 black digivolve source
        g.players[0].hand = vec!["BT19-063".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP3", "T-OPPS"])); // de-digi target (2-card stack)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert_ne!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(DELETE_PICK.text()),
                "ordinary digivolution is not a two-material DigiXros"
            );
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the de-digivolve target lost its top card via [When Digivolving]"
        );
    }

    // [On Deletion]: play a Lv≤4 [Knightmon]-text Digimon from under a Tamer free.
    #[test]
    fn on_deletion_plays_knightmon_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &TAMER, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-063"])); // deletion target
        g.players[0].battle.push(inst(2, &["T-KN", "T-TAM"])); // a Knightmon stored under a Tamer
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "DarkKnightmon deleted"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TAM".to_string()],
            "Knightmon removed from under the Tamer"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-KN".to_string()]),
            "Knightmon played to the field for free"
        );
    }

    // Inherited [On Deletion]: a carrier with DarkKnightmon buried, deleted → play a Lv≤4 [Knightmon]-text
    // Digimon from the trash free.
    #[test]
    fn inherited_on_deletion_plays_knightmon_from_trash() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &KNIGHT, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-063", "T-CAR"])); // DarkKnightmon buried under the carrier
        g.players[0].trash = vec!["T-KN".into()]; // a Knightmon in the trash
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KN")),
            "the inherited [On Deletion] played the Knightmon from the trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-KN"),
            "left the trash"
        );
    }
}
