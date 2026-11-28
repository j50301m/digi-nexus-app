//! BT16-078 Pharaohmon（ファラオモン） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Wizard].
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: [On Play] [When Digivolving] Delete 1 level 4 or lower Digimon.
//!         [Your Turn] [Once Per Turn] When an effect deletes another Digimon, you may play 1 level 5
//!           or lower Digimon card with the [Undead] or [Dark Animal] trait from your trash without
//!           paying the cost.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2665 — the `[On Play]`/`[When Digivolving]` delete is MANDATORY; you can't choose to skip it
//!   even if the only level-4-or-lower Digimon is your own.
//!
//! - effect[0]/[1] same body (`[On Play]` + `[When Digivolving]`): delete 1 ANY-side level-4-or-lower
//!   Digimon (mandatory labeled pick, Q2665 — no yes/no gate; empty candidate set ⇒ nothing).
//!
//! References: Q85, §16-34.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_078::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_078::PLAY_GATE;

fn on_play_delete_le4(ctx: &Ctx) -> RunResult {
    // "Delete 1 level 4 or lower Digimon" — ANY side (Q2665 mandatory, even your own).
    let targets = ctx.all_digimons(Filter::any_digimon().max_level(4));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

/// ≤Lv5 [Undead]/[Dark Animal] Digimon — the trash play-target predicate.
fn undead_or_dark_animal_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::bt16_078::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt16_078::TRAIT_EXACT_2.matches(&d))
}

