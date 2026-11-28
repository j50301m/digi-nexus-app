//! EX6-030 Dominimon（ドミニモン） — Digimon / Yellow / Lv.6 / DP 12000 / play 12 / Mega / Vaccine / [Dominion].
//! Digivolve: Yellow Lv.5: Cost 4.
//! [Effect]
//!   [When Digivolving] Search your security stack. You may play 1 level 5 or lower [Angel] or
//!     [Archangel] trait Digimon card among it without paying the cost. Then, shuffle it, and 1 of
//!     your opponent's Digimon gets -7000 DP for the turn.
//!   [All Turns] When one of your Digimon with the [Angel], [Archangel] or [Three Great Angels] trait
//!     would leave the battle area other than by one of your effects or a battle, by trashing the top
//!     card of your security stack, prevent them from leaving.
//!   (Rule) Trait: Has [Angel] Type.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3748 — even if you don't play a Digimon, the part after "then" (shuffle + opponent -7000)
//!   STILL activates. Q3749 — "would leave other than by a battle" = placed in trash (non-battle),
//!   returned to hand/deck, placed in security, moved to breeding, or placed under another card.
//!   Q3750 — if MULTIPLE of your Angel-family Digimon would leave at the same time, ONE activation
//!   (one security-top trash) prevents ALL of them ("affects all Digimon without having to choose
//!   them").

use crate::card_query::catalog::ex6_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_030::DEBUFF_TARGET;
use crate::decision::prompt::catalog::ex6_030::PLAY_GATE;
use crate::decision::prompt::catalog::ex6_030::PLAY_PICK;
use crate::decision::prompt::catalog::ex6_030::PREVENT_GATE;

/// `[When Digivolving]`: search your security; optionally play 1 level-5-or-lower [Angel]/[Archangel]
/// Digimon from it free; THEN (Q3748 — regardless of the play) shuffle security and give 1 opponent
/// Digimon -7000 DP for the turn.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let filter = CardFilter::any()
        .card_type(CardType::Digimon)
        .any_traits(
            const {
                &[
                    &crate::card_query::catalog::ex6_030::PRINTED_1,
                    &crate::card_query::catalog::ex6_030::PRINTED_2,
                ]
            },
        )
        .max_level(5);
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            match ctx.for_play(
                ctx.controller,
                CardZone::Security,
                ctx.pick_inspected_security_card_gated(
                    batch.clone(),
                    filter,
                    &PLAY_GATE,
                    &PLAY_PICK,
                ),
            )? {
                Some(index) => Ok(Outcome::then_sequence(
                    vec![Op::PlayInspectedSecurity {
                        batch: batch.clone(),
                        index,
                        trigger_on_play: true,
                        enters_suspended: false,
                    }],
                    move |ctx, _| finish_security_then_debuff(ctx, batch),
                )),
                None => finish_security_then_debuff(ctx, batch),
            }
        },
    ))
}

fn finish_security_then_debuff(_ctx: &Ctx, batch: RevealBatch) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::FinishSecurityInspection { batch }],
        |ctx, _| {
            Ok(ctx
                .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)?
                .map_or(Outcome::Nothing, |iid| {
                    Outcome::Sequence(vec![Op::ModifyDp {
                        iid,
                        delta: -7000,
                        duration: Duration::ThisTurn,
                    }])
                }))
        },
    ))
}

