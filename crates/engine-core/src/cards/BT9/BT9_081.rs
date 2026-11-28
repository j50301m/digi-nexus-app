//! BT9-081 DexDorugoramon (X Antibody)（デクスドルゴラモン） — Purple/Black Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Undead]/[X Antibody], Virus.
//! Digivolve: Purple/Black Lv.5: Cost 5.
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [Dorugoramon]
//!         [When Digivolving] If this Digimon has [Dorugoramon] in its digivolution cards or is
//!         digivolving from the trash, delete all of your opponent's Digimon with the lowest level.
//!         [On Deletion] You may play 1 purple or black level 3 Digimon card from your trash without
//!         paying its memory cost. If you have 5 or more cards with [Dex] or [DeathX] in their names
//!         in your trash, you may play 1 [DeathXmon] from your trash without paying its memory cost
//!         instead.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1875, Q1876, §15-9, §17.

use crate::card_query::catalog::bt9_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_081::BASE_PICK;
use crate::decision::prompt::catalog::bt9_081::DEATHX_PICK;
use crate::decision::prompt::catalog::bt9_081::MODE_PROMPT;

use crate::decision::prompt::catalog::bt9_081::MODE_BASE;
use crate::decision::prompt::catalog::bt9_081::MODE_DEATHX;

/// "[Dorugoramon] in its digivolution cards" — a NAME check (alias-aware) over the under-cards.
fn has_dorugoramon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_DORUGORAMON.matches(&d))
    })
}

/// "purple or black level 3 Digimon card" — the base on-deletion trash-play pool.
fn purple_black_level3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Black))
        && d.printed_level().equal_to(3)
}

/// "[DeathXmon]" — the alt pool (name exact, alias-aware).
fn is_deathxmon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_2.matches(&d)
}

/// "[Dex] or [DeathX] in its name" (alias-aware) — Q1875: counts THIS card too (it's in the trash).
fn dex_or_deathx_name(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_3.matches(&d)
}

fn when_digivolving_delete_all_lowest(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Dorugoramon] in its digivolution cards OR is digivolving from the trash"
    // M8: the from-trash half reads `Event::Digivolved.from_trash` off the trigger.
    let from_trash = matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    );
    if !has_dorugoramon_under(ctx, me) && !from_trash {
        return Ok(Outcome::Nothing);
    }
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    // Compute the minimum level among levelled opponent Digimon.
    let min_level = CardNumber::lowest(opp.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));
    let lvl = min_level;
    if !lvl.exists() {
        return Ok(Outcome::Nothing); // no levelled opponent Digimon
    };
    // Delete ALL opponent Digimon whose current top is exactly that lowest level (no pick — mass).
    let ops = Simultaneous::Delete {
        targets: opp
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
                    == lvl
            })
            .collect(),
    }
    .into_ops();
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(ops))
}

