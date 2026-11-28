//! BT10-080 SkullBaluchimon（スカルバルキモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data,
//! [Undead]/[X-Antibody].
//! Digivolve: Purple Lv.4: cost 3.
//! Effect: When one of your effects trashes this card in your hand, if it's your turn, 1 of your
//!         Digimon may digivolve into 1 purple Digimon card with [Undead] or [Dark Animal] in its
//!         traits from your trash for its digivolution cost.
//!         [When Digivolving] If digivolving from the trash, this Digimon gains "[On Deletion] Delete
//!         1 of your opponent's Digimon." until the end of your opponent's turn.
//! Inherited: (none)
//! Security: (none)
//!
//! Boxes:
//!
//! References: Q2000.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_080::DELETE_PICK;
use crate::decision::prompt::catalog::bt10_080::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt10_080::SOURCE_PICK;
use crate::decision::prompt::catalog::bt10_080::TARGET_PICK;

/// The trash slots `source` may digivolve into — the engine's own enumeration, narrowed to the
/// purple [Undead]/[Dark Animal] cards this effect names.
fn eligible_trash_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt10_080::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_colors().contains(&Color::Purple)
                && (crate::card_query::catalog::bt10_080::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt10_080::TRAIT_EXACT_2.matches(&d))
        },
    )
}

