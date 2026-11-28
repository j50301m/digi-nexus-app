//! BT9-105 Soul Digitalization（デジタライズ・オブ・ソウル） — Black Option, play cost 5.
//! Effect: [Main] Reveal the top 3 cards of your deck. Choose 1 Digimon card with [X Antibody] in its
//!         traits among them, and delete 1 of your opponent's Digimon whose play cost is less than or
//!         equal to the chosen card's play cost. Trash the revealed cards. Then, place 1 card with
//!         [X Antibody] in its traits from your trash under 1 of your Digimon with [X Antibody] in its
//!         traits as its bottom digivolution card.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Security]` "Activate this card's [Main] effect": the SAME body runs.
//!
//! References: Q1912, §15-8-3-7, §4-4-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_105::CHOOSE_REVEALED;
use crate::decision::prompt::catalog::bt9_105::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_105::PLACE_CARD;
use crate::decision::prompt::catalog::bt9_105::PLACE_HOST;

/// "with [X Antibody] in its traits" — the §A7 trait STRING `"X-Antibody"` (HYPHEN).
fn x_antibody(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt9_105::TRAIT_EXACT_1.matches(&d)
}

fn soul_digitalization(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        delete_from_revealed,
    ))
}

fn delete_from_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let mut ops = Vec::new();
    let reveal = ctx.revealed(&batch.clone());
    // "Choose 1 Digimon card with [X Antibody] in its traits among them" → its play cost = threshold.
    let chosen_offset = pick_cards_from_revealed_where(
        ctx,
        &reveal,
        |r| r.is_digimon_card() && x_antibody(r),
        1,
        1,
        &CHOOSE_REVEALED,
    )?
    .first()
    .copied();
    if let Some(card) = chosen_offset.and_then(|o| revealed_at(&reveal, o)) {
        let threshold = card.play_cost();
        // 2. delete 1 opponent Digimon whose play cost ≤ the chosen card's play cost
        //    (mandatory if a valid target exists; auto-no-op when the pool is empty).
        // Ruling 57 (2) — a DERIVED cap whose reference card has NO play cost: the numeric
        // comparison cannot be established, so NO card satisfies it (not 0, which would let a real
        // play-cost-0 Digimon through, and not infinity, which has no basis at all). PROVENANCE:
        // Derived from official distinction between absence and numeric play cost; no direct
        // card-specific Q&A located.
        let cap = threshold;
        if cap.exists()
            && let Some(iid) = ctx.with_revealed(
                &reveal,
                ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().max_play_cost(cap),
                    false,
                    &DELETE_PICK,
                ),
            )?
        {
            ops.push(Op::Delete { iid });
        }
    }
    ops.push(Op::TrashRevealed { batch });
    // ── 4. runs once the delete and the trash have landed ──
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        place_x_antibody_under(ctx)
    }))
}

