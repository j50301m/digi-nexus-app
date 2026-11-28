//! EX3-066 Hyper Infinity Cannon（ハイパームゲンキャノン） — option / red·black / Lv.— / DP — / play 6 / — / — / (none).
//! Digivolve: (none).
//! Effect: 特徴に「マシーン型」を持つLv.6の自分のデジモンがいる間、このカードは色条件を無視して使用できる。【メイン】相手のデジモン1体を≪退化3≫。その後、自分の手札かトラッシュから、特徴に「サイボーグ型」を持つカード1枚を特徴に「マシーン型」を持つLv.6の自分のデジモン1体の進化元の下に置くことで、DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_066::DEDIGI_PICK;

use crate::decision::prompt::catalog::ex3_066::CYBORG_PICK;
use crate::decision::prompt::catalog::ex3_066::DELETE_PICK;
use crate::decision::prompt::catalog::ex3_066::HOST_PICK;

/// A level-6 Digimon with [Machine] in its traits (top-card read).
fn lv6_machine(def: &FieldCard<'_>) -> bool {
    def.is_digimon()
        && def.is_level(6)
        && crate::card_query::catalog::ex3_066::TRAIT_EXACT_1.matches(&def)
}

/// "While you have a level 6 [Machine] Digimon in play" (battle area).
fn has_lv6_machine(pctx: &PersistentCtx) -> bool {
    pctx.game
        .battle(pctx.controller)
        .filter_map(|i| top_card_def(pctx.game, pctx.registry, i.iid()))
        .any(|d| lv6_machine(&d))
}

/// A card with [Cyborg] in its traits (off-field read = printed traits, A7-alias-aware).
fn cyborg_card(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_066::TRAIT_EXACT_2.matches(&def)
}

/// The optional "by placing 1 [Cyborg] card …, delete 1 of your opponent's Digimon with 6000 DP or
/// less" clause. Run in the CONTINUATION, on the POST-＜De-Digivolve＞ board (§15-8-3-7) —
/// the peel is what takes a target from 7000 DP down to 5000 and INTO this clause's range, and how
/// far it peels is the controller's §16-12 declaration, so the pre-op candidate list this used to
/// build could not be right (its own header called that out as a snapshot approximation).
static PLACE_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: |d| cyborg_card(&d),
        count: CostCardCount::UpTo(1),
        pick: CostMixedCardPick::Together(&CYBORG_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| lv6_machine(&d))
                    })
                    .collect()
            },
            prompt: &HOST_PICK,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let delete_cands = ctx.all_digimons(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            );
            if delete_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(victim) = ctx
                .pick_from_iids_prompt(delete_cands, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }
    }),
});

static MAIN_EFFECT_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
            .map(|iid| Op::DeDigivolve { iid, max: 3 })
            .into_iter()
            .collect())
    },
    next: &PLACE_THEN_DELETE_STAGES,
};

