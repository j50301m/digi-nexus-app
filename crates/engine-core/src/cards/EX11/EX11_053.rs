//! EX11-053 Omekamon（オメカモン） — Digimon / White / Lv.4 / DP 5000 / play cost 5 / Champion / Data /
//!   [Puppet]·[X Antibody]·[LIBERATOR].
//! Digivolve: (none printed)
//! [Effect]
//!   [On Play] By placing 1 [Royal Knight] trait Digimon card from your hand as the bottom
//!     digivolution card of any of your [King Drasil_7D6]s on the field, ＜Draw 1＞.
//!   [On Deletion] If you have 1 or fewer security cards, you may play 1 [Omnimon (X Antibody)] from
//!     your hand or under your [King Drasil_7D6]s on the field without paying the cost. Then, place
//!     this card as the played Digimon's bottom digivolution card.
//!   (Rule) Name: Also treated as [X Antibody].
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q5907, §15-7, §15-7-2, §2-3-1-4, §2-3-4-3, §2-3-4-4.

use crate::card_query::catalog::ex11_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_053::PLACE_GATE;
use crate::decision::prompt::catalog::ex11_053::PLACE_HAND_PICK;
use crate::decision::prompt::catalog::ex11_053::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::ex11_053::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_053::PLAY_PICK;

/// "[Royal Knight] trait Digimon card" — the [On Play] hand-placement candidate.
fn royal_knight_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex11_053::TRAIT_EXACT_1.matches(&d)
}

/// "[Omnimon (X Antibody)]" Digimon card (alias-aware name-contains) — the [On Deletion] play target.
fn omnimon_x(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_OMNIMON_X_ANTIBODY.matches(&d)
}

/// Whether the field instance `iid` is a [King Drasil_7D6] (bare-bracket exact name, alias-aware).
fn is_king_drasil(ctx: &Ctx, iid: Iid) -> bool {
    field_top_card_def(ctx.game, ctx.registry, iid)
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

/// The printed "area" includes the explicitly named breeding-area host.
fn king_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .map(|inst| inst.iid())
        .filter(|iid| is_king_drasil(ctx, iid.clone()))
        .collect()
}

static ON_PLAY_PLACE_ROYAL_KNIGHT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: royal_knight_digimon,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_HAND_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| king_hosts(ctx),
            prompt: &PLACE_HOST_PICK,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

