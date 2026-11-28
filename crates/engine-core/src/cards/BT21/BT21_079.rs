//! BT21-079 Megidramon（メギドラモン） — Digimon / Purple·Red / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Evil Dragon]·[Four Great Dragons]. (Rule) Name: Also treated as [ChaosGallantmon].
//! Digivolve: Purple·Red Lv.5: Cost 5. [Special Digivolution Condition] [Digivolve] Lv.5 w/[Growlmon]
//!   in name: Cost 4.
//! [Effect]
//!   ＜Security A. +1＞
//!   [End of Attack] [Once Per Turn] Delete all Digimon.
//!   [On Deletion] You may play 1 play cost 3 or lower Digimon card with [Guilmon] or [Growlmon] in its
//!     name from your trash without paying the cost. For every 10 total cards in both players' trashes,
//!     add 2 to this effect's play cost maximum.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - digivolve: printed "Purple/Red Lv.5 cost 5" = TWO single-colour OR lines (§4-24) PLUS the special
//!   `Lv.5 w/[Growlmon] in name: Cost 4` (`name`).
//!
//! References: §2-3-1-4.

use crate::card_query::catalog::bt21_079 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_079::PLAY_GATE;
use crate::decision::prompt::catalog::bt21_079::PLAY_PICK;

/// Total cards in BOTH players' trashes.
fn total_trashes(game: Board<'_>) -> usize {
    (0..2usize).map(|__seat| game.trash_len(__seat)).sum()
}

fn end_of_attack_delete_all(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [End of Attack] fires at the end of an attack — gate to THIS Digimon's own attack.
    if let Event::AttackEnded { attacker } = &ctx.event
        && *attacker != me
    {
        return Ok(Outcome::Nothing);
    }
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(Filter::any_digimon()),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cap = 3 + 2 * (total_trashes(ctx.game) / 10) as i32;
    // Trash [Guilmon]/[Growlmon]-name Digimon with play cost ≤ cap (kept with their trash index).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && (query::NAME_CONTAINS_GUILMON.matches(&d)
                        || query::NAME_CONTAINS_GROWLMON.matches(&d))
                    && d.is_play_cost_at_most(cap)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-079",
    name: "メギドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    also_named: &["カオスデュークモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Growlmon] in name: Cost 4.
        DigivolveReq {
            level: Some(5),
            name: Some("グラウモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::EVIL_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] Delete all Digimon.",
                "【アタック終了時】[ターンに1回]デジモン全てを消滅させる。",
                "【攻擊結束時】［每回合1次］消滅全數數碼寶貝。",
                "【攻击结束时】[每回合1次]消灭所有的数码宝贝。",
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
                "[On Deletion] You may play 1 play cost 3 or lower Digimon card with [Guilmon] or [Growlmon] in its name from your trash without paying the cost. For every 10 total cards in both players' trashes, add 2 to this effect's play cost maximum.",
                "【消滅時】自分のトラッシュから、名称に「ギルモン」/「グラウモン」を含む登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。お互いのトラッシュ合計10枚ごとに、この効果の登場コスト上限+2。",
                "【消滅時】從我方廢卡區中，1張名稱包含「基爾獸」/「古拉獸」登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。雙方的廢卡區合計每有10張卡片，此效果的登場消耗值上限+2。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张名称中包含“基尔兽”/“古拉兽”且登场费用不高于3的数码宝贝卡牌。双方的废弃区中合计每有10张卡牌，此效果的登场费用上限+2。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack_delete_all(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GUIL: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WARGROWL: CardDef = CardDef {
        number: "T-WG",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7), // too expensive at cap 3
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn also_named_chaosgallantmon() {
        assert!(crate::test_name_is(&CARD, "カオスデュークモン"));
        assert!(crate::test_name_is(&CARD, "メギドラモン"));
    }

    // ＜Security A. +1＞ is printed.
    #[test]
    fn has_security_attack() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT21-079"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "＜Security A. +1＞ printed"
        );
    }

    // [End of Attack]: attacking a player and surviving deletes ALL Digimon (both sides, incl. self).
    #[test]
    fn end_of_attack_deletes_all_digimon() {
        let reg = Registry::new(vec![&CARD, &GUIL, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-079"], false)); // the attacker
        g.players[0].battle.push(inst(2, &["T-GUIL"], false)); // a friendly Digimon (also deleted)
        g.players[1].battle.push(inst(3, &["T-OPP"], false)); // an opponent Digimon
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "all of your Digimon deleted (incl. Megidramon)"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "all opponent Digimon deleted"
        );
    }

    // [On Deletion]: with total trashes < 10, cap = 3 → only the cost-3 [Guilmon] is playable (not the
    // cost-7 WarGrowlmon).
    #[test]
    fn on_deletion_plays_guilmon_within_cap() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &GUIL, &WARGROWL, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-079"], false)); // deleted → [On Deletion]
        g.players[0].battle.push(inst(2, &["T-DEL"], false));
        g.players[0].trash = vec!["T-GUIL".into(), "T-WG".into()]; // cap 3 → only Guilmon qualifies
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the ≤cap [Guilmon] is offered");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GUIL")),
            "Guilmon was played from the trash for free"
        );
    }
}
