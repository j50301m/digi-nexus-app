//! AD1-003 WarGrowlmon（メガログラウモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg]·[Hero].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕名称に「グラウモン」を含むLv.4/特徴に「ヒーロー」を持つLv.4:コスト3
//! ≪突進≫【登場時】【進化時】自分の手札/トラッシュから、「松田啓人」1枚をコストを支払わずに登場できる。その後、DP6000以下の相手のデジモン1体を消滅できる。
//! Inherited: 【お互いのターン】名称に「デュークモン」を含むこのデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、「松田啓人」と「ギルモン」1枚ずつをコストを支払わずに登場できる。
//! Security: (none)

use crate::card_query::catalog::ad1_003 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_003::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_003::GUILMON_PICK;
use crate::decision::prompt::catalog::ad1_003::LEAVE_GATE;
use crate::decision::prompt::catalog::ad1_003::TAKATO_PICK;

/// A card named exactly [Takato Matsuki] (bare bracket, alias-aware).
fn is_takato(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// `[On Play][When Digivolving]`: part 1 — gated free play of 1 [Takato Matsuki] from hand/trash;
/// part 2 ("Then," independent) — gated delete of 1 opponent Digimon with effective DP ≤ 6000.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], is_takato)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            delete_low_dp(ctx)
        })),
        None => delete_low_dp(ctx),
    }
}

fn delete_low_dp(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let filter = Filter::opponent_digimon()
        .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus()));
    if !ctx.all_digimons(filter.clone()).is_empty()
        && let Some(iid) = ctx
            .pick_digimons_prompt(filter, 0, 1, &DELETE_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Delete { iid });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// inherited `[All Turns]` (GG3 `WouldLeaveSelf`, ops-only — never prevents): when the [Gallantmon]-