fn on_deletion_play_omnimon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you have 1 or fewer security cards."
    if ctx.game.security_len(p) > 1 {
        return Ok(Outcome::Nothing);
    }
    // Candidate [Omnimon (X Antibody)]: (a) in hand, (b) under a field [King Drasil_7D6] (below top).
    let mut srcs: Vec<SelectionSource> = Vec::new();
    let mut cards: Vec<CardId> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(omnimon_x) {
            srcs.push(SelectionSource::Hand(i));
            cards.push(c.clone());
        }
    }
    for king in king_hosts(ctx) {
        if let Some(inst) = ctx
            .game
            .battle(p)
            .chain(ctx.game.breeding(p))
            .find(|inst| inst.iid() == king)
        {
            for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
                if omnimon_x(d) {
                    srcs.push(SelectionSource::Under {
                        host: king.clone(),
                        position: idx,
                    });
                    cards.push(source_id.to_string());
                }
            }
        }
    }
    // "you may play" — an optional labeled gate; no candidate ⇒ nothing to play ⇒ skip.
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.choose_card_sources_prompt(&srcs, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let play_op = match selected {
            SelectedSource::Hand(index) => Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            SelectedSource::Under(card) => Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },

            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::then_sequence(
            vec![play_op],
            move |ctx, applied| {
                let Some(played_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // blocked play — there is no "played Digimon" to place under
                };
                // Use the original source; another same-number copy cannot replace it.
                let Some(trash_index) = ctx.source_trash_index() else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Choose,
                    player: p,
                    host: played_iid,
                    indices: vec![trash_index],
                    below_top: false,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-053",
    name: "オメカモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::LIBERATOR,
    ],
    also_named: &["X抗体"], // (Rule) Name: Also treated as [X Antibody] (Q5907)
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By placing 1 [Royal Knight] trait Digimon card from your hand as the bottom digivolution card of any of your [King Drasil_7D6]s on the field, ＜Draw 1＞.",
                "【登場時】自分の手札から、特徴に「ロイヤルナイツ」を持つデジモンカード1枚をエリアの自分の「イグドラシル_7D6」の進化元の下に置くことで、≪1ドロー≫。",
                "【登場時】從我方手牌中，將1張擁有「皇家騎士」特徵的數碼寶貝卡放置在我方區域中的「世界樹＿7D6」進化元下面，《1抽》。",
                "【登场时】可从我方的手牌中，将1张拥有“皇家骑士”特征的数码宝贝卡牌置于我方区域中的“世界树_7D6”进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you have 1 or fewer security cards, you may play 1 [Omnimon (X Antibody)] from your hand or under your [King Drasil_7D6]s on the field without paying the cost. Then, place this card as the played Digimon's bottom digivolution card.",
                "【消滅時】自分のセキュリティが1枚以下なら、自分の手札かエリアの自分の「イグドラシル_7D6」の下から、「オメガモンX抗体」1枚をコストを支払わずに登場できる。その後、このカードを登場したデジモンの進化元の下に置く。",
                "【消滅時】若自己安全區卡片在1張以下，從我方手牌中或從我方區域中的「世界樹＿7D6」下面，1張「奧米加獸X抗體」不需耗費消耗值即可登場。之後，將這張卡片放置在登場的數碼寶貝進化元下面。",
                "【消灭时】若我方持有的安防卡牌不多于1张，则可以从我方手牌中或我方区域中的“世界树_7D6”下方，不支付费用登场1张“奥米加兽X抗体”。此后，将此卡牌置于登场数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_PLACE_ROYAL_KNIGHT_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_omnimon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KING: CardDef = CardDef {
        number: "T-KING",
        name: "イグドラシル_7D6",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "アルファモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static OMNIMON_X: CardDef = CardDef {
        number: "T-OMNIX",
        name: "オメガモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A DISTINCT deck-top card for the ＜Draw 1＞, so the drawn card is telling apart from the placed
    // [Royal Knight] (both would be "T-RK" otherwise, making the "left the hand" / "drew 1" checks
    // indistinguishable).
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a [Royal Knight] hand card under a field [King Drasil_7D6] → Draw 1.
    #[test]
    fn on_play_places_rk_under_king_and_draws() {
        let reg = Registry::new(vec![&CARD, &KING, &RK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-KING"])); // a field [King Drasil_7D6]
        g.players[0].hand = vec!["EX11-053".into(), "T-RK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // ＜Draw 1＞ pulls a DISTINCT card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the RK hand card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the King host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let king = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("King survives");
        assert_eq!(
            king.stack(),
            vec!["T-RK".to_string(), "T-KING".to_string()],
            "the [Royal Knight] was placed at the BOTTOM of King's stack"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RK".to_string()),
            "the RK left the hand"
        );
        // ＜Draw 1＞ pulled the distinct deck-top card into the hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1"
        );
    }

    #[test]
    fn on_play_places_rk_under_king_and_draws_in_breeding() {
        let reg = Registry::new(vec![&CARD, &KING, &RK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(1, &["T-KING"])); // a field [King Drasil_7D6]
        g.players[0].hand = vec!["EX11-053".into(), "T-RK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // ＜Draw 1＞ pulls a DISTINCT card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the RK hand card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the King host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let king = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 1)
            .expect("King survives");
        assert_eq!(
            king.stack(),
            vec!["T-RK".to_string(), "T-KING".to_string()],
            "the [Royal Knight] was placed at the BOTTOM of King's stack"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RK".to_string()),
            "the RK left the hand"
        );
        // ＜Draw 1＞ pulled the distinct deck-top card into the hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1"
        );
    }

    // A Tamer whose [Main] deletes iid 5 — the effect deletion that fires the [On Deletion] box.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::White],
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
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [On Deletion] (effect index 1) end-to-end: Omekamon really dies, the [Omnimon (X Antibody)] is
    // really played, and the dead Omekamon really ends up as its bottom digivolution card.
    #[test]
    fn on_deletion_end_to_end_plays_omnimon_and_buries_self() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(5, &["EX11-053"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].hand = vec!["T-OMNIX".into()];
        g.players[0].security = vec![]; // 0 ≤ 1 → the clause is live
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the sole [Omnimon (X Antibody)]
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "Omekamon was deleted"
        );
        let omni = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-OMNIX"))
            .expect("[Omnimon (X Antibody)] entered play");
        assert_eq!(
            omni.stack_bottom().map(String::as_str),
            Some("EX11-053"),
            "the dead Omekamon became its BOTTOM digivolution card (Q5907)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX11-053"),
            "…so it left the trash"
        );
        assert_eq!(c.memory, 5, "the play was free");
    }

    // [On Deletion]: ≤1 security → play [Omnimon (X Antibody)] from hand free, then bury this Omekamon
    // (from the trash) under the played Omnimon. Driven via a synthetic Event::Deleted + answers.
    #[test]
    fn on_deletion_plays_omnimon_and_buries_self() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].security = vec![]; // 0 ≤ 1 satisfied
        g.players[0].hand = vec!["T-OMNIX".into()];
        g.players[0].trash = vec!["EX11-053".into()]; // this card, just deleted
        // Answers: yes to the play gate, then pick the sole [Omnimon (X Antibody)] (index 0).
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None, // [On Deletion]: self is gone
            Some("EX11-053".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 5,
                    top: "EX11-053".into(),
                    owner: 0,
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        )
        .test_from_trash(0))
        .test_activation();
        // Step 1 is the play; the bury host comes from the play's own report.
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_deletion_play_omnimon(&ctx).expect("no pause")
        else {
            panic!("expected the two-step play-then-bury shape");
        };
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::PlayCardFromZone {
                    zone: Zone::Hand,
                    index: 0,
                    payment: Payment::WithoutPaying,
                    ..
                }
            )),
            "plays [Omnimon (X Antibody)] from hand for free"
        );
        match then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Played(
                ctx.game.test_reference(40),
            )]),
        )
        .expect("no pause in step 2")
        {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::PlaceTrashCardsUnder { host: expected_instance_0, indices, below_top: false, .. } if expected_instance_0.eq(&ctx.game.test_reference(40)) && (indices == &vec![0]))),
                "buries this Omekamon under the Digimon the play really created, got {ops:?}"
            ),
            other => panic!("expected the bury, got {other:?}"),
        }
        // A blocked play (§15-1-3 lock / BT14-017's DP threshold) reports no instance — no host,
        // so this card is not buried under a stranger. A fresh Ctx: the first run consumed the
        // answer cursor.
        let ctx2 = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX11-053".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 5,
                    top: "EX11-053".into(),
                    owner: 0,
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        )
        .test_from_trash(0))
        .test_activation();
        let crate::OutcomeData::ThenSequence { then, .. } =
            on_deletion_play_omnimon(&ctx2).expect("no pause")
        else {
            panic!("expected the two-step play-then-bury shape");
        };
        assert!(
            matches!(
                then(
                    &ctx2,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a blocked play leaves no host to bury this card under"
        );
    }

    // [On Deletion] negative: >1 security ⇒ the box does nothing.
    #[test]
    fn on_deletion_more_than_one_security_no_op() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].security = vec!["T-OMNIX".into(), "T-OMNIX".into()]; // 2 > 1
        g.players[0].hand = vec!["T-OMNIX".into()];
        g.players[0].trash = vec!["EX11-053".into()];
        let answers: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX11-053".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 5,
                    top: "EX11-053".into(),
                    owner: 0,
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                on_deletion_play_omnimon(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            ">1 security ⇒ the [On Deletion] does nothing"
        );
    }

    // Whether "this card" is still in the trash belongs to the "Then, place …" step, not to the
    // play: rescued out of the trash, the free play is still offered and only the placement is lost.
    #[test]
    fn the_play_is_offered_even_when_this_card_left_the_trash() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].security = vec![];
        g.players[0].hand = vec!["T-OMNIX".into()];
        g.players[0].trash = vec![]; // rescued out of the trash before this box resolved
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX11-053".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 5,
                    top: "EX11-053".into(),
                    owner: 0,
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_deletion_play_omnimon(&ctx).expect("no pause")
        else {
            panic!("the free play is still offered");
        };
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::PlayCardFromZone { index: 0, .. })),
            "the [Omnimon (X Antibody)] is played anyway"
        );
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Played(
                        ctx.game.test_reference(40)
                    )])
                )
                .expect("no pause in step 2"),
                crate::OutcomeData::Nothing
            ),
            "only the placement is skipped — this card is not in the trash"
        );
    }

    // The play-from-under branch: [Omnimon (X Antibody)] sits under a [King Drasil_7D6], the play
    // reports the instance it became, and the dead Omekamon is buried under THAT instance.
    #[test]
    fn on_deletion_plays_omnimon_from_under_king_and_buries_self() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X, &KING, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(5, &["EX11-053"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].battle.push(inst(3, &["T-OMNIX", "T-KING"]));
        g.players[0].security = vec![];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the sole candidate: the one under the King
            ],
        );
        let c = e.committed();
        let omni = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-OMNIX"))
            .expect("[Omnimon (X Antibody)] was played from under the King");
        assert_eq!(
            omni.stack_bottom().map(String::as_str),
            Some("EX11-053"),
            "the dead Omekamon became the played instance's BOTTOM digivolution card"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-KING".to_string()]),
            "the King kept its top and lost the card that was played"
        );
    }

    #[test]
    fn on_deletion_plays_omnimon_from_under_king_and_buries_self_in_breeding() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X, &KING, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(5, &["EX11-053"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].breeding.push(inst(3, &["T-OMNIX", "T-KING"]));
        g.players[0].security = vec![];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the sole candidate: the one under the King
            ],
        );
        let c = e.committed();
        let omni = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-OMNIX"))
            .expect("[Omnimon (X Antibody)] was played from under the King");
        assert_eq!(
            omni.stack_bottom().map(String::as_str),
            Some("EX11-053"),
            "the dead Omekamon became the played instance's BOTTOM digivolution card"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-KING".to_string()]),
            "the King kept its top and lost the card that was played"
        );
    }
}