/// `[All Turns]` board leave-prevent: when one of your [Angel]/[Archangel]/[Three Great Angels]
/// Digimon would leave other than by your effects or a battle, by trashing the top of your security,
/// prevent it from leaving. Q3750: one trash covers all simultaneous leavers.
static LEAVE_PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                !m.battle
                    && m.by_player != Some(ctx.controller)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && d.is_digimon
                            && (d.matches_trait(&query::PRINTED_1)
                                || d.matches_trait(&query::PRINTED_2)
                                || d.matches_trait(&query::TRAIT_EXACT_1))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static LEAVE_PREVENT_STAGES: EffectStage = LEAVE_PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "EX6-030",
    name: "ドミニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DOMINION],
    rule_traits: &["天使型"],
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
                "[When Digivolving] Search your security stack. You may play 1 level 5 or lower [Angel] or [Archangel] trait Digimon card among it without paying the cost. Then, shuffle it, and 1 of your opponent's Digimon gets -7000 DP for the turn.",
                "【進化時】自分のセキュリティを全て確認する。その中の特徴に「天使型」/「大天使型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。その後、自分のセキュリティをシャッフルし、ターン終了まで、相手のデジモン1体をDP-7000。",
                "【進化時】確認我方安全區全數卡片。其中1張擁有「天使型」/「大天使型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將我方安全區卡片洗牌，在回合結束前，對方1隻數碼寶貝的DP值-7000。",
                "【进化时】确认我方所有的安防卡牌内容。可以不支付费用登场其中1张拥有“天使型”/“大天使型”特征且等级不高于Lv.5的数码宝贝卡牌。此后，将我方的安防卡牌进行洗牌，且直到回合结束为止，对方1只数码宝贝的DP-7000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Digimon with the [Angel], [Archangel] or [Three Great Angels] trait would leave the battle area other than by one of your effects or a battle, by trashing the top card of your security stack, prevent them from leaving.",
                "【お互いのターン】特徴に「天使型」/「大天使型」/「三大天使」を持つ自分のデジモンが自分の効果とバトル以外でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】我方擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝，因我方效果和對戰以外的原因離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】当我方拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝因我方效果和战斗以外的方式将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL5: CardDef = CardDef {
        number: "T-ANGEL5",
        name: "Angel5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static DIG5: CardDef = CardDef {
        number: "T-DIG5",
        name: "Dig5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // [Main]: deletes iid 10 by effect (an opponent effect leave).
    static DELETER: CardDef = CardDef {
        number: "T-DELETER",
        name: "Deletetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // [Main]: deletes iids 10 AND 11 in ONE effect (the simultaneous batch).
    static MASSDEL: CardDef = CardDef {
        number: "T-MASSDEL",
        name: "Massdeltamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::Delete {
                            targets: vec![ctx.game.test_reference(10), ctx.game.test_reference(11)],
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A digivolve source: Lv.5 Yellow Angel host so Dominimon can digivolve onto it.
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    // rule_traits gives Dominimon [Angel].
    #[test]
    fn rule_trait_angel_present() {
        assert!(test_base_traits(&CARD).any(|t| t == "天使型"));
    }

    // [When Digivolving]: play a Lv.5 [Angel] Digimon from security free, then shuffle + opp -7000.
    #[test]
    fn digivolving_plays_from_security_then_debuffs() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ANGEL5, &FOE, &FILL]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the digivolve source
        g.players[0].hand = vec!["EX6-030".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANGEL5".into()), // a playable Lv.5 Angel
            SecCard::down("T-FILL".into()),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(inst(9, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // pick the T-ANGEL5 security card
                    let idx = options.iter().position(|c| c == "T-ANGEL5").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ANGEL5")),
            "the Lv.5 Angel was played from security"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            5000,
            "opponent Digimon got -7000 DP (12000 → 5000)"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_security_play_offers_only_the_matching_cards() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ANGEL5, &FOE, &FILL]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the digivolve source
        g.players[0].hand = vec!["EX6-030".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANGEL5".into()), // a playable Lv.5 Angel
            SecCard::down("T-FILL".into()),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(inst(9, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            prompts,
            ["YesNo", "Cards[\"T-ANGEL5\"] 1..1", "Digimon[9] 1..1"]
        );
    }

    // Q3748: declining the play still shuffles + gives the opponent -7000.
    #[test]
    fn digivolving_then_part_fires_without_play() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &FILL]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["EX6-030".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // no playable Angel
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(inst(9, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_private_ack = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards {
                    options,
                    min: 0,
                    max: 0,
                    ..
                } => {
                    assert!(options.is_empty(), "the ineligible security stays private");
                    saw_private_ack = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            saw_private_ack,
            "the full security inspection pauses even with no match"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            5000,
            "Q3748: the 'then' part fired without a play (opp -7000)"
        );
    }

    // [All Turns]: an OPPONENT effect deletes your [Angel] Digimon → trash security top, prevent it.
    #[test]
    fn prevents_opponent_effect_leave_by_trashing_security() {
        let reg = Registry::new(vec![&CARD, &DIG5, &DELETER, &FILL]);
        let mut g = main_game();
        g.turn = 1;
        g.memory = -4; // p0-view: player 1 acts
        g.players[1].battle.push(inst(1, &["T-DELETER"]));
        g.players[0].battle.push(inst(5, &["EX6-030"])); // Dominimon (has the box)
        g.players[0].battle.push(inst(10, &["T-DIG5"])); // an [Angel] Digimon that would be deleted
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the prevent gate
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "the [Angel] Digimon did not leave"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "one security card was trashed as the cost"
        );
    }

    // Declining the gate lets the leave happen (canary the prevent is real).
    #[test]
    fn declined_gate_lets_leave_happen() {
        let reg = Registry::new(vec![&CARD, &DIG5, &DELETER, &FILL]);
        let mut g = main_game();
        g.turn = 1;
        g.memory = -4;
        g.players[1].battle.push(inst(1, &["T-DELETER"]));
        g.players[0].battle.push(inst(5, &["EX6-030"]));
        g.players[0].battle.push(inst(10, &["T-DIG5"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "declined → the [Angel] Digimon was deleted"
        );
        assert_eq!(c.players[0].security.len(), 1, "no security trashed");
    }

    // Q3750 (D4): one opponent effect deletes BOTH [Angel] Digimon → one security-top trash saves
    // all. Revert-proof: without the batch shield the second qualifier dies.
    #[test]
    fn one_trash_saves_all_simultaneous_qualifiers() {
        let reg = Registry::new(vec![&CARD, &DIG5, &MASSDEL, &FILL]);
        let mut g = main_game();
        g.turn = 1;
        g.memory = -4;
        g.players[1].battle.push(inst(1, &["T-MASSDEL"]));
        g.players[0].battle.push(inst(5, &["EX6-030"]));
        g.players[0].battle.push(inst(10, &["T-DIG5"]));
        g.players[0].battle.push(inst(11, &["T-DIG5"]));
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(PREVENT_GATE.text().clone()),
            "the ONE prevent gate"
        );
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "leaver #1 stayed"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 11),
            "leaver #2 covered by the SAME trash"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "exactly ONE security card trashed for both"
        );
    }

    // "or a battle": a battle-loss leave is NOT prevented by this box (only Barrier-style would).
    #[test]
    fn battle_leave_is_not_prevented() {
        let reg = Registry::new(vec![&CARD, &DIG5, &FOE, &FILL]);
        let mut g = main_game();
        g.turn = 1;
        g.memory = -4;
        // Opponent attacker (12000) vs the [Angel] Digimon (6000) → battle loss.
        g.players[1].battle.push(inst(9, &["T-FOE"]));
        g.players[0].battle.push(inst(5, &["EX6-030"]));
        g.players[0].battle.push(inst(10, &["T-DIG5"])); // 6000 DP, suspended target
        if let Some(i) = g.players[0].battle.iter_mut().find(|i| i.iid == 10) {
            i.suspended = true;
        }
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // even if asked, we accept — but no prevent gate should fire
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "a battle loss is not prevented by this box"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no security trashed for a battle leave"
        );
    }
}
