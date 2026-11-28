//! BT24-080 Megidramon（メギドラモン） — Digimon / Purple / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Evil Dragon]/[Four Great Dragons] / (Rule) Name: Also treated as [ChaosGallantmon].
//! Digivolve: Purple Lv.5: Cost 5.
//! [Effect]
//!   {Trash} [End of Your Turn] If you have 4 or fewer cards in your hand, 1 of your
//!     [Dark Dragon] or [Evil Dragon] trait Digimon may digivolve into this card without paying
//!     the cost.
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] [On Deletion] Delete all of your opponent's lowest level
//!     Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5661 — a {Trash} effect triggers/activates only while its card is in the trash.
//!   Q5662 — with 2 trash copies triggering simultaneously, the hand ≤ 4 gate is re-checked at
//!   EACH copy's actual activation (the digivolve bonus draw can close the 2nd copy's gate).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_080::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt24_080::DIGIVOLVE_HOST_PICK;

/// "[Dark Dragon] or [Evil Dragon] trait" — the trash-digivolve host predicate.
fn dark_or_evil_dragon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_080::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_080::TRAIT_EXACT_2.matches(&d)
}

/// `{Trash}[End of Your Turn]`: hand ≤ 4 → 1 of your [Dark Dragon]/[Evil Dragon] Digimon may
/// digivolve into THIS trash copy for free.
fn trash_end_of_turn(ctx: &ActivationCtx) -> RunResult {
    // [End of YOUR Turn] — EndOfTurn is dispatched to the turn player only; defensive re-gate.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // Q5662: the hand gate is re-read at THIS copy's actual activation.
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    // Q5661: this copy must still be in the trash when it acts.
    let Some(trash_index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    // Q1740: "without paying the cost" waives the price, not the printed lines — so only a
    // [Dark Dragon]/[Evil Dragon] a line of this card accepts is a host.
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| dark_or_evil_dragon(&d))
                && ctx
                    .effect_digivolve_candidates(
                        iid,
                        CardZone::Trash,
                        &crate::effect_evolution::catalog::bt24_080::RESPECT.mode(),
                        LineScope::PrintedRequirements,
                        None,
                        &|d| d.printed_card_type() == CardType::Digimon,
                    )
                    .contains(&trash_index)
        })
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &DIGIVOLVE_HOST_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // "Without paying the cost" waives the price only — the printed line still has to hold (Q1740).
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target,
            trash_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt24_080::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[On Play]`/`[When Digivolving]`/`[On Deletion]`: delete ALL of the opponent's lowest-level
/// Digimon (mass — no pick).
fn delete_all_lowest_level(ctx: &Ctx) -> RunResult {
    let with_levels: Vec<(Iid, CardNumber<u8>)> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .map(|iid| {
            (
                iid.clone(),
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level()),
            )
        })
        .collect();
    let min = CardNumber::lowest(with_levels.iter().map(|(_, l)| *l));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(
        Simultaneous::Delete {
            targets: with_levels
                .into_iter()
                .filter(|(_, l)| *l == min)
                .map(|(iid, _)| iid)
                .collect(),
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-080",
    name: "メギドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::EVIL_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    also_named: &["カオスデュークモン"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [End of Your Turn]",
                "{トラッシュ}【自分のターン終了時】",
                "｛廢卡區｝【我方回合結束時】",
                "{废弃区}【我方的回合结束时】",
            )),
            text: PromptText::new(
                "{Trash} [End of Your Turn] If you have 4 or fewer cards in your hand, 1 of your [Dark Dragon] or [Evil Dragon] trait Digimon may digivolve into this card without paying the cost.＜Blocker＞",
                "{トラッシュ}【自分のターン終了時】自分の手札が4枚以下なら、特徴に「魔竜型」/「邪竜型」を持つ自分のデジモン1体をこのカードにコストを支払わずに進化できる。≪ブロッカー≫",
                "｛廢卡區｝【我方回合結束時】若我方手牌在4張卡片以下，我方1隻擁有「魔龍型」/「邪龍型」特徵的數碼寶貝不需耗費消耗值即可進化成這張卡片。《格擋》",
                "{废弃区}【我方的回合结束时】若我方持有的手牌不多于4张，则可以不支付费用将我方1只拥有“魔龙型”/“邪龙型”特征的数码宝贝进化成此卡牌。\n《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [On Deletion]",
                "【登場時】【進化時】【消滅時】",
                "【登場時】【進化時】【消滅時】",
                "【登场时】【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [On Deletion] Delete all of your opponent's lowest level Digimon.",
                "【登場時】【進化時】【消滅時】最もLv.の低い相手のデジモン全てを消滅させる。",
                "【登場時】【進化時】【消滅時】消滅對方全數Lv.最低的數碼寶貝。",
                "【登场时】【进化时】【消灭时】消灭对方所有Lv.数值最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_end_of_turn(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_all_lowest_level(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_all_lowest_level(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_all_lowest_level(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DDRAGON4: CardDef = CardDef {
        number: "T-DD4",
        name: "DarkDragon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    /// A purple Lv.5 [Dark Dragon] — what Megidramon's printed "Purple Lv.5" line accepts.
    static DDRAGON5: CardDef = CardDef {
        number: "T-DD5",
        name: "DarkDragon5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3A: CardDef = CardDef {
        number: "T-OPP3A",
        name: "Opp3Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Purple Lv.5 digivolve target for the printed line (cost 5).
    static HOST5: CardDef = CardDef {
        number: "T-HOST5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A p1 [Main] driver deleting the fixed iid 1 by effect (the [On Deletion] driver).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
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
    fn data_lines() {
        assert_eq!(CARD.also_named, ["カオスデュークモン"], "(Rule) name alias");
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // {Trash}[End of Your Turn]: hand ≤ 4 → a [Dark Dragon] digivolves into the trash copy free
    // (the trait-less Digimon is never offered as a host).
    #[test]
    fn trash_reactor_digivolves_dark_dragon_free() {
        let reg = Registry::new(vec![&CARD, &DDRAGON5, &PLAIN4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-DD5"]));
        g.players[0].battle.push(inst(2, &["T-PLN4"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // the §8-1-3 digivolve draw
        g.players[0].trash = vec!["BT24-080".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // ends the turn → [End of Your Turn]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![1], "only the [Dark Dragon] hosts");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT24-080"),
            "digivolved into Megidramon from the trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT24-080"),
            "left the trash"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — the
    // printed "Purple Lv.5" line refuses this purple Lv.4 [Dark Dragon].
    #[test]
    fn a_source_the_printed_line_rejects_does_not_digivolve() {
        let reg = Registry::new(vec![&CARD, &DDRAGON4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-DD4"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["BT24-080".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack(), ["T-DD4"], "the stack is untouched");
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT24-080"),
            "the card stayed in the trash"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "no §8-1-3 draw — nothing digivolved"
        );
    }

    // Hand > 4 at the trigger → the gate stays closed (no decision).
    #[test]
    fn trash_reactor_hand_over_four_silent() {
        let reg = Registry::new(vec![&CARD, &DDRAGON4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-DD4"]));
        g.players[0].hand = vec!["T-FILL".into(); 5];
        g.players[0].trash = vec!["BT24-080".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT24-080"),
            "still in the trash — the hand gate (Q5662) failed"
        );
    }

    // [On Play]: ALL of the opponent's lowest-level Digimon are deleted (both Lv.3s; the Lv.5
    // survives).
    #[test]
    fn on_play_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP3A, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 14;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-080".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"])); // Lv.3
        g.players[1].battle.push(inst(11, &["T-OPP3A"])); // Lv.3
        g.players[1].battle.push(inst(12, &["T-OPP5"])); // Lv.5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 survives"
        );
    }

    // Box coverage: [When Digivolving] (effect[2], same body as [On Play]) — digivolving
    // into Megidramon deletes all opponent lowest-level Digimon.
    #[test]
    fn when_digivolving_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &HOST5, &FILLER, &OPP3A, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 14;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-HOST5"]));
        g.players[0].hand = vec!["BT24-080".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"]));
        g.players[1].battle.push(inst(11, &["T-OPP3A"]));
        g.players[1].battle.push(inst(12, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 survives"
        );
    }

    // Box coverage: [On Deletion] (effect[3], same body) — deleting Megidramon still
    // deletes all opponent lowest-level Digimon.
    #[test]
    fn on_deletion_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP3A, &OPP5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-080"]));
        g.players[1].battle.push(inst(20, &["T-OPP5"])); // §4-22 red source
        g.players[1].battle.push(inst(10, &["T-FILL"])); // Lv.3
        g.players[1].battle.push(inst(11, &["T-OPP3A"])); // Lv.3
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.5 (the §4-22 source) survives"
        );
    }
}