/// M5: when one of YOUR effects trashes THIS card from your hand, on YOUR turn, 1 of your Digimon may
/// digivolve into a purple [Undead]/[Dark Animal] card from the trash for its digivolution cost.
fn self_trashed_digivolve_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "if it's your turn" (Q2000): the effect-trash must be on the controller's own turn.
    if ctx.game.turn() != p {
        return Ok(Outcome::Nothing);
    }
    let pairs: Vec<_> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .flat_map(|source| {
            eligible_trash_slots(ctx, source.clone())
                .into_iter()
                .map(move |index| (index, source.clone()))
        })
        .collect();
    if pairs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some((trash_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            payment: Payment::PrintedCost { discount: 0 },
            requirements: crate::effect_evolution::catalog::bt10_080::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Digivolving]`: if digivolving FROM THE TRASH (M8 `Event::Digivolved.from_trash`), grant
/// this Digimon the timed `[On Deletion]` body until the end of the opponent's turn.
fn when_digivolving_grant_if_from_trash(ctx: &Ctx) -> RunResult {
    let Event::Digivolved { from_trash, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !from_trash {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![me],
        source: "BT10-080".to_string(),
        effect_idx: 2, // the granted [On Deletion] body below
        expires: Duration::UntilNextTurn,
    }]))
}

/// effect[2] GRANTED `[On Deletion]`: delete 1 of your opponent's Digimon.
fn granted_on_deletion_delete(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-080",
    name: "スカルバルキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If digivolving from the trash, this Digimon gains \"[On Deletion] Delete 1 of your opponent's Digimon.\" until the end of your opponent's turn.",
                "【進化時】トラッシュから進化していたとき、次の相手のターン終了まで、このデジモンは「【消滅時】相手のデジモン1体を消滅させる。」の効果を得る。",
                "【進化時】從廢卡區中進化時，在下一個對方回合結束前，此數碼寶貝獲得「【消滅時】消滅對方1隻數碼寶貝」的效果。",
                "【进化时】当从废弃区中进化时，直到下个对方的回合结束为止，此数码宝贝获得“【消灭时】消灭对方的1只数码宝贝。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻數碼寶貝",
                "【消灭时】消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your effects trashes this card in your hand, if it's your turn, 1 of your Digimon may digivolve into 1 purple Digimon card with [Undead] or [Dark Animal] in its traits from your trash for its digivolution cost.",
                "自分の効果でこのカードが手札から破棄されたとき、自分のターンなら、自分のデジモン1体をトラッシュの特徴に「アンデッド型」か「魔獣型」を持つ紫のデジモンカード1枚に進化コストを支払って進化できる。",
                "因我方的效果而使這張卡片從手牌中被廢除時，若是我方回合，我方1隻數碼寶貝可以耗費進化消耗值進化成廢卡區中1張擁有「不死型」或「魔獸型」特徵的紫色數碼寶貝卡。",
                "当此卡牌因我方的效果从手牌中被丢弃时，若是我方的回合，可以支付费用将我方1只数码宝贝进化成废弃区中1张拥有“不死型”或“魔兽型”特征的紫色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_digivolve_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_grant_if_from_trash(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.4 source whose printed line accepts to digivolve into SkullBaluchimon (Purple Lv.4
    // line, cost 3).
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p0 `[Main]` Digimon whose effect trashes hand index 0 (an EFFECT hand-trash → fires the M5
    // self-in-hand reactor on the just-trashed SkullBaluchimon).
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    #[test]
    fn real_cards_choose_another_trash_target_and_compatible_source_in_one_window() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt9_076::CARD,
            &crate::cards::card_bt6_073::CARD,
            &crate::cards::card_bt3_079::CARD,
            &crate::cards::card_bt6_078::CARD,
            &crate::cards::card_bt3_082::CARD,
            &crate::cards::card_bt1_016::CARD,
            &crate::cards::card_bt1_023::CARD,
        ]);
        for (source_card, target_card, cost) in [
            ("BT6-073", "BT6-078", 3), // Purple Lv.4 into an Undead.
            ("BT3-079", "BT3-082", 2), // Purple Lv.3 into a Dark Animal; cannot reach BT10-080.
        ] {
            for decline in [false, true] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 4;
                g.memory = 10;
                g.next_iid = 50;
                g.players[0].battle.push(inst(1, &[source_card]));
                g.players[0].battle.push(inst(2, &["BT1-016"])); // A wrong-color source.
                g.players[0].hand = vec!["BT9-076".into(), "BT10-080".into()];
                g.players[0].deck = vec!["BT3-079".into(); 3];
                g.players[0].trash = vec![
                    "BT6-078".into(),
                    "BT3-082".into(),
                    "BT1-023".into(), // Undead, but red (even though iid 2 meets its line).
                    "BT9-076".into(), // Purple and reachable from Lv.4, but the wrong trait.
                ];
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
                let mut evolution_windows = 0;
                for _ in 0..30 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    let kind = e
                        .decision()
                        .expect("decision")
                        .kind
                        .selection_kind()
                        .clone();
                    r = match kind {
                        DecisionKind::ChooseCards { options, .. } => {
                            let skull = options
                                .iter()
                                .position(|c| c == "BT10-080")
                                .expect("Maycrackmon can trash SkullBaluchimon");
                            e.answer_choice(Answer::Indices(vec![skull]))
                        }
                        DecisionKind::ChooseGrouped {
                            options,
                            locations,
                            zones,
                            ..
                        } => {
                            evolution_windows += 1;
                            assert!(crate::card_test_choices::has_offered_selection(&e));
                            let trash_cards: Vec<_> = options
                                .iter()
                                .zip(&zones)
                                .filter(|(_, zone)| **zone == CardZone::Trash)
                                .map(|(card, _)| card.as_str())
                                .collect();
                            assert!(trash_cards.contains(&target_card));
                            assert!(
                                !trash_cards.contains(&"BT1-023"),
                                "the effect requires purple"
                            );
                            assert!(
                                !trash_cards.contains(&"BT9-076"),
                                "the effect requires either named trait"
                            );
                            let host = locations
                                .iter()
                                .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 1))
                                .expect("compatible source");
                            assert!(
                                locations.iter().flatten().all(|loc| loc.iid == 1),
                                "only sources with an eligible target are offered"
                            );
                            if source_card == "BT3-079" {
                                assert_eq!(
                                    trash_cards,
                                    ["BT3-082"],
                                    "printed levels remain mandatory"
                                );
                            }
                            if decline {
                                e.answer_choice(Answer::Bool(false))
                            } else {
                                let target = options.iter().position(|c| c == target_card).unwrap();
                                e.answer_choice(Answer::Indices(vec![target, host]))
                            }
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        other => panic!("unexpected decision: {other:?}"),
                    };
                }
                assert_eq!(r, StepResult::Idle);
                assert_eq!(
                    evolution_windows, 1,
                    "one optional composition selects both roles"
                );
                assert_eq!(
                    e.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .stack_top()
                        .map(String::as_str),
                    Some(if decline { source_card } else { target_card })
                );
                assert_eq!(e.committed().memory, 4 - if decline { 0 } else { cost });
                assert!(
                    e.committed().players[0]
                        .trash
                        .iter()
                        .any(|c| c == "BT10-080"),
                    "the triggering card need not be the target"
                );
            }
        }
    }

    // Q2000: a friendly effect trashes SkullBaluchimon from hand on your turn → digivolve a source
    // into it from the trash for its line cost (3); from-trash → it gains the granted [On Deletion].
    #[test]
    fn self_trash_then_digivolve_from_trash_and_grant_on_deletion() {
        let reg = Registry::new(vec![&CARD, &SRC4, &TRASHER, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the digivolve source (purple Lv.4)
        g.players[0].battle.push(inst(2, &["T-TRSH"])); // the [Main] trasher
        g.players[0].hand = vec!["BT10-080".into()]; // SkullBaluchimon in hand (effect-trashed)
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"])); // an opponent Digimon (for the granted delete)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The source (iid 1) digivolved into SkullBaluchimon (its top is now BT10-080).
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("BT10-080"),
            "the source digivolved into SkullBaluchimon from the trash"
        );
        // The granted [On Deletion] is installed (an `installed` entry pointing at effect_idx 2).
        assert!(
            src.installed()
                .iter()
                .any(|i| i.source == "BT10-080" && i.effect_idx == 2),
            "the from-trash digivolve granted the timed [On Deletion]"
        );
    }

    // Q1740: "for its digivolution cost" is not "ignoring the digivolution requirements". With no
    // source the purple Lv.4 line accepts there is nothing to ask about — no gate, nothing paid.
    #[test]
    fn no_source_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // blue Lv.3 — the purple Lv.4 line refuses it
        g.players[0].battle.push(inst(2, &["T-TRSH"])); // blue Lv.4 — refused as well
        g.players[0].hand = vec!["BT10-080".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_gate, "no source can digivolve into it → no gate");
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), ["T-FILL"]);
        assert_eq!(c.players[0].trash, ["BT10-080"]);
        assert_eq!(c.memory, 10);
    }

    // With a candidate on the board the gate IS asked, and the source pick offers only the Digimon
    // the purple Lv.4 line accepts — the blue Lv.3 beside it is not a legal source.
    #[test]
    fn the_source_pick_offers_only_the_digimon_the_line_accepts() {
        let reg = Registry::new(vec![&CARD, &SRC4, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // purple Lv.4 — accepted
        g.players[0].battle.push(inst(3, &["T-FILL"])); // blue Lv.3 — refused
        g.players[0].battle.push(inst(2, &["T-TRSH"]));
        g.players[0].hand = vec!["BT10-080".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<crate::Iid>> = None;
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { ref locations, .. } => {
                    offered = Some(locations.iter().flatten().map(|loc| loc.iid).collect());
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = Some(options.clone());
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(offered, Some(vec![1]), "only the purple Lv.4 is a source");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT10-080"),
        );
    }

    // effect[2] granted `[On Deletion]`: with the granted box already installed (as the from-trash
    // digivolve would have left it), deleting the carrier fires it — deleting 1 opponent Digimon.
    #[test]
    fn granted_on_deletion_deletes_opponent_digimon() {
        static DEL80: CardDef = CardDef {
            number: "T-DEL80",
            name: "Delmon80",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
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
        let reg = Registry::new(vec![&CARD, &DEL80, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        let mut carrier = inst(1, &["BT10-080"]);
        carrier.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "BT10-080".to_string(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
            granter: None,
            granted_source: None,
        });
        g.players[0].battle.push(carrier);
        g.players[0].battle.push(inst(2, &["T-DEL80"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier itself was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the granted [On Deletion] deleted the opponent's Digimon"
        );
    }
}