/// "Then, place 1 card with [X Antibody] in its traits from your trash under 1 of your Digimon with
/// [X Antibody] in its traits as its bottom digivolution card." The trash is read as it stands when
/// this step resolves — a card revealed-and-trashed by the earlier step is simply there (Q1912).
fn place_x_antibody_under(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let place_cands: Vec<(CardId, usize)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| x_antibody(&d)))
        .map(|(i, c)| (c.clone(), i))
        .collect();
    // The host: 1 of your Digimon with [X Antibody] in its traits.
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| x_antibody(&d)))
        .collect();
    if place_cands.is_empty() || hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = place_cands.iter().map(|(c, _)| c.clone()).collect();
    // Mandatory "place 1 …" (not "you may") — min 1.
    let Some((_, trash_index)) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &PLACE_CARD)?
        .first()
        .and_then(|&ci| place_cands.get(ci))
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: p,
        host,
        indices: vec![trash_index],
        below_top: false, // §4-4-2: as the BOTTOM digivolution card
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-105",
    name: "デジタライズ・オブ・ソウル",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(5),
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
                "[Main] Reveal the top 3 cards of your deck. Choose 1 Digimon card with [X Antibody] in its traits among them, and delete 1 of your opponent’s Digimon whose play cost is less than or equal to the chosen card's play cost. Trash the revealed cards. Then, place 1 card with [X Antibody] in its traits from your trash under 1 of your Digimon with [X Antibody] in its traits as its bottom digivolution card.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つデジモンカード1枚の登場コスト以下の相手のデジモン1体を消滅させる。オープンしたカードは破棄する。その後、自分のトラッシュから特徴に「X抗体」を持つカード1枚を特徴に「X抗体」を持つ自分のデジモン1体の進化元の下に置く。",
                "【主要】從我方卡組最上面翻開3張卡片。消滅對方1隻登場消耗值低於其中1張擁有「X抗體」特徵的數碼寶貝卡的數碼寶貝。廢除翻開的卡片。之後，從我方廢卡區中，將1張擁有「X抗體」特徵的卡片放置在我方1隻擁有「X抗體」特徵的數碼寶貝的進化元下面。",
                "【主要】翻开我方卡组最上方的3张卡牌。消灭对方1只登场费用不高于其中1张拥有“X抗体”特征的数码宝贝卡牌的数码宝贝。翻开的卡牌丢弃。此后，从我方的废弃区中将1张拥有“X抗体”特征的卡牌置于我方1只拥有“X抗体”特征的数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| soul_digitalization(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| soul_digitalization(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black [X-Antibody] Lv.6 card, play cost 12 — the revealed pick (threshold 12) AND a place-under
    // source if trashed.
    static XANTI6: CardDef = CardDef {
        number: "T-X6",
        name: "Xantimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A black source on the field (colour requirement) that is ALSO [X-Antibody] (a place-under host).
    static HOSTX: CardDef = CardDef {
        number: "T-HX",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A junk (non-X) card to fill the reveal.
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon with play cost 10 (≤12 deletable) and play cost 14 (>12 not deletable).
    static OPP10: CardDef = CardDef {
        number: "T-O10",
        name: "Opp10",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static OPP14: CardDef = CardDef {
        number: "T-O14",
        name: "Opp14",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: reveal 3 (top = XANTI6, cost 12), delete the opp cost-10 (≤12, the cost-14 is excluded),
    // trash all 3, then place the just-trashed XANTI6 under the host [X-Antibody] Digimon as bottom dv.
    #[test]
    fn main_full_flow_chooses_threshold_deletes_trashes_and_places_revealed_under() {
        let reg = Registry::new(vec![&CARD, &XANTI6, &HOSTX, &JUNK, &OPP10, &OPP14]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        // deck top→bottom: XANTI6 (offset 0), JUNK (1), JUNK (2). Vec tail = top.
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into(), "T-X6".into()];
        g.players[0].battle.push(inst(1, "T-HX")); // black [X-Antibody] host (colour req + host)
        g.players[0].hand = vec!["BT9-105".into()];
        g.players[1].battle.push(inst(10, "T-O10")); // cost 10 (≤12 deletable)
        g.players[1].battle.push(inst(11, "T-O14")); // cost 14 (>12, not a target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // choose the revealed [X-Antibody] Digimon (only XANTI6).
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|o| o == "T-X6") && options.len() == 1 =>
                {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                // delete pick: only the cost-10 opp (cost-14 excluded by max_play_cost(12)).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "cost-14 opp is above the threshold");
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "all three public cards held outside drawable deck before deletion"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // place-card pick: choose the just-trashed XANTI6 (Q1912).
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|o| o == "T-X6") =>
                {
                    let idx = options
                        .iter()
                        .position(|o| o == "T-X6")
                        .expect("X6 offered");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                // place-host pick: the host [X-Antibody] Digimon (iid 1).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-10 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-14 opp survives"
        );
        // XANTI6 is now the BOTTOM digivolution card of the host (index 0), top still the host.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-X6"),
            "XANTI6 placed as bottom dv card"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-HX"),
            "the host's top is unchanged"
        );
        // The 2 JUNK cards are in the trash (the XANTI6 left the trash for under the host).
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-JUNK").count(),
            2,
            "both JUNK in trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-X6"),
            "XANTI6 left the trash (placed under)"
        );
    }

    // [Main]: no [X-Antibody] Digimon among the revealed 3 ⇒ no choice ⇒ no delete; cards still trash;
    // an EXISTING trash [X-Antibody] card may still be placed under the host.
    #[test]
    fn main_no_revealed_x_skips_delete_but_places_existing_trash_card() {
        let reg = Registry::new(vec![&CARD, &XANTI6, &HOSTX, &JUNK, &OPP10]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into(), "T-JUNK".into()]; // no X among top 3
        g.players[0].battle.push(inst(1, "T-HX")); // host
        g.players[0].hand = vec!["BT9-105".into()];
        g.players[0].trash = vec!["T-X6".into()]; // an existing trash [X-Antibody] card
        g.players[1].battle.push(inst(10, "T-O10"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // only the place-card pick (XANTI6 in trash) + the host pick happen.
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|o| o == "T-X6") =>
                {
                    let idx = options
                        .iter()
                        .position(|o| o == "T-X6")
                        .expect("X6 offered");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no chosen card ⇒ no delete"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-X6"),
            "existing trash X placed as bottom dv"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-JUNK").count(),
            3,
            "3 JUNK trashed"
        );
    }

    // The place-card pick is a continuation over the trash as it stands after the reveal
    // was trashed — the just-trashed XANTI6 is offered (Q1912) and the pre-existing non-X JUNK is
    // not; the exact option list is [XANTI6] and it lands under the host.
    #[test]
    fn continuation_offers_only_the_just_trashed_revealed_x_card() {
        let reg = Registry::new(vec![&CARD, &XANTI6, &HOSTX, &JUNK, &OPP14]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into(), "T-X6".into()];
        g.players[0].trash = vec!["T-JUNK".into()]; // a pre-existing NON-X trash card
        g.players[0].battle.push(inst(1, "T-HX"));
        g.players[0].hand = vec!["BT9-105".into()];
        g.players[1].battle.push(inst(11, "T-O14")); // cost 14 > 12: no delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut place_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            // The revealed pick carries the reveal on its prompt; the place pick (a continuation
            // over the trash) does not.
            let over_reveal = !d.prompt.revealed.is_empty();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } if over_reveal => {
                    e.answer_choice(Answer::Indices(vec![0])) // XANTI6 alone among the top 3
                }
                DecisionKind::ChooseCards { options, .. } => {
                    place_options = Some(options.clone());
                    let idx = options.iter().position(|o| o == "T-X6").expect("X6");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            place_options,
            Some(vec!["T-X6".to_string()]),
            "the place pick offered exactly the just-trashed X card"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-X6"),
            "the just-trashed XANTI6 was placed as the bottom dv card"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-JUNK").count(),
            3,
            "the trash holds the pre-existing JUNK + the 2 revealed JUNK"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-X6"),
            "XANTI6 left the trash (placed under)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-14 opp was never a delete target"
        );
    }

    // [Security] activates the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &XANTI6, &HOSTX, &JUNK, &OPP10]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(99, "T-O10")); // p1 attacker
        g.players[0].security = vec!["BT9-105".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into(), "T-X6".into()];
        g.players[0].battle.push(inst(1, "T-HX")); // p0 host
        g.players[1].battle.push(inst(10, "T-O10")); // p0 can delete it (cost 10 ≤ 12)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 99,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|o| o == "T-X6") && options.len() == 1 =>
                {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|o| o == "T-X6") =>
                {
                    let idx = options
                        .iter()
                        .position(|o| o == "T-X6")
                        .expect("X6 offered");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] activated [Main]: deleted opp"
        );
    }
}
