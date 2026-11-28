//! BT9-079 GranDracmon（グランドラクモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Dark Animal], Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: [When Digivolving] You may play 1 purple level 3 Digimon card from your trash without
//!         paying its memory cost.
//!         [End of Attack][Once Per Turn] You may digivolve 1 of your other Digimon into a Digimon
//!         card with [Undead] or [Dark Animal] in its traits from your trash without paying its
//!         memory cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_079::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt9_079::TARGET_PICK;
use crate::decision::prompt::catalog::bt9_079::TRASH_PICK;

/// "1 purple level 3 Digimon card" (the trash-play predicate).
fn purple_level3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Purple)
        && d.printed_level().equal_to(3)
}

/// "[Undead] or [Dark Animal] in its traits" (the §A7 rule-trait view).
fn undead_or_dark_animal(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt9_079::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt9_079::TRAIT_EXACT_2.matches(&d)
}

fn when_digivolving_play_purple_lv3(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_level3_digimon, &PLAY_GATE)
}

use crate::decision::prompt::catalog::bt9_079::PLAY_GATE;

/// The trash slots `target` may digivolve into (Q1872: the requirements are NOT ignored).
fn eligible_trash_slots(ctx: &Ctx, target: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &target,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt9_079::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| undead_or_dark_animal(d),
    )
}

fn end_of_attack_digivolve_other_from_trash(ctx: &ActivationCtx) -> RunResult {
    let me = ctx.self_iid.clone();
    // "1 of your OTHER Digimon" — exclude self, and offer only those with an accepting trash card
    // (so the chosen target always has a pick).
    let targets: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(me))
        .into_iter()
        .filter(|t| !eligible_trash_slots(ctx, t.clone()).is_empty())
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let compatible: Vec<_> = targets
            .iter()
            .flat_map(|source| {
                eligible_trash_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, target)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &compatible,
            &TRASH_PICK,
            &TARGET_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target,
            trash_index,
            payment: Payment::WithoutPaying, // "without paying its memory cost"
            requirements: crate::effect_evolution::catalog::bt9_079::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-079",
    name: "グランドラクモン",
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
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 purple level 3 Digimon card from your trash without paying its memory cost.",
                "【進化時】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] You may digivolve 1 of your other Digimon into a Digimon card with [Undead] or [Dark Animal] in its traits from your trash without paying its memory cost.",
                "【アタック終了時】[ターンに1回]他の自分のデジモン1体を、自分のトラッシュの特徴に「アンデッド型」か「魔獣型」を持つデジモンカード1枚にコストを支払わずに進化できる。",
                "【攻擊結束時】［每回合1次］我方1隻其他的數碼寶貝，不需耗費消耗值即可進化成我方廢卡區中1張擁有「不死型」或「魔獸型」特徵的數碼寶貝卡。",
                "【攻击结束时】[每回合1次]可以不支付费用将我方另1只数码宝贝进化成我方废弃区中1张拥有“不死型”或“魔兽型”特征的数码宝贝卡牌。",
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
                run: |ctx| when_digivolving_play_purple_lv3(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack_digivolve_other_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Another of your Digimon, a Lv.4 the End-of-Attack box can digivolve from trash.
    static OTHER4: CardDef = CardDef {
        number: "T-O4",
        name: "Otherfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An [Undead] Lv.5 in trash that accepts a Lv.4 source for cost 4 (digivolve target).
    static UNDEAD5: CardDef = CardDef {
        number: "T-U5",
        name: "Undeadfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::UNDEAD],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: play a purple Lv.3 Digimon from the trash for free.
    #[test]
    fn digivolving_plays_purple_lv3_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE5, &PURPLE3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"])); // Lv.5 base
        g.players[0].hand = vec!["BT9-079".into()];
        g.players[0].trash = vec!["T-P3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the purple Lv.3 was played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-P3"),
            "it left the trash"
        );
    }

    // [End of Attack]: digivolve another Lv.4 Digimon into an [Undead] Lv.5 trash card for free.
    #[test]
    fn end_of_attack_digivolves_other_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &OTHER4, &UNDEAD5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT9-079"])); // GranDracmon (the attacker)
        g.players[0].battle.push(inst(2, &["T-O4"])); // another Lv.4 Digimon (the digivolve target)
        g.players[0].trash = vec!["T-U5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the other Lv.4
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the trash Undead
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-U5"),
            "the other Digimon digivolved into the trash [Undead] card"
        );
        // Free (cost 0): the only memory change is the §8-1-3 draw (none) — no cost paid.
        assert_eq!(
            crate::memory_from(c, 0),
            before,
            "the trash digivolve was free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-U5"),
            "the trash card was consumed"
        );
    }

    // Q1740: "without paying its memory cost" waives the payment, not the requirements. An
    // [Undead] trash card whose only line wants a GREEN Lv.4 refuses the purple Lv.4, so no target
    // qualifies and the gate is never offered.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        static UNDEAD5_GREEN_LINE: CardDef = CardDef {
            number: "T-U5G",
            name: "Undeadgreenmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::UNDEAD],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(4),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER4, &UNDEAD5_GREEN_LINE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT9-079"]));
        g.players[0].battle.push(inst(2, &["T-O4"]));
        g.players[0].trash = vec!["T-U5G".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(!saw_gate, "no accepting trash card → no gate is offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-O4".to_string()]),
            "the stack is unchanged"
        );
        assert_eq!(
            c.players[0].trash,
            ["T-U5G"],
            "the card stayed in the trash"
        );
        assert_eq!(crate::memory_from(c, 0), before, "nothing was paid");
    }
}
