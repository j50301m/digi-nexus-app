//! BT22-084 Nokia Shiramine（白峰ノキア） — Tamer / Red·Blue / play cost 5 / [CS].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Start of Your Main Phase] [On Play] If you have 1 or fewer Digimon, you may play 1 [Agumon] or
//!     [Gabumon] from your hand without paying the cost.
//!   [All Turns] All your Digimon with [Greymon], [Garurumon] or [Omnimon] in their names get +1000
//!     DP.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A for this card)

use crate::card_query::catalog::bt22_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_084::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_084::PLAY_PICK;

/// `[Start of Your Turn]`: if memory ≤2, set it to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) <= 2 {
        Ok(Outcome::Sequence(vec![Op::SetMemory {
            player: ctx.controller,
            value: 3,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

/// `[Start of Your Main Phase]`/`[On Play]`: if ≤1 Digimon, play 1 [Agumon]/[Gabumon] from hand free.
fn play_agumon_or_gabumon(ctx: &ActivationCtx) -> RunResult {
    if ctx.all_digimons(Filter::your_digimon()).len() > 1 {
        return Ok(Outcome::Nothing); // "if you have 1 or fewer Digimon"
    }
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                query::NAME_EXACT_AGUMON.matches(&d) || query::NAME_EXACT_GABUMON.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns]` persistent: +1000 DP to your Digimon with [Greymon]/[Garurumon]/[Omnimon] in name.
fn greymon_garurumon_omnimon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
        || d.matches_name(&query::PRINTED_2)
        || d.matches_name(&query::PRINTED_3)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-084",
    name: "白峰ノキア",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Blue],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::CS],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(greymon_garurumon_omnimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] If you have 1 or fewer Digimon, you may play 1 [Agumon] or [Gabumon] from your hand without paying the cost.",
                "【自分のメインフェイズ開始時】【登場時】自分のデジモンが1体以下なら、自分の手札から、「アグモン」/「ガブモン」1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】【登場時】若我方數碼寶貝在1隻以下，從我方手牌中，1張「亞古獸」/「加布獸」不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】【登场时】若我方场上存在的数码宝贝不多于1只，则可以从我方的手牌中，不支付费用登场1张“亚古兽”/“加布兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_agumon_or_gabumon(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_agumon_or_gabumon(ctx),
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
    static GREYMON: CardDef = CardDef {
        number: "T-GRY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: a [Greymon]-name Digimon gets +1000 DP; a non-matching one does not.
    #[test]
    fn persistent_buffs_greymon_names() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-084"]));
        g.players[0].battle.push(inst(2, &["T-GRY"]));
        g.players[0].battle.push(inst(3, &["T-PL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 6000, "Greymon +1000");
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 3, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            4000,
            "Plainmon unaffected"
        );
    }

    // [On Play] with 0 Digimon: play [Agumon] from hand for free.
    #[test]
    fn on_play_plays_agumon_free() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-084".into(), "T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AGU")),
            "Agumon played from hand for free"
        );
    }

    // [Start of Your Turn] with low memory: set to 3.
    #[test]
    fn start_of_turn_sets_memory_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-084"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }

    // [Start of Your Main Phase] (effect index 1) with 0 Digimon: play [Gabumon] from hand for free.
    #[test]
    fn start_of_main_plays_gabumon_free() {
        static GABUMON: CardDef = CardDef {
            number: "T-GAB",
            name: "ガブモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GABUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main triggers [Start of Your Main Phase]
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-084"]));
        g.players[0].hand = vec!["T-GAB".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAB")),
            "Gabumon played from hand for free"
        );
    }

    // [Security] (effect index 3): a checked Nokia is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"])); // attacker
        g.players[0].security = vec!["BT22-084".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-084".to_string()]),
            "Nokia entered the field as a Tamer from security"
        );
    }
}