fn on_effect_deletes_another(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.cause.is_effect()
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], undead_or_dark_animal_le5, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT16-078",
    name: "ファラオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 level 4 or lower Digimon.",
                "【登場時】【進化時】Lv.4以下のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】消灭1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When an effect deletes another Digimon, you may play 1 level 5 or lower Digimon card with the [Undead] or [Dark Animal] trait from your trash without paying the cost.",
                "【自分のターン】[ターンに1回]効果で他のデジモンが消滅したとき、自分のトラッシュから、特徴に「アンデッド型」/「魔獣型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］其他數碼寶貝因效果消滅時，從我方廢卡區中，1張擁有「不死型」/「魔獸型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当其它的数码宝贝因效果而被消灭时，可以从我方的废弃区中，不支付费用登场1张拥有“不死型”/“魔兽型”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_delete_le4(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_delete_le4(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_effect_deletes_another(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A ≤Lv5 [Undead] Digimon in trash for the [Your Turn] play.
    static UNDEAD5: CardDef = CardDef {
        number: "T-U5",
        name: "Undead5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] deletes a chosen opponent Digimon by effect (fires OnAnyDeletion).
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
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: delete a ≤Lv4 Digimon (the Lv.6 is NOT a legal target).
    #[test]
    fn when_digivolving_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE4, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT16-078".into()];
        g.players[0].deck = vec!["T-FOE4".into()]; // §8-1-3 draw (any card)
        g.players[1].battle.push(inst(10, &["T-F4"])); // Lv.4 — deletable
        g.players[1].battle.push(inst(11, &["T-F6"])); // Lv.6 — not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 untouched"
        );
    }

    // [Your Turn] OnAnyDeletion: another Digimon deleted by an effect → play a ≤Lv5 [Undead] from trash.
    #[test]
    fn plays_undead_from_trash_on_effect_deletion() {
        let reg = Registry::new(vec![&CARD, &DELETER, &UNDEAD5, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // Pharaohmon on field (top, so its [Your Turn] box is live), the deleter, the victim.
        g.players[0].battle.push(inst(1, &["BT16-078"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["T-U5".into()];
        g.players[1].battle.push(inst(20, &["T-F4"])); // the DELETER targets iid 20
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-U5")),
            "the ≤Lv5 [Undead] was played from trash for free"
        );
    }

    // box0 [On Play]: playing Pharaohmon from hand also deletes a ≤Lv4 Digimon.
    #[test]
    fn on_play_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &FOE4, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-078".into()];
        g.players[1].battle.push(inst(10, &["T-F4"])); // Lv.4 — deletable
        g.players[1].battle.push(inst(11, &["T-F6"])); // Lv.6 — not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 untouched"
        );
    }

    // Card-reader contract: the engine's Overclock label is still effect deletion; DP-0 is not.
    // Existing engine tests exercise the producers. Here each real card consumes the same four
    // event causes, including Keenan's later memory condition after its suspend/draw processing.
    #[test]
    fn effect_deletion_readers_accept_overclock_but_reject_rule_deletion() {
        let cards = [
            &CARD,
            &crate::cards::card_bt16_081::CARD,
            &crate::cards::card_ex4_064::CARD,
            &crate::cards::card_bt5_071::CARD,
            &crate::cards::card_bt17_013::CARD,
            &crate::cards::card_bt17_068::CARD,
            &crate::cards::card_bt21_100::CARD,
        ];
        let mut definitions = cards.to_vec();
        definitions.extend([
            &UNDEAD5,
            &crate::cards::card_st7_09::CARD,
            &crate::cards::card_ex4_058::CARD,
            &crate::cards::card_bt17_070::CARD,
        ]);
        let reg = Registry::new(definitions);
        for card in cards {
            let when = if matches!(card.number, "BT5-071" | "BT17-068") {
                When::OnDeletion
            } else {
                When::OnAnyDeletion
            };
            let effect = card
                .effects
                .iter()
                .find(|effect| effect.when == when)
                .unwrap();
            for (cause, effect_deleted) in [
                (Cause::Effect, true),
                (Cause::Overclock, true),
                (Cause::DpZero, false),
                (Cause::Battle, false),
            ] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 5;
                let self_iid = if when == When::OnDeletion {
                    None
                } else {
                    Some(1)
                };
                if self_iid.is_some() {
                    let stack = if card.number == "BT17-013" {
                        vec![card.number, "ST7-09"]
                    } else {
                        vec![card.number]
                    };
                    let mut host = inst(1, &stack);
                    if card.number == "BT21-100" {
                        host = host.with_effect_placement();
                    }
                    host.suspended = card.number == "BT17-013";
                    g.players[0].battle.push(host);
                }
                g.players[0].trash = vec!["T-U5".into(), "BT17-070".into()];
                g.players[0].deck = vec!["T-U5".into()];
                let owner = usize::from(card.number == "BT17-013");
                let top = if when == When::OnDeletion {
                    card.number
                } else {
                    "EX4-058"
                };
                g.players[owner].battle.push(inst(9, &[top]));
                let facts = crate::state::CardAtEvent::capture(&g, &reg, 9);
                assert!(facts.is_some());
                g.players[owner].battle.retain(|instance| instance.iid != 9);
                let answers = [match card.number {
                    "BT16-078" | "BT17-068" => {
                        Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))
                    }
                    "EX4-064" | "BT21-100" => Answer::Optional(Some(Box::new(Answer::Bool(true)))),
                    _ => Answer::Bool(true),
                }];
                let ctx = (Ctx::test_new(
                    &g,
                    &reg,
                    self_iid,
                    Some(card.number.into()),
                    0,
                    crate::LiveEvent::Deleted {
                        members: vec![crate::DeletionData {
                            battle_opponent: None,
                            iid: 9,
                            owner,
                            top: top.into(),
                            cause,
                            had_digivolution: false,
                            digivolution_cards: Vec::new(),
                            facts,
                            by: None,
                        }],
                    },
                    when,
                    None,
                    None,
                    None,
                    &answers,
                    0,
                ))
                .test_activation();
                let outcome = effect
                    .test_run(&ctx)
                    .expect("script supplies the optional gate and card pick");
                let ops = flatten_paid(&ctx, outcome);
                let benefited = match card.number {
                    "BT16-078" | "BT17-068" => ops
                        .iter()
                        .any(|op| matches!(op, crate::OpData::PlayCardFromZone { .. })),
                    "BT16-081" => ops
                        .iter()
                        .any(|op| matches!(op, crate::OpData::TrashSecurityTop { n: 1, .. })),
                    "BT5-071" | "EX4-064" => ops
                        .iter()
                        .any(|op| matches!(op, crate::OpData::GainMemory { delta: 1, .. })),
                    "BT17-013" => ops
                        .iter()
                        .any(|op| matches!(op, crate::OpData::Unsuspend { iid: 1 })),
                    "BT21-100" => ops
                        .iter()
                        .any(|op| matches!(op, crate::OpData::TrashOptionInBattle { iid: 1 })),
                    _ => unreachable!(),
                };
                assert_eq!(benefited, effect_deleted, "{} / {cause:?}", card.number);
                if card.number == "EX4-064" {
                    assert!(
                        ops.iter()
                            .any(|op| matches!(op, crate::OpData::Draw { n: 1, .. })),
                        "Keenan still draws after a battle or DP-0 deletion"
                    );
                }
            }
        }
    }
}
