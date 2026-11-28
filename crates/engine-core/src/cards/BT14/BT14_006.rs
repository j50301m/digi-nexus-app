//! BT14-006 Bowmon（バウモン） — Digimon (Digi-Egg) / Purple / Lv.2 / In-Training / [Lesser]·[X Antibody]·[SoC].
//! Effect: (none)
//! Inherited: [Your Turn] When a Digimon card with the [Dark Animal] or [SoC] trait is trashed from
//!            your hand, this Digimon may digivolve into that card.
//! Security: (none)
//! Q&A: Q2370 — a breeding-area Digimon is NOT a target (inherited boxes live only on battle-area
//!      carriers, so this is naturally satisfied). Q2371 — requirements are NOT ignored (only trash
//!      cards whose printed line accepts the carrier are offered). Q2372 — the digivolution cost IS
//!      paid through the shared normal-cost trash digivolution preparation.
//!
//! The actual HandTrashedByEffect batch limits the candidate card ids and counts. Requirements
//! and the chosen cost line are handled by the shared normal-cost executor. A legacy event with
//! no cards has no candidates; older unrelated trash cards cannot substitute for this batch.
//! The receipt is not a permanent identity for same-number cards moved before this trigger runs.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_006::DIGIVOLVE_PICK;

/// "[Dark Animal] or [SoC]" in its (effective) traits.
fn dark_animal_or_soc(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt14_006::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_006::TRAIT_EXACT_2.matches(&d)
}

fn inherited_hand_trash_digivolve(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::HandTrashedByEffect { player, ref cards } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "from YOUR hand"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let legal = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt14_006::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && dark_animal_or_soc(d),
    );
    // Match this actual batch's card counts against current trash, newest copies first.
    // CardId receipts do not establish permanent identity after another effect moves a copy.
    let mut remaining = cards.clone();
    let mut cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .rev()
        .filter_map(|(index, card)| {
            let pos = remaining.iter().position(|candidate| candidate == card)?;
            remaining.remove(pos);
            if !legal.contains(&index) {
                return None;
            }
            Some((index, card.clone()))
        })
        .collect();
    cands.reverse();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((trash_index, _)) = cands.get(j).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: p,
        target: me,
        trash_index,
        payment: Payment::PrintedCost { discount: 0 },
        requirements: crate::effect_evolution::catalog::bt14_006::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-006",
    name: "バウモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When a Digimon card with the [Dark Animal] or [SoC] trait is trashed from your hand, this Digimon may digivolve into that card.",
            "【自分のターン】自分の手札から、特徴に「魔獣型」/「SoC」を持つデジモンカードが破棄されたとき、このデジモンをそのカードに進化できる。",
            "【我方回合】從我方手牌中，擁有「魔獸型」/「SoC」特徵的數碼寶貝卡被廢除時，此數碼寶貝可以進化成該張卡片。",
            "【我方的回合】当从我方手牌中丢弃拥有“魔兽型”/“SoC”特征的数码宝贝卡牌时，可以将此数码宝贝进化成该卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_hand_trash_digivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier: a purple Lv.3 [Dark Animal] base, so a [Dark Animal] Lv.4 trash card's line accepts it.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    // A [Dark Animal] Lv.4 that digivolves from a purple Lv.3 for cost 2.
    static DARK4: CardDef = CardDef {
        number: "T-DA4",
        name: "DarkAnimal4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OLD_DARK4: CardDef = CardDef {
        number: "T-OLD4",
        name: "OldDarkAnimal4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // A Digimon whose [Main] trashes hand card index 0 by effect (fires HandTrashedByEffect).
    static TRASHER: CardDef = CardDef {
        number: "T-TR",
        name: "Trashmon",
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
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: c.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] a [Dark Animal] Digimon trashed from hand → digivolve the carrier into it (cost 2).
    #[test]
    fn digivolves_into_trashed_dark_animal() {
        let reg = Registry::new(vec![&CARD, &HOST, &DARK4, &OLD_DARK4, &TRASHER]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 30;
            // Carrier (Bowmon under HOST) + the trasher; the DARK4 to be trashed sits at hand idx 0.
            g.players[0].battle.push(inst(1, &["BT14-006", "T-HOST"]));
            g.players[0].battle.push(inst(2, &["T-TR"]));
            g.players[0].hand = vec!["T-DA4".into()];
            g.players[0].trash = vec![OLD_DARK4.number.into()];
            g.players[0].deck = vec!["T-HOST".into()]; // §8-1-3 draw
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseCards { options, .. } => {
                        assert_eq!(
                            options,
                            vec![DARK4.number.to_string()],
                            "only this batch, not the older eligible card"
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            let carrier = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("carrier");
            assert_eq!(
                carrier.stack_top().map(String::as_str),
                Some(if accept { DARK4.number } else { HOST.number }),
                "the carrier digivolved into the trashed [Dark Animal]"
            );
            assert_eq!(
                c.memory,
                if accept { 3 } else { 5 },
                "pay only for an accepted actual evolution"
            );
            assert!(
                c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == &OLD_DARK4.number.to_string())
            );
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == &DARK4.number.to_string()),
                !accept
            );
            assert_eq!(c.players[0].deck.len(), if accept { 0 } else { 1 });
        }
    }

    // A trashed card with neither trait → no offer.
    #[test]
    fn no_offer_for_non_trait_trashed_card() {
        static PLAIN4: CardDef = CardDef {
            number: "T-PL4",
            name: "Plain4",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &PLAIN4, &DARK4, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-006", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-TR"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].trash = vec![DARK4.number.into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(r, StepResult::Idle, "no trait card → no digivolve offer");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PL4"),
            "plain card just sits in trash"
        );
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-HOST"),
            "carrier unchanged"
        );
    }
}
