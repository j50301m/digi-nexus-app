//! BT17-095 Miraculous Mega Knight（奇跡の究極騎士） — Option / Red·Blue / play 2.
//! [Effect] [Main] You may play 1 [Agumon] or [Gabumon] from your hand or trash without paying the
//!   cost. Then, place this card in the battle area.
//!   [All Turns] When one of your level 6 Digimon with [Greymon] or [Garurumon] in its name would
//!     leave the battle area outside of a battle, ＜Delay＞.
//!   ・That Digimon and a card in the hand may DNA digivolve into a Digimon card with [Omnimon] in
//!     its name in the hand.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 card with [Tai Kamiya] or [Matt Ishida] in its name from your
//!   hand or trash without paying the cost. Then, add this card to the hand.
//! Q&A:
//!   Q2881 — "would leave outside of a battle" = trashed (other than by a battle) / returned to
//!     hand or deck / placed in security / moved to breeding / placed under another card.
//!   Q2882 — the DNA digivolve cannot ignore the digivolution requirements (the [Omnimon] target
//!     must have a `[DNA Digivolution]` line).
//!   Q2883 — the requirements are not ignored, so the two sources must be those specified by the
//!     `[DNA Digivolution]` line.
//!   Q4432 — DNA digivolving with a source that "would leave" results in a NEW Digimon, so that
//!     Digimon does NOT leave the battle area (the leave is replaced).
//!
//! Main and Security complete their optional Play before the independent placement/return.
//! Delay pays its trash first; declining or failing the subsequent normal DNA does not refund it.

use crate::card_query::catalog::bt17_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_095::GROUP_HAND_CARD;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_095::GROUP_THAT_DIGIMON;

use crate::decision::prompt::catalog::bt17_095::DELAY_GATE;
use crate::decision::prompt::catalog::bt17_095::DELAY_SET_PROMPT;
use crate::decision::prompt::catalog::bt17_095::MAIN_GATE;
use crate::decision::prompt::catalog::bt17_095::SEC_GATE;

/// "[Agumon] or [Gabumon]" — name-contains, alias-aware (§A7).
fn agumon_or_gabumon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_AGUMON.matches(&d) || query::NAME_EXACT_GABUMON.matches(&d)
}

/// "[Tai Kamiya] or [Matt Ishida] in its name" — any card type.
fn tai_or_matt(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_3.matches(&d) || query::NAME_CONTAINS_4.matches(&d)
}

fn main_play_then_place(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        agumon_or_gabumon,
        &MAIN_GATE,
    )?;
    let mut ops: Vec<Op> = play.into_iter().collect();
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// Only completed DNA replaces the other Digimon's leave (Q4432).
/// WouldLeaveBoard supplies that replacement boundary; Delay payment remains independent.
const DELAY_DNA_INTO_OMNIMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return false;
        };
        let leavers: Vec<Iid> = members
            .iter()
            .filter(|m| {
                !m.battle
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && d.is_digimon
                            && d.level() == 6
                            && (d.matches_name(&query::NAME_CONTAINS_GREYMON)
                                || d.matches_name(&query::NAME_CONTAINS_GARURUMON))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        if leavers.is_empty() {
            return false;
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::WouldLeaveBoard { members } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let leavers: Vec<Iid> = members
                .iter()
                .filter(|m| {
                    !m.battle
                        && m.facts.as_ref().is_some_and(|d| {
                            d.owner == ctx.controller
                                && d.is_digimon
                                && d.level() == 6
                                && (d.matches_name(&query::NAME_CONTAINS_GREYMON)
                                    || d.matches_name(&query::NAME_CONTAINS_GARURUMON))
                        })
                })
                .map(|m| m.iid.clone())
                .collect();

            // The [Omnimon]-name hand DNA target (must carry a `[DNA Digivolution]` line, Q2882/2883), tracked
            // by hand index so it can be excluded from the 2nd-source pick.
            let omnimon_cands: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry.get(c).is_some_and(|d| {
                        d.printed_card_type() == CardType::Digimon
                            && !d.dna().is_empty()
                            && query::NAME_CONTAINS_OMNIMON.matches(&d)
                    })
                })
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if omnimon_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // ONE window: the [Omnimon] target + the leaver (a preselected sole-option slot showing
            // the whole set) + the 2nd hand source. The window itself bars picking the chosen target's
            // own hand position as the source (it can't be both the result and a source); the op
            // re-validates the DnaReq.
            let hand_sources: Vec<DnaSourceCand> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry
                        .get(c)
                        .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
                })
                .map(|(i, c)| DnaSourceCand::Zone {
                    zone: CardZone::Hand,
                    index: i,
                    card: c.clone(),
                })
                .collect();
            let Some(choice) = ctx.pick_dna_set_prompt(
                DnaTargetSlot {
                    zone: CardZone::Hand,
                    candidates: omnimon_cands.clone(),
                },
                DnaSourceSlots::SlotsMin0 {
                    slots: [
                        leavers.iter().cloned().map(DnaSourceCand::Field).collect(),
                        hand_sources,
                    ],
                    headings: [GROUP_THAT_DIGIMON.clone(), GROUP_HAND_CARD.clone()],
                },
                None,
                &DELAY_SET_PROMPT,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            let [
                DnaPickedSource::Field(leaving),
                DnaPickedSource::Zone {
                    zone: CardZone::Hand,
                    index,
                },
            ] = choice.sources
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(_) = omnimon_cands.iter().find(|(i, _)| *i == choice.target_idx) else {
                return Ok(Outcome::Nothing);
            };
            // Q4432: only the completed DNA digivolution prevents the original leave.
            Ok(Outcome::dna_hand_replacement(
                choice.target_idx,
                leaving,
                index,
            ))
        }),
    }),
};

