//! EX1-062 SkullGreymon（スカルグレイモン） — Digimon / Purple / Lv.5 / DP 8000 / play cost 8 / Ultimate / Virus /
//!   [Undead].
//! Digivolve: Purple OR Red Lv.4: Cost 3.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [End of Attack] Delete this Digimon.
//!         [On Deletion] You may play 1 [Agumon] from your trash suspended without paying its memory
//!         cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q3247, Q3248, §11-6, §15-4-4.

use crate::card_query::catalog::ex1_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_062::PLAY_GATE;
use crate::decision::prompt::catalog::ex1_062::PLAY_PICK;

/// `[End of Attack]`: delete this Digimon (itself).
fn end_of_attack_delete_self(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: me }]))
}

/// `[On Deletion]`: optionally play 1 exactly-[Agumon] card from the trash, suspended + free.
fn on_deletion_play_agumon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Q3248: EXACT name "アグモン" only (alias-aware `name_is`) — not "Agumon Expert" etc.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_AGUMON.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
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
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true, // [On Play] effects are NOT suppressed by this text
            then_grant: None,
            enters_suspended: true, // "suspended"
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-062",
    name: "スカルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    // "Purple・Red Lv.4: 3" = two single-colour OR-lines (the recurring dual-colour convention).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] Delete this Digimon.",
                "【アタック終了時】このデジモンを消滅させる。",
                "【攻擊結束時】消滅此數碼寶貝。",
                "【攻击结束时】消灭此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Agumon] from your trash suspended without paying its memory cost.",
                "【消滅時】自分のトラッシュから、「アグモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】從我方廢卡區中，1張「亞古獸」不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用以休息状态登场1张“亚古兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_delete_self(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_agumon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // NOT exactly "アグモン" (Q3248 — must be excluded).
    static AGUMON_EXPERT: CardDef = CardDef {
        number: "T-AGUX",
        name: "アグモン博士",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A weak security Digimon so attacking the player doesn't end the game (SkullGreymon wins the
    // §13-1-8-3 security battle and the attack proceeds to its [End of Attack]).
    static SECFILL: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Prints ＜Security Attack +1＞.
    #[test]
    fn prints_security_attack() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-062"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    // [End of Attack] deletes SkullGreymon itself; its [On Deletion] then plays an exact [Agumon]
    // from the trash suspended + free (Agumon Expert is NOT eligible, Q3248).
    #[test]
    fn attack_deletes_self_then_plays_agumon_from_trash() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &AGUMON_EXPERT, &SECFILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-062"]));
        g.players[1].security = vec![
            SecCard::down("T-SEC".into()),
            SecCard::down("T-SEC".into()),
            SecCard::down("T-SEC".into()),
        ]; // survive the attack (no game end)
        // Trash: an eligible exact Agumon + an ineligible "Agumon Expert".
        g.players[0].trash = vec!["T-AGUX".into(), "T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // SkullGreymon deleted itself at end of attack.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX1-062")),
            "SkullGreymon deleted itself at end of attack"
        );
        // An exact Agumon entered the field, suspended; Agumon Expert stayed in the trash.
        let agumon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-AGU"));
        assert!(
            agumon.is_some(),
            "an exact [Agumon] was played from the trash"
        );
        assert!(
            agumon.is_some_and(|i| i.suspended),
            "the played Agumon entered suspended"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-AGUX"),
            "Agumon Expert stays in trash (Q3248 exact name)"
        );
    }

    // [On Deletion] declined: nothing is played from the trash.
    #[test]
    fn on_deletion_declined_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &SECFILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-062"]));
        g.players[1].security = vec![
            SecCard::down("T-SEC".into()),
            SecCard::down("T-SEC".into()),
            SecCard::down("T-SEC".into()),
        ]; // survive the attack (no game end)
        g.players[0].trash = vec!["T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AGU")),
            "declined: no Agumon played"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-AGU"),
            "Agumon stays in trash"
        );
    }
}