/// Optional "you may play 1 trash card matching `accept` for free"; nothing if declined / empty pool.
fn play_from_trash_gated(
    ctx: &Ctx,
    owner: Pid,
    accept: fn(LiveCard<'_>) -> bool,
    pick: &PromptRef,
) -> RunResult {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(owner)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(accept))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .for_play(
            owner,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 1, 1, pick),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((index, _)) = cands.get(j).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: owner,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

fn on_deletion_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    let owner = ctx.controller;
    // The two pools.
    let has_base = ctx
        .game
        .trash(owner)
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(purple_black_level3));
    let dex_count = ctx
        .game
        .trash(owner)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(dex_or_deathx_name))
        .count();
    let has_deathx = ctx
        .game
        .trash(owner)
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(is_deathxmon));
    let deathx_available = dex_count >= 5 && has_deathx;
    // The whole box is "you may play" — a leading gate. With both pools available, a mode choice;
    // otherwise the single available pool is offered (still optional inside `play_from_trash_gated`'s
    // pick, but the leading "you may" is the §15-9 yes/no first).
    if !has_base && !deathx_available {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        if has_base && deathx_available {
            // Q1876: the base play stays available; the [DeathXmon] play is the alternative.
            let mode = ctx.pick_mode_prompt(&[&MODE_BASE, &MODE_DEATHX], &MODE_PROMPT)?;
            if mode == 1 {
                return play_from_trash_gated(ctx, owner, is_deathxmon, &DEATHX_PICK);
            }
            return play_from_trash_gated(ctx, owner, purple_black_level3, &BASE_PICK);
        }
        if deathx_available {
            return play_from_trash_gated(ctx, owner, is_deathxmon, &DEATHX_PICK);
        }
        play_from_trash_gated(ctx, owner, purple_black_level3, &BASE_PICK)
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

use crate::decision::prompt::catalog::bt9_081::PLAY_GATE;

pub static CARD: CardDef = CardDef {
    number: "BT9-081",
    name: "デクスドルゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ドルゴラモン"),
            cost: 2, // [Digivolve] 2 from [Dorugoramon]
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If this Digimon has [Dorugoramon] in its digivolution cards or is digivolving from the trash, delete all of your opponent’s Digimon with the lowest level.",
                "【進化時】このデジモンの進化元に「ドルゴラモン」があるか、トラッシュから進化していたとき、最もLv.の低い相手のデジモン全てを消滅させる。",
                "【進化時】此數碼寶貝的進化元中有「多路戰龍獸」，或從廢卡區中進化時，消滅對方全數Lv.最低的數碼寶貝。",
                "【进化时】当此数码宝贝的进化源中存在“多路战龙兽”，或从废弃区中进化时，消灭对方所有Lv.最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 purple or black level 3 Digimon card from your trash without paying its memory cost. If you have 5 or more cards with [Dex] or [DeathX] in their names in your trash, you may play 1 [DeathXmon] from your trash without paying its memory cost instead.",
                "【消滅時】自分のトラッシュから、紫か黒のLv.3のデジモンカード1枚をコストを支払わずに登場できる。自分のトラッシュに名称に「デクス」を含むカードが5枚以上あるとき、代わりに自分のトラッシュから、「デクスモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張紫色或黑色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。在我方廢卡區中名稱包含「死X(死亡)」的卡片有5張以上時，則從我方廢卡區中，1張「死X獸」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色或黑色数码宝贝卡牌。当我方废弃区中有5张或更多名称中包含“死X”的卡牌时，可以改为从我方的废弃区中不支付费用登场1张“死X兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_delete_all_lowest(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DORUGORAMON: CardDef = CardDef {
        number: "T-DGR",
        name: "ドルゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OTHER5: CardDef = CardDef {
        number: "T-O5",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PB3: CardDef = CardDef {
        number: "T-PB3",
        name: "Purpleblackthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DEATHXMON: CardDef = CardDef {
        number: "T-DXM",
        name: "デクスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static DEXCARD: CardDef = CardDef {
        number: "T-DEXC",
        name: "デクスFiller",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 13;
        g.next_iid = 50;
        g
    }

    // [When Digivolving] over a [Dorugoramon]: delete ALL opponent Digimon at the lowest level.
    #[test]
    fn digivolving_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &DORUGORAMON, &OPP3, &OPP4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DGR"]));
        g.players[0].hand = vec!["BT9-081".into()];
        g.players[0].deck = vec!["T-OP3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OP3"])); // lowest (lv3)
        g.players[1].battle.push(inst(11, &["T-OP3"])); // also lv3
        g.players[1].battle.push(inst(12, &["T-OP4"])); // lv4 (survives)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // DORUGORAMON (Purple Lv.5) now satisfies both the split Purple colour line
            // (cost 5) and the named [Dorugoramon] line (cost 2) — pick either (index 0); this test
            // only checks which opponents get deleted, not the exact cost paid.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lv3 #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "lv3 #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "lv4 survives (not the lowest)"
        );
    }

    // [When Digivolving] NOT over a [Dorugoramon]: nothing deleted.
    #[test]
    fn digivolving_without_dorugoramon_no_delete() {
        let reg = Registry::new(vec![&CARD, &OTHER5, &OPP3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-O5"]));
        g.players[0].hand = vec!["BT9-081".into()];
        g.players[0].deck = vec!["T-OP3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OP3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [Dorugoramon] under → nothing deleted"
        );
    }

    // [On Deletion]: base play of a purple/black level-3 Digimon from the trash.
    #[test]
    fn on_deletion_plays_purple_black_lv3() {
        // p0's DexDorugoramon attacks into a bigger blocker and dies → [On Deletion].
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(16000),
            play_cost: CardNumber::new(16),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PB3, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT9-081"]));
        g.players[0].trash = vec!["T-PB3".into()];
        let mut big = inst(10, &["T-BIG"]);
        big.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "DexDorugoramon died"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PB3")),
            "the purple/black level-3 was played from the trash on deletion"
        );
    }

    // [On Deletion] mode: with ≥5 [Dex]/[DeathX]-name cards + a [DeathXmon], choosing the alt plays it.
    #[test]
    fn on_deletion_deathxmon_mode() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(16000),
            play_cost: CardNumber::new(16),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PB3, &DEATHXMON, &DEXCARD, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT9-081"]));
        // 5 [Dex]/[DeathX]-name cards in trash (the DeathXmon's name contains "DeathX" + 4 DexFiller),
        // plus the playable [DeathXmon] and the base PB3.
        g.players[0].trash = vec![
            "T-DXM".into(),  // DeathXmon — counts (name contains DeathX) AND is the play target
            "T-DEXC".into(), // DexFiller ×4 → name contains "Dex"
            "T-DEXC".into(),
            "T-DEXC".into(),
            "T-DEXC".into(),
            "T-PB3".into(), // a base candidate too
        ];
        let mut big = inst(10, &["T-BIG"]);
        big.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        let mut saw_mode = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => {
                    saw_mode = true;
                    e.answer_choice(Answer::Number(1)) // the DeathXmon alt
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_mode,
            "the DeathXmon mode choice was offered (≥5 Dex/DeathX names + a DeathXmon)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DXM")),
            "the [DeathXmon] was played from the trash"
        );
    }
}