fn security(ctx: &ActivationCtx) -> RunResult {
    let play =
        pick_free_play_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], tai_or_matt, &SEC_GATE)?;
    let mut ops: Vec<Op> = play.into_iter().collect();
    ops.push(Op::ReturnThisSecurityCard); // "Then, add this card to the hand."
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-095",
    name: "奇跡の究極騎士",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Blue],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 [Agumon] or [Gabumon] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「アグモン」/「ガブモン」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「亞古獸」/「加布獸」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“亚古兽”/“加布兽”。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with [Tai Kamiya] or [Matt Ishida] in its name from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、名称に「八神太一」/「石田ヤマト」を含むカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張名稱包含「八神太一」/「石田大和」的卡片不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“八神太一”/“石田大和”的卡牌。此后，此卡牌加入手牌。",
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
                "[All Turns] When one of your level 6 Digimon with [Greymon] or [Garurumon] in its name would leave the battle area outside of a battle, ＜Delay＞.・That Digimon and a card in the hand may DNA digivolve into a Digimon card with [Omnimon] in its name in the hand.",
                "【お互いのターン】名称に「グレイモン」/「ガルルモン」を含むLv.6の自分のデジモンがバトル以外でバトルエリアを離れるとき、≪ディレイ≫。・そのデジモンと手札のカードで、手札の名称に「オメガモン」を含むデジモンカードにジョグレス進化できる。",
                "【雙方回合】我方名稱包含「暴龍獸」/「加魯魯獸」Lv.6的數碼寶貝，因對戰以外的原因離開戰鬥區時，《延遲》。・可將該數碼寶貝和手牌中的卡片合體進化成手牌中名稱包含「奧米加獸」的數碼寶貝卡。",
                "【双方的回合】当我方名称中包含“暴龙兽”/“加鲁鲁兽”的Lv.6数码宝贝因战斗以外的方式将要离开战斗区时，《延迟》。\n·可以将该数码宝贝和手牌中的卡牌，合步进化成手牌中的名称中包含“奥米加兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_then_place(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DNA_INTO_OMNIMON_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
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
    // A Lv.6 [Greymon]-name field source (the leaver).
    static WARGREYMON: CardDef = CardDef {
        number: "T-WG",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Garurumon]-name hand source (the 2nd DNA component).
    static METALGARURUMON: CardDef = CardDef {
        number: "T-MG",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // The [Omnimon] DNA target in hand (Lv.6 + Lv.6, cost 0).
    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: None,
                level: Some(6),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // The opponent's deletion Option (deletes one of YOUR Digimon outside a battle).
    static OPP_KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killoption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                static P: PromptRef = PromptRef::new("delete", "", "", "");
                let opp =
                    ctx.pick_digimon_prompt(crate::FilterData::opponent_digimon(), false, &P)?;
                Ok(match opp {
                    Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }]),
                    None => crate::OutcomeData::Nothing,
                })
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Main]: play an [Agumon] from hand for free, then place this Option in the battle area.
    #[test]
    fn main_plays_agumon_then_places_in_battle() {
        // BT17-095 is Red·Blue → §4-22 needs BOTH a Red and a Blue Digimon on the field.
        let reg = Registry::new(vec![&CARD, &AGUMON, &WARGREYMON, &METALGARURUMON]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-WG"])); // a red Digimon (colour req)
        g.players[0].battle.push(inst(2, &["T-MG"])); // a blue Digimon (colour req)
        g.players[0].hand = vec!["BT17-095".into(), "T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in their default order.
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AGU")),
            "the [Agumon] was played for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-095")),
            "the Option landed in the battle area"
        );
    }

    // ＜Delay＞ observer: a turn AFTER placement, the opponent deletes our Lv.6 [Greymon] → DNA
    // digivolve it + a hand [Garurumon] into [Omnimon]; the leaver survives AS Omnimon (Q4432).
    #[test]
    fn delay_dna_digivolves_leaver_and_hand_source_into_omnimon() {
        // A Black Digimon p1 controls so the Black Option meets its §4-22 colour requirement.
        static BLACKMON: CardDef = CardDef {
            number: "T-BLK",
            name: "Blackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &WARGREYMON,
            &METALGARURUMON,
            &OMNIMON,
            &OPP_KILL,
            &BLACKMON,
        ]);
        let mut g = game();
        g.turn = 1; // opponent's turn (the [All Turns] observer fires)
        g.memory = -5;
        let mut opt = inst(1, &["BT17-095"]).with_effect_placement();
        opt.entered_turn = 1; // placed a previous turn (lock cleared, turn_count = 3)
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-WG"])); // the Lv.6 [Greymon] leaver
        g.players[0].hand = vec!["T-MG".into(), "T-OMNI".into()]; // hand source + the Omnimon target
        g.players[1].battle.push(inst(9, &["T-BLK"])); // p1's Black Digimon (Option colour requirement)
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards { selected, .. } => {
                    e.answer_choice(Answer::Indices(selected))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // opponent targets the WarGreymon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the ＜Delay＞ gate
                // The one DNA window: the Omnimon target + the leaver + the hand MetalGarurumon.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-OMNI",
                    &["T-WG", "T-MG"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in their default order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The leaver survives, now part of an Omnimon DNA Digimon (Q4432: it did not leave).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OMNI")),
            "the leaver + a hand source DNA digivolved into [Omnimon]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OMNI"),
            "the [Omnimon] left the hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-MG"),
            "the hand DNA source left the hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT17-095"),
            "the ＜Delay＞ activation trashed the Option"
        );
    }

    #[test]
    fn delay_trashes_before_optional_dna_even_with_no_hand() {
        static BLACK: CardDef = CardDef {
            number: "T-BLK",
            name: "Blackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &WARGREYMON,
            &BLACK,
            &METALGARURUMON,
            &OMNIMON,
            &OPP_KILL,
        ]);
        for has_pair in [false, true] {
            let mut g = game();
            g.turn = 1;
            g.memory = -5;
            let mut option = inst(1, &["BT17-095"]).with_effect_placement();
            option.entered_turn = 1;
            g.players[0].battle = vec![option, inst(2, &["T-WG"])];
            let hand: Vec<CardId> = if has_pair {
                vec!["T-MG".into(), "T-OMNI".into()]
            } else {
                Vec::new()
            };
            g.players[0].hand = (hand.clone()).into_iter().map(Into::into).collect();
            g.players[1].battle.push(inst(9, &["T-BLK"]));
            g.players[1].hand = vec!["T-KILL".into()];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::UseOption {
                player: 1,
                hand_idx: 0,
            });
            let mut paid = false;
            let mut declined = false;
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                if crate::card_test_choices::has_offered_selection(&e) {
                    assert!(!paid, "only the outer Delay cost asks YesNo");
                    paid = true;
                }
                result = match e
                    .decision()
                    .expect("question")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert!(!paid, "only the outer Delay cost asks YesNo");
                        paid = true;
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseGrouped { .. } => {
                        assert!(paid);
                        assert!(
                            e.game().players[0]
                                .trash
                                .iter()
                                .any(|card| card.number() == "BT17-095")
                        );
                        declined = true;
                        e.answer_choice(Answer::Indices(vec![]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(paid);
            assert_eq!(declined, has_pair);
            let g = e.committed();
            assert_eq!(g.players[0].hand, hand);
            assert!(
                g.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT17-095")
            );
            assert!(
                g.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "T-WG")
            );
            assert!(g.players[0].battle.is_empty());
            assert_eq!(g.memory, -3);
        }
    }

    // box2 [Security]: play a [Tai Kamiya]/[Matt Ishida] card from hand free, then add this card to
    // hand.
    #[test]
    fn security_plays_tai_then_adds_self_to_hand() {
        static TAI: CardDef = CardDef {
            number: "T-TAI",
            name: "八神太一",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAI, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].hand = vec!["T-TAI".into()];
        g.players[0].security = vec!["BT17-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAI")),
            "the [Tai Kamiya] Tamer was played free from hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT17-095"),
            "this card was added to hand"
        );
    }
}
