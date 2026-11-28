//! BT11-082 Tuwarmon（ツワーモン） — Purple/Black Digimon, Lv.4, DP 6000, play cost 7, Champion, [Mutant]/
//! [Bagra Army]/[Twilight], Virus.
//! Digivolve: Purple/Black Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [Damemon]
//!         ＜Decoy ([Bagra Army])＞ (When one of your other Digimon with [Bagra Army] in its traits
//!         would be deleted by an opponent's effect, you may delete this Digimon to prevent that
//!         deletion.)
//!         [All Turns] All of your [Yuu Amano] can't be deleted.
//!         [On Deletion] You may play 1 [Damemon] from your trash suspended without paying the cost.
//! Inherited: [Opponent's Turn] When an effect trashes this card from digivolution cards, gain 1
//!            memory.
//! Security: (none)
//!
//! Q&A references: Q2106.

use crate::card_query::catalog::bt11_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_082::PLAY_DAMEMON_GATE;
use crate::decision::prompt::catalog::bt11_082::PLAY_DAMEMON_PICK;

/// "1 [Damemon]" — a Digimon named [Damemon] (alias-aware).
fn damemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_DAMEMON.matches(&d)
}

/// "your [Yuu Amano]" — any controller card whose top name contains [Yuu Amano].
fn yuu_amano_card(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
}

fn on_deletion_play_damemon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(damemon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_DAMEMON_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_DAMEMON_PICK),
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
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() == owner {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: owner,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-082",
    name: "ツワーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Damemon] (named source line).
        DigivolveReq {
            name_exact: Some("ダメモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MUTANT,
        crate::TypeTrait::BAGRA_ARMY,
        crate::TypeTrait::TWILIGHT,
    ],
    properties: &[Property::Decoy {
        colors: &[],
        traits: &["バグラ軍"],
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an effect trashes this card from digivolution cards, gain 1 memory.",
                "【相手のターン】このカードが効果で進化元から破棄されたとき、メモリー+1。",
                "【對方回合】此張卡片因效果而從進化元中被廢除時，記憶體+1。",
                "【对方的回合】当此卡牌因效果而从进化源中被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Damemon] from your trash suspended without paying the cost.",
                "【消滅時】自分のトラッシュから、「ダメモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】從我方廢卡區中，1張「不行獸」不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用以休息状态登场1张“不行兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_damemon(ctx),
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_trashed_gain_memory(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [All Turns] all of your [Yuu Amano] can't be deleted.
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(yuu_amano_card),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::Deletion)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DAMEMON: CardDef = CardDef {
        number: "T-DAME",
        name: "ダメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static YUU: CardDef = CardDef {
        number: "T-YUU",
        name: "天野ユウ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_BAGRA: CardDef = CardDef {
        number: "T-OB",
        name: "Otherバグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: your [Yuu Amano] gets Immunity::Deletion; a non-[Yuu Amano] card does not.
    #[test]
    fn yuu_amano_cannot_be_deleted() {
        let reg = Registry::new(vec![&CARD, &YUU, &OTHER_BAGRA]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-082"], false)); // Tuwarmon
        g.players[0].battle.push(inst(2, &["T-YUU"], false)); // a [Yuu Amano] Tamer
        g.players[0].battle.push(inst(3, &["T-OB"], false)); // a non-[Yuu Amano] card
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 2, false, true);
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 3, false, false);
        let immune = Modifier::Immune(Immunity::Deletion);
        assert!(
            crate::collect_modifiers(&g, &reg, 2).contains(&immune),
            "[Yuu Amano] can't be deleted"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 3).contains(&immune),
            "a non-[Yuu Amano] is not protected"
        );
    }

    // The named special digivolve line "[Digivolve] 1 from [Damemon]" is present (cost 1, no colour).
    #[test]
    fn damemon_special_digivolve_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ダメモン") && r.cost == 1),
            "a [Digivolve] 1 from [Damemon] named line"
        );
        // and the 2-colour printed line = two single-colour OR lines.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
    }

    // ＜Decoy ([Bagra Army])＞ is a printed icon → has_keyword sees it.
    #[test]
    fn has_decoy_icon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT11-082"], false));
        assert!(
            crate::has_keyword(
                &g,
                &reg,
                1,
                Property::Decoy {
                    colors: &[],
                    traits: &["バグラ軍"]
                }
            ),
            "printed ＜Decoy ([Bagra Army])＞"
        );
    }

    // [On Deletion]: a deleted Tuwarmon may play a [Damemon] from trash suspended for free.
    #[test]
    fn on_deletion_plays_damemon_suspended() {
        // A p1 [Main] Digimon whose effect deletes p0's Tuwarmon (iid 1).
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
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
        let reg = Registry::new(vec![&CARD, &DAMEMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's Tuwarmon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-082"], false));
        g.players[0].trash = vec!["T-DAME".into()];
        g.players[1].battle.push(inst(2, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let dame = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DAME"));
        assert!(dame.is_some(), "a [Damemon] was played from trash");
        assert!(dame.unwrap().suspended, "it entered SUSPENDED");
    }

    // inherited [Opponent's Turn] `When::ThisDigivolutionCardTrashed` (M1): buried under a host;
    // an EFFECT deletes the whole stack on the OWNER's opponent's turn → gain 1 memory.
    #[test]
    fn inherited_gains_memory_when_trashed_by_effect_on_opponents_turn() {
        static HOST82: CardDef = CardDef {
            number: "T-HOST82",
            name: "Hostmon82",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static DEL82: CardDef = CardDef {
            number: "T-DEL82",
            name: "Delmon82",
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid: ctx.game.test_reference(1),
                                count: Declared::Fixed(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST82, &DEL82]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-082", "T-HOST82"], false));
        g.players[1].battle.push(inst(9, &["T-DEL82"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].trash.iter().any(|x| x == "BT11-082"));
        assert_eq!(c.memory, 1, "p0 gained 1 memory");
    }
}