pub static CARD: CardDef = CardDef {
    number: "EX3-066",
    name: "ハイパームゲンキャノン",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Black],
    play_cost: CardNumber::new(6),
    color_waiver: Some(has_lv6_machine),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, by placing 1 card with [Cyborg] in its traits from your hand or trash under 1 of your level 6 Digimon with [Machine] in its traits as its bottom digivolution card, delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【メイン】相手のデジモン1体を≪退化3≫。その後、自分の手札かトラッシュから、特徴に「サイボーグ型」を持つカード1枚を特徴に「マシーン型」を持つLv.6の自分のデジモン1体の進化元の下に置くことで、DP6000以下の相手のデジモン1体を消滅させる。",
                "【主要】將對方1隻數碼寶貝《退化3》。之後，從我方的手牌或廢卡區中，將1張擁有「生化型」特徵的卡片放置在我方1隻擁有「機械型」特徵Lv.6的數碼寶貝的進化元下面，消滅對方1隻DP值6000以下的數碼寶貝。",
                "【主要】将对方的1只数码宝贝《退化3》。此后，可从我方的手牌或废弃区中，将1张拥有“改造型”特征的卡牌置于我方1只拥有“机械型”特征的Lv.6数码宝贝的进化源最下方，并消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_EFFECT_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_EFFECT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A level-6 [Machine] Digimon (the host + colour-waiver source).
    static MACH6: CardDef = CardDef {
        number: "T-M6",
        name: "Machine6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static CYBORG: CardDef = CardDef {
        number: "T-CYB",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // Opponent stack cards.
    static O3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static O4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static O5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A small ≤6000 opponent Digimon (the delete target).
    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // color_waiver: a Lv.6 [Machine] Digimon in play lets the card be used with no red/black in play.
    #[test]
    fn color_waiver_live_with_lv6_machine() {
        let reg = Registry::new(vec![&CARD, &MACH6]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(!has_lv6_machine(&pctx), "no Lv.6 [Machine] yet → no waiver");
        g.players[0].battle.push(inst(1, &["T-M6"]));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(
            has_lv6_machine(&pctx),
            "Lv.6 [Machine] in play → waiver live"
        );
    }

    // [Main]: ＜De-Digivolve 3＞ an opponent Digimon, then place a [Cyborg] from hand under the Lv.6
    // [Machine] host and delete a ≤6000 opponent Digimon.
    #[test]
    fn main_dedigivolves_places_and_deletes() {
        let reg = Registry::new(vec![&CARD, &SRC_RED, &MACH6, &CYBORG, &O3, &O4, &O5, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-M6"])); // Lv.6 [Machine] host
        g.players[0].hand = vec!["EX3-066".into(), "T-CYB".into()];
        // Opponent: a 3-card stack (＜De-Digivolve 3＞ target) + a ≤6000 delete target.
        g.players[1]
            .battle
            .push(inst(10, &["T-O3", "T-O4", "T-O5"]));
        g.players[1].battle.push(inst(11, &["T-WK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        //  the ＜De-Digivolve＞ pick offers the sourceless iid 11 as well (marked,
        // not hidden), so it and the post-peel delete pick can hold the same option set. They
        // are sequential — peel first — so track which one this is.
        let mut peeled = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options == vec![1] {
                        e.answer_choice(Answer::Iids(vec![1])) // the Lv.6 [Machine] host (p0's own)
                    } else if !peeled && options.contains(&10) {
                        peeled = true;
                        e.answer_choice(Answer::Iids(vec![10])) // the ＜De-Digivolve＞ target
                    } else if options.contains(&11) {
                        // The ≤6000 delete pick. It runs POST-peel, so 10 (now a
                        // 2000-DP Lv.3) is in range too — pick 11 to keep the assertions below.
                        e.answer_choice(Answer::Iids(vec![11]))
                    } else if !options.is_empty() {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    } else {
                        e.answer_choice(Answer::Bool(true))
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // ＜De-Digivolve 3＞ peeled the 3-stack down to its base (stopping at the Lv.3 floor).
        let deemed = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("10 present");
        assert_eq!(
            deemed.stack(),
            &["T-O3".to_string()],
            "＜De-Digivolve 3＞ peeled to the Lv.3 base"
        );
        // The [Cyborg] card was placed under the host as its BOTTOM digivolution card.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host present");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-CYB"),
            "[Cyborg] placed as bottom"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CYB".to_string()),
            "the [Cyborg] left the hand"
        );
        // The ≤6000 opponent Digimon was deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤6000 opponent Digimon was deleted"
        );
    }

    // The ≤6000-DP candidate set is read AFTER the peel. Here the opponent's ONLY
    // Digimon is a 9000-DP top over a Lv.3 base — out of range before the ＜De-Digivolve＞, in range
    // (2000 DP) after it. Reverting the clause to the pre-op board makes `delete_cands` empty, the
    // §15-7 gate is never offered, and nothing is placed or deleted.
    #[test]
    fn the_peel_brings_a_9000_dp_target_into_the_delete_range() {
        let reg = Registry::new(vec![&CARD, &MACH6, &CYBORG, &O3, &O5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-M6"])); // Lv.6 [Machine] host + colour waiver
        g.players[0].hand = vec!["EX3-066".into(), "T-CYB".into()];
        // The opponent's only Digimon: 9000 DP now, 2000 DP once the Lv.5 top comes off.
        g.players[1].battle.push(inst(10, &["T-O3", "T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
            {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if !options.is_empty() => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseMaterials { .. } => {
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the peel put a legal delete target on the board, so the clause must be offered"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the de-digivolved 2000-DP Digimon was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_bottom())
                .map(String::as_str),
            Some("T-CYB"),
            "the [Cyborg] cost was actually paid under the host"
        );
    }

    // With no Lv.6 [Machine] host, the optional place/delete clause is never offered — only the
    // ＜De-Digivolve 3＞ happens.
    #[test]
    fn no_host_only_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &SRC_RED, &CYBORG, &O3, &O4, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-RED"])); // red source, but NOT a Lv.6 [Machine]
        g.players[0].hand = vec!["EX3-066".into(), "T-CYB".into()];
        g.players[1].battle.push(inst(10, &["T-O3", "T-O4"]));
        g.players[1].battle.push(inst(11, &["T-WK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_gate,
            "no Lv.6 [Machine] host → the place/delete clause is not offered"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤6000 opponent Digimon survives (no delete)"
        );
    }

    // §15-7-5 (裁決 99): the ≤6000-DP delete target is the BENEFIT, so having none does not close
    // the place gate — the [Cyborg] card is still placed as the cost.
    #[test]
    fn the_place_gate_is_offered_with_no_delete_target() {
        let reg = Registry::new(vec![&CARD, &MACH6, &CYBORG, &O5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-M6"])); // the Lv.6 [Machine] host
        g.players[0].hand = vec!["EX3-066".into(), "T-CYB".into()];
        // The only opponent Digimon is a 9000-DP Lv.5 with nothing under it: the ＜De-Digivolve 3＞
        // can't peel it any lower, so it stays out of the ≤6000 range.
        g.players[1].battle.push(inst(10, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials { .. } => {
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                // The ＜De-Digivolve＞ target then the host — each a single forced candidate.
                DecisionKind::ChooseDigimon { options, .. } => {
                    if d.prompt.label.as_ref() == Some(&HOST_PICK) {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert!(
            saw_gate,
            "the place cost was offered even with nothing to delete"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack_bottom().map(String::as_str) == Some("T-CYB")),
            "the [Cyborg] card really was placed as the bottom digivolution card"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000-DP Digimon was never a delete candidate"
        );
    }

    // Box coverage: effect[1] `[Security]` — p0 attacks the security stack, p1's revealed
    // Hyper Infinity Cannon runs the same body from p1's seat (so "your opponent" = p0).
    #[test]
    fn security_dedigivolves_places_and_deletes() {
        let reg = Registry::new(vec![&CARD, &MACH6, &CYBORG, &O3, &O4, &O5, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        // p0 (the attacking side, "your opponent" from the security effect's seat).
        g.players[0].battle.push(inst(1, &["T-O3", "T-O4", "T-O5"])); // attacker + ＜De-Digivolve＞ target
        g.players[0].battle.push(inst(2, &["T-WK"])); // the ≤6000 delete target
        // p1 (the security owner): the Lv.6 [Machine] host and a [Cyborg] to place.
        g.players[1].battle.push(inst(10, &["T-M6"]));
        g.players[1].hand = vec!["T-CYB".into()];
        g.players[1].security = vec!["EX3-066".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![1]), // ＜De-Digivolve 3＞ the 3-stack attacker
                // §16-12: declare the full peel — what the engine used to do on its own.
                // It comes SECOND: the declaration is part of applying the op, and the whole
                // "by placing …, delete …" clause now runs after it, on the settled board.
                Answer::Number(2),
                Answer::Indices(vec![0, 1]), // Card and host.
                Answer::Iids(vec![2]),       // the ≤6000 delete target
            ],
        );
        let c = e.committed();
        let peeled = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the attacker is still on the board");
        assert_eq!(
            peeled.stack(),
            &["T-O3".to_string()],
            "＜De-Digivolve 3＞ peeled the attacker to its Lv.3 base"
        );
        let host = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host present");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-CYB"),
            "the [Cyborg] was placed as the bottom digivolution card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ≤6000 Digimon on the attacking side was deleted"
        );
    }
}