/// named host would leave other than by your effects, you may play 1 each of [Takato Matsuki] and
/// [Guilmon] from its digivolution cards for free.
fn inherited_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::WouldLeave { by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "other than by your effects": a battle/rule leave (no cause player) or an opponent-effect
    // leave both open the window; only the controller's own effects don't (EX12-048 idiom).
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    // "this Digimon with [Gallantmon] in its name" — the HOST's effective name (contains).
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_GALLANTMON) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut takatos: Vec<(usize, CardId)> = Vec::new();
    let mut guilmons: Vec<(usize, CardId)> = Vec::new();
    for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
        if query::PRINTED_1.matches(&d) {
            takatos.push((i, source_id.to_string()));
        } else if query::NAME_EXACT_GUILMON.matches(&d) {
            guilmons.push((i, source_id.to_string()));
        }
    }
    if takatos.is_empty() && guilmons.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        // Q6053: opting in plays BOTH whenever possible (one gate, both slots mandatory);
        // Q6054: a slot with no candidate is simply skipped.
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_groups_prompt(
                &me,
                &[
                    (&TAKATO_PICK, |d| query::PRINTED_1.matches(&d)),
                    (&GUILMON_PICK, |d| query::NAME_EXACT_GUILMON.matches(&d)),
                ],
                &LEAVE_GATE,
            ),
        )?;
        Ok(Outcome::Sequence(
            Simultaneous::PlayWithoutPaying {
                sources: picks
                    .into_iter()
                    .map(|card| PlaySource::Under { card })
                    .collect(),
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            }
            .into_ops(),
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-003",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Growlmon] in name: Cost 3.
        DigivolveReq {
            name: Some("グラウモン"),
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Hero] trait: Cost 3.
        DigivolveReq {
            traits: &["ヒーロー"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::HERO],
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 [Takato Matsuki] from your hand or trash without paying the cost. Then, you may delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【登場時】【進化時】自分の手札/トラッシュから、「松田啓人」1枚をコストを支払わずに登場できる。その後、DP6000以下の相手のデジモン1体を消滅できる。",
                "【登場時】【進化時】從我方手牌/廢卡區中，1張「松田啟人」不需耗費消耗值即可登場。之後，可以消滅對方1隻DP值6000以下的數碼寶貝。",
                "【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用登场1张“松田启人”。此后，可以消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon with [Gallantmon] in its name would leave the battle area other than by your effects, you may play 1 each of [Takato Matsuki] and [Guilmon] from its digivolution cards without paying the cost.",
                "【お互いのターン】名称に「デュークモン」を含むこのデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、「松田啓人」と「ギルモン」1枚ずつをコストを支払わずに登場できる。",
                "【雙方回合】名稱包含「紅蓮騎士獸」的此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，「松田啟人」和「基爾獸」各1張不需耗費消耗值即可登場。",
                "【双方的回合】当名称中包含“公爵兽”的此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张“松田启人”和1张“基尔兽”。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_would_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKATO: CardDef = CardDef {
        number: "T-TAK",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    static GALLANT: CardDef = CardDef {
        number: "T-GALLANT",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static HERO4: CardDef = CardDef {
        number: "T-HERO4",
        name: "Heromon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Toughmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A [Main] "delete iid 1" deleter — hosted by either player to vary the leave's cause player.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &TAKATO, &GUIL, &GALLANT, &HERO4, &OPP5, &OPP8, &FOE, &FILLER,
        ])
    }

    // [On Play]: play the trash [Takato Matsuki] for free, then delete the ≤6000 DP opponent Digimon
    // (the 8000 one is not a legal target).
    #[test]
    fn on_play_plays_takato_from_trash_then_deletes_low_dp() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["AD1-003".into()];
        g.players[0].trash = vec!["T-TAK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
        g.players[1].battle.push(inst(21, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-TAK")),
                        "Takato is actually in play before the deletion choice"
                    );
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 7, "AD1-003's own play cost was paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TAK".to_string()]),
            "the trash [Takato Matsuki] was played as a Tamer for free"
        );
        assert!(c.players[0].trash.is_empty(), "the Takato left the trash");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 5000 DP Digimon (≤6000) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 8000 DP Digimon is not a legal target"
        );
    }

    // [When Digivolving]: digivolving (via the SDC trait line) also fires the shared handler — box
    // #1, not `[On Play]` (#0) — playing the trash Takato then deleting the low-DP opponent target.
    #[test]
    fn when_digivolving_plays_takato_then_deletes_low_dp() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HERO4"]));
        g.players[0].hand = vec!["AD1-003".into()];
        g.players[0].trash = vec!["T-TAK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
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
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-TAK")),
                        "Takato is actually in play before the deletion choice"
                    );
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TAK".to_string()]),
            "the trash [Takato Matsuki] was played as a Tamer for free"
        );
        assert!(c.players[0].trash.is_empty(), "the Takato left the trash");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 5000 DP opponent Digimon (≤6000) was deleted"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("AD1-003"),
            "the digivolution completed"
        );
    }

    // SDC: a BLUE Lv.4 [Hero]-trait source satisfies only the trait line (the base line needs Red)
    // — digivolving costs 3. With no Takato/target candidates, both optional clauses skip silently.
    #[test]
    fn sdc_hero_trait_line_digivolves_for_three() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HERO4"]));
        g.players[0].hand = vec!["AD1-003".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "no candidates ⇒ no prompts at all");
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [Hero]-trait SDC line costs 3");
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .and_then(|i| i.stack_top());
        assert_eq!(top.map(String::as_str), Some("AD1-003"));
    }

    #[test]
    fn digivolve_lines_encode_base_and_sdc() {
        assert_eq!(CARD.digivolve.len(), 3);
        let base = &CARD.digivolve[0];
        assert!(base.colors == [Color::Red] && base.level == Some(4) && base.cost == 3);
        let by_name = &CARD.digivolve[1];
        assert_eq!(by_name.name, Some("グラウモン"));
        assert!(by_name.level == Some(4) && by_name.cost == 3 && by_name.colors.is_empty());
        let by_trait = &CARD.digivolve[2];
        assert_eq!(by_trait.traits, ["ヒーロー"]);
        assert!(by_trait.level == Some(4) && by_trait.cost == 3 && by_trait.colors.is_empty());
    }

    // Inherited: the [Gallantmon]-named host is deleted by the OPPONENT's effect → the window opens;
    // opting in plays BOTH the under [Takato Matsuki] and the under [Guilmon] for free (Q6053).
    #[test]
    fn inherited_plays_takato_and_guilmon_when_leaving_by_opponent_effect() {
        let reg = reg();
        let mut g = base();
        g.turn = 1; // p1's turn — p1's effect deletes p0's Gallantmon
        g.turn_count = 5;
        g.memory = -3;
        g.players[0]
            .battle
            .push(inst(1, &["T-TAK", "T-GUIL", "AD1-003", "T-GALLANT"]));
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host still left (no prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TAK".to_string()]),
            "the under [Takato Matsuki] was played as a Tamer"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-GUIL".to_string()]),
            "the under [Guilmon] was played as a Digimon"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-GALLANT".to_string())
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"AD1-003".to_string())
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-TAK".to_string())
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-GUIL".to_string())
        );
    }

    // "other than by YOUR effects": the controller's OWN effect deleting the host must not open the
    // window at all (no gate offered, everything scatters to the trash).
    #[test]
    fn inherited_silent_when_leaving_by_your_own_effect() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-TAK", "T-GUIL", "AD1-003", "T-GALLANT"]));
        g.players[0].battle.push(inst(2, &["T-FOE"])); // p0's OWN deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut gate_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gate_offered = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate_offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !gate_offered,
            "your own effect's leave must not open the window"
        );
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-TAK".to_string()),
            "the Takato scattered to the trash with the stack"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TAK".to_string()])
        );
    }

    // The name gate: a host WITHOUT [Gallantmon] in its name never opens the window, even on an
    // opponent-effect leave.
    #[test]
    fn inherited_silent_without_gallantmon_name() {
        let reg = reg();
        let mut g = base();
        g.turn = 1;
        g.turn_count = 5;
        g.memory = -3;
        g.players[0]
            .battle
            .push(inst(1, &["T-TAK", "T-GUIL", "AD1-003", "T-FILL"]));
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut gate_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gate_offered = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate_offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !gate_offered,
            "a non-[Gallantmon] host must not open the window"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-GUIL".to_string())
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-GUIL".to_string()])
        );
    }
}
