//! BT13-094 Kristy Damon（大門知香） — Tamer / Red / play 3
//! [Effect]
//!   [Start of Your Main Phase] If you have a Digimon with [Avian] or [Bird] in one of its traits,
//!     gain 1 memory.
//!   [On Play] 1 of your Digimon gains "[On Deletion] You may play 1 [Biyomon] from your hand or trash
//!     without paying the cost" until the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//! Q&A: none. The grant uses `Op::GrantEffect` (ST14-07 pattern) installing the granted [On Deletion]
//!   body (effect index 3, `ActiveAt::Granted`) onto the chosen Digimon until end of opp turn.

use crate::card_query::catalog::bt13_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_094::BIYOMON_GATE;
use crate::decision::prompt::catalog::bt13_094::GRANT_PICK;

// 「特徴に「鳥」を含む」 — Q3377: the fragment covers 鳥型/ヒナ鳥型/巨鳥型/鳥竜型…
fn avian_or_bird(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
}
fn biyomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

// [Start of Your Main Phase]: if you have an [Avian]/[Bird] Digimon, +1 memory.
fn start_main_gain_memory(ctx: &Ctx) -> RunResult {
    let has = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| avian_or_bird(&d)));
    if !has {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

// [On Play]: grant 1 of your Digimon the [On Deletion] play-Biyomon effect until end of opp turn.
fn on_play_grant(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing); // no Digimon to grant to
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "BT13-094".to_string(),
        effect_idx: 3, // the granted [On Deletion] body below
        expires: until_their_turn_end(ctx),
    }]))
}

// The GRANTED [On Deletion] body (ActiveAt::Granted — only fires once installed).
fn granted_on_deletion_biyomon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], biyomon, &BIYOMON_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-094",
    name: "大門知香",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Digimon with [Avian] or [Bird] in one of its traits, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「鳥」を含む自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方含有「鳥」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在特征中包含“鸟”的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] 1 of your Digimon gains \"[On Deletion] You may play 1 [Biyomon] from your hand or trash without paying the cost\" until the end of your opponent's turn.",
                "【登場時】次の相手のターン終了まで、自分のデジモン1体は「【消滅時】自分の手札かトラッシュから、「ピヨモン」1枚をコストを支払わずに登場できる。」の効果を得る。",
                "【登場時】在下一個對方回合結束前，我方1隻數碼寶貝獲得「【消滅時】從我方的手牌或廢卡區中，1張「比丘獸」不需耗費消耗值即可登場。」的效果。",
                "【登场时】直到下个对方的回合结束为止，我方的1只数码宝贝获得“【消灭时】可以从我方的手牌或废弃区中，不支付费用登场1张“比丘兽”。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[3],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Biyomon] from your hand or trash without paying the cost",
                "【消滅時】自分の手札かトラッシュから、「ピヨモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方的手牌或廢卡區中，1張「比丘獸」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌或废弃区中，不支付费用登场1张“比丘兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_gain_memory(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_grant(ctx),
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
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_biyomon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIRD: CardDef = CardDef {
        number: "T-BIRD",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIYO: CardDef = CardDef {
        number: "T-BIYO",
        name: "ピヨモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: with a [Bird] Digimon → +1 memory.
    #[test]
    fn start_main_gains_memory_with_bird() {
        let reg = Registry::new(vec![&CARD, &BIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-094"]));
        g.players[0].battle.push(inst(2, &["T-BIRD"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_ne!(r, StepResult::AwaitDecision);
        assert_eq!(crate::memory_from(e.committed(), 0), 1, "+1 memory");
    }

    // [On Play]: grant a Digimon the play-Biyomon [On Deletion]; deleting it plays Biyomon from trash.
    #[test]
    fn on_play_grant_then_deletion_plays_biyomon() {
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN, &BIYO, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-PLAIN"])); // the grant recipient
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        g.players[0].hand = vec!["BT13-094".into()];
        g.players[0].trash = vec!["T-BIYO".into()];
        let mut e = Engine::new(g, &reg);
        // Play Kristy → grant the [On Deletion] to the Plainmon (iid 2).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .installed()
                .iter()
                .any(|i| i.source == "BT13-094" && i.effect_idx == 3)
        );
        // Now delete the Plainmon → its granted [On Deletion] plays Biyomon for free.
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIYO")),
            "Biyomon played from trash via the granted [On Deletion]"
        );
    }

    // [Security]: play the Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].security = vec![SecCard::down("BT13-094".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-094"))
        );
    }
}
