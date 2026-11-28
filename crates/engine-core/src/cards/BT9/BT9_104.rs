//! BT9-104 X Digivolution!（ゼヴォリューション！） — Black Option, play cost 3, traits: [X Antibody] (a TRAIT: the printed
//! card has no Form/Attribute/Digi-Type strip and prints it on the trait line under the name).
//! Effect: While you have a Digimon with [X Antibody] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] Reveal the top 3 cards of your deck. You may digivolve 1 of your Digimon into a
//!         Digimon card with [X Antibody] in its traits among them without paying its memory cost.
//!         Trash the rest. Then, place 1 card with [X Antibody] in its traits from your trash under 1
//!         of your Digimon with [X Antibody] in its traits as its bottom digivolution card.
//! Inherited: (none)
//! Security: [Security] You may reveal the top 3 cards of your deck. Add 1 card with [X Antibody] in
//!         its traits among them to your hand. Trash the rest.
//!
//! Q1911: the digivolution draw uses unrevealed cards. Q5976: pending When Digivolving
//! effects do not interrupt this card’s remaining processing.

use crate::card_query::catalog::bt9_104 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_104::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt9_104::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt9_104::PLACE_TRASH_PICK;
use crate::decision::prompt::catalog::bt9_104::SEC_REVEAL_GATE;
use crate::decision::prompt::catalog::bt9_104::SOURCE_PICK;

/// "[X Antibody] in its traits" — the §A7 TRAIT STRING `"X-Antibody"` (HYPHEN).
fn x_antibody_trait(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1)
}

/// `color_waiver`: while you control an [X Antibody]-trait Digimon, the black requirement is waived.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        x_antibody_trait(d)
    })
}

fn main_x_digivolution(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let sources: Vec<_> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|source| {
                    reveal.iter().any(|r| {
                        r.is_digimon_card()
                            && x_antibody_trait(r)
                            && ctx.revealed_digivolution_available(source, r)
                    })
                })
                .collect();
            let source = ctx
                .with_revealed(
                    &reveal,
                    ctx.pick_from_iids_prompt(sources, 1, 1, &SOURCE_PICK),
                )?
                .first()
                .cloned();
            let Some(source) = source else {
                return trash_revealed_then_place(batch);
            };
            let selected = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |r| {
                    r.is_digimon_card()
                        && x_antibody_trait(r)
                        && ctx.revealed_digivolution_available(&source, r)
                },
                0,
                1,
                &DIGIVOLVE_PICK,
            )?;
            let Some(offset) = selected.first().copied() else {
                return trash_revealed_then_place(batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveRevealed {
                    batch: batch.clone(),
                    offset,
                    target: source,
                }],
                move |_, _| trash_revealed_then_place(batch),
            ))
        },
    ))
}

fn trash_revealed_then_place(batch: RevealBatch) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashRevealed { batch }],
        |ctx, _| {
            let p = ctx.controller;
            let trash_cands: Vec<_> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, card)| ctx.registry.get(card).is_some_and(|d| x_antibody_trait(&d)))
                .map(|(index, card)| (index, card.clone()))
                .collect();
            let hosts = ctx.all_digimons(
                Filter::your_digimon().with_trait(&crate::card_query::catalog::bt9_104::PRINTED_1),
            );
            if trash_cands.is_empty() || hosts.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let options = trash_cands.iter().map(|(_, card)| card.clone()).collect();
            let selected = ctx.pick_from_cards_prompt(options, 1, 1, &PLACE_TRASH_PICK)?;
            let Some(&(index, _)) = selected.first().and_then(|pos| trash_cands.get(*pos)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(host) = ctx
                .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: p,
                host,
                indices: vec![index],
                below_top: false,
            }]))
        },
    ))
}

fn security_reveal_add(ctx: &ActivationCtx) -> RunResult {
    // "You MAY reveal the top 3" — the optional outer gate; on yes, add 1 [X Antibody]-trait card,
    // then trash the cards still in the public batch.
    ctx.activate_selection(&SEC_REVEAL_GATE, |ctx| {
        Ok(Outcome::reveal(
            ctx.controller,
            3,
            RevealRemainder::Trash,
            |ctx, batch| {
                let reveal = ctx.revealed(&batch.clone());
                let Some(offset) = pick_one_revealed(ctx, &reveal, x_antibody_trait)? else {
                    return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
                };
                Ok(Outcome::then_sequence(
                    vec![Op::AddRevealedToHand {
                        batch: batch.clone(),
                        offsets: vec![offset],
                    }],
                    move |_, _| Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }])),
                ))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-104",
    name: "ゼヴォリューション！",
    card_type: CardType::Option,
    colors: &[Color::Black],
    // [X Antibody] here is a TRAIT, not an attribute — the printed card has no
    // Form/Attribute/Digi-Type strip and puts it on the trait line under the name. The field is
    // load-bearing for this card's OWN last clause, which says "place 1 CARD with [X Antibody] in
    // its traits from your trash" — card, not Digimon — so a copy of this Option in the trash is a
    // legal target for it. (The colour waiver is NOT why: it says "a DIGIMON with [X Antibody]",
    // which an Option can never satisfy, and not matching itself there is correct.)
    traits: &[crate::TypeTrait::X_ANTIBODY],
    color_waiver: Some(waiver),
    play_cost: CardNumber::new(3),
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
                "[Main] Reveal the top 3 cards of your deck. You may digivolve 1 of your Digimon into a Digimon card with [X Antibody] in its traits among them without paying its memory cost. Trash the rest. Then, place 1 card with [X Antibody] in its traits from your trash under 1 of your Digimon with [X Antibody] in its traits as its bottom digivolution card.",
                "【メイン】自分のデッキの上から3枚オープンする。自分のデジモン1体を、その中の特徴に「X抗体」を持つカード1枚にコストを支払わずに進化できる。残りは破棄する。その後、自分のトラッシュから、特徴に「X抗体」を持つカード1枚を特徴に「X抗体」を持つ自分のデジモン1体の進化元の下に置く。",
                "【主要】從我方卡組最上面翻開3張卡片。我方1隻數碼寶貝，不需耗費消耗值即可進化成其中1張擁有「X抗體」特徵的卡片。廢除其餘卡片。之後，從我方廢卡區中，將1張擁有「X抗體」特徵的卡片放置在我方1隻擁有「X抗體」特徵的數碼寶貝的進化元下面。",
                "【主要】翻开我方卡组最上方的3张卡牌。可以不支付费用将我方1只数码宝贝进化成其中1张拥有“X抗体”特征的卡牌。剩余的卡牌丢弃。此后，从我方的废弃区中，将1张拥有“X抗体”特征的卡牌置于我方1只拥有“X抗体”特征的数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may reveal the top 3 cards of your deck. Add 1 card with [X Antibody] in its traits among them to your hand. Trash the rest.",
                "【セキュリティ】デッキの上から3枚オープンできる。その中の特徴に「X抗体」を持つカード1枚を手札に加える。残りは破棄する。",
                "【安全區】可以從我方卡組最上面翻開3張卡片。將其中1張擁有「X抗體」特徵的卡片加入手牌。廢除其餘卡片。",
                "【安防】可以翻开卡组最上方的3张卡牌。将其中1张拥有“X抗体”特征的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_x_digivolution(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_reveal_add(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [X-Antibody]-trait Lv.5 Digimon — the digivolve source / place-under host / waiver source.
    static XBASE: CardDef = CardDef {
        number: "T-XB",
        name: "ウォーグレイモン X",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // An [X-Antibody]-trait Lv.6 Digimon to reveal + digivolve into (printed line: black Lv.5 cost 0).
    static XEVO: CardDef = CardDef {
        number: "T-XE",
        name: "オメガモン X",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT, crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A NON-[X Antibody] card (filler / the trashed "rest" / a non-matching reveal).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An [X-Antibody]-trait card in the trash (the place-under source).
    static XTRASH: CardDef = CardDef {
        number: "T-XT",
        name: "グレイモン X",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // color_waiver: an [X-Antibody]-trait Digimon waives the black requirement.
    #[test]
    fn color_waiver_with_x_antibody_trait() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &XBASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-104".into()];
        g.players[0].battle.push(inst(1, &["T-XB"])); // an [X-Antibody] Digimon, no black-named source needed
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "an [X Antibody]-trait Digimon waives the colour requirement"
        );
    }

    // [Main]: reveal 3 (top = XEVO), digivolve the [X-Antibody] source into it free, then place an
    // [X-Antibody] trash card under an [X-Antibody] Digimon.
    #[test]
    fn main_digivolves_into_revealed_x_antibody_then_places_under() {
        let reg = Registry::new(vec![&CARD, &XBASE, &XEVO, &PLAIN, &XTRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-104".into()];
        g.players[0].battle.push(inst(1, &["T-XB"])); // [X-Antibody] source + place-under host
        g.players[0].trash = vec!["T-XT".into()]; // an [X-Antibody] trash card to place under
        // deck top→bottom: [XEVO (top), PLAIN, PLAIN, ...filler for the §8-1-3 draw].
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-PL".into(), "T-XE".into()];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the source (and later the host)
                }
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|c| c == "T-XE") =>
                {
                    let idx = options.iter().position(|c| c == "T-XE").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx])) // digivolve into the revealed XEVO
                }
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|c| c == "T-XT") =>
                {
                    let idx = options.iter().position(|c| c == "T-XT").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx])) // place the XTRASH card under
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-XE"),
            "digivolved into the revealed [X Antibody] Digimon"
        );
        // Free digivolve: only the option's own −3 use cost (no dv cost).
        assert_eq!(
            start - crate::memory_from(c, 0),
            3,
            "only the option use cost (free digivolve)"
        );
        // The XTRASH card was placed at the BOTTOM of the host's stack (index 0).
        assert_eq!(
            src.stack_bottom().map(String::as_str),
            Some("T-XT"),
            "the trash card is the bottom digivolution card"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-XT"),
            "the placed card left the trash"
        );
        // M9: "Trash the rest" — the 2 unchosen revealed T-PL went to the TRASH (not the
        // deck bottom). The §8-1-3 draw consumed the one card that stayed in the deck, so the deck
        // is now empty and the trash holds the rest.
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-PL").count(),
            2,
            "the 2 unchosen revealed cards were trashed (rest_to_trash)"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-PL"),
            "no rest went to the deck bottom"
        );
    }

    // The last clause says "place 1 CARD with [X Antibody] in its traits from your trash" — card,
    // not Digimon — and this Option prints [X Antibody] on its own trait line, so a copy of itself
    // in the trash is a legal target. Load-bearing: empty this card's `traits` and the trash pool
    // comes back empty, no pick is offered, and nothing is placed.
    #[test]
    fn its_own_copy_in_the_trash_is_a_legal_place_under_target() {
        let reg = Registry::new(vec![&CARD, &XBASE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-104".into()];
        g.players[0].battle.push(inst(1, &["T-XB"])); // [X-Antibody] source + place-under host
        g.players[0].trash = vec!["BT9-104".into()]; // a second copy of THIS card
        // Nothing [X Antibody] among the revealed 3, so clause (1) digivolves into nothing and the
        // only thing left to observe is clause (2).
        g.players[0].deck = vec!["T-PL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the source, and later the host
                }
                DecisionKind::ChooseCards { options, .. } => {
                    match options.iter().position(|c| c == "BT9-104") {
                        Some(idx) => {
                            offered = true;
                            e.answer_choice(Answer::Indices(vec![idx]))
                        }
                        None => e.answer_choice(Answer::Indices(vec![])),
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            offered,
            "the trashed copy of this Option must be offered as a place-under candidate"
        );
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host still on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT9-104"),
            "the trashed copy became the bottom digivolution card"
        );
    }

    // [Security]: reveal 3, add the [X-Antibody] card to hand, trash the rest.
    #[test]
    fn security_reveals_adds_x_antibody_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &XBASE, &XEVO, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-XB"])); // p1 attacker
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-XE".into()]; // top = XEVO (X-Antibody)
        g.players[0].security = vec!["BT9-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // "may reveal" → yes
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|c| c == "T-XE") =>
                {
                    let idx = options.iter().position(|c| c == "T-XE").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XE"),
            "the [X Antibody] card was added to hand"
        );
        // The non-matching revealed cards went to the trash.
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-PL").count() >= 1,
            "the rest were trashed"
        );
    }
    #[test]
    fn revealed_remainder_and_new_x_antibody_host_are_available_to_then() {
        static NON_X: CardDef = CardDef {
            number: "T-NON-X",
            name: "Non X base",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NON_X, &XEVO, &XTRASH, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-NON-X"]));
        g.players[0].hand.push("BT9-104".into());
        g.players[0].deck = vec!["T-XT".into(), "T-PL".into(), "T-XE".into()];
        let mut e = Engine::new(g, &reg);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert!(e.events().iter().any(|event| matches!(event,
            ClientEvent::Revealed { player: 0, cards } if cards.len() == 3)));
        for (step, (label, answer)) in [
            (&SOURCE_PICK, Answer::Iids(vec![1])),
            (&DIGIVOLVE_PICK, Answer::Indices(vec![0])),
            (&PLACE_TRASH_PICK, Answer::Indices(vec![0])),
            (&PLACE_HOST_PICK, Answer::Iids(vec![1])),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(label.text())
            );
            if step == 2 {
                assert_eq!(
                    e.game().players[0].battle[0]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some("T-XE")
                );
                assert!(e.game().players[0].trash.iter().any(|card| card == "T-XT"));
            }
            assert_eq!(
                e.answer_choice(answer),
                if step == 3 {
                    StepResult::Idle
                } else {
                    StepResult::AwaitDecision
                }
            );
        }
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            ["T-XT", "T-NON-X", "T-XE"]
        );
        assert!(e.committed().players[0].hand.is_empty());
        assert!(e.committed().players[0].deck.is_empty());
        assert!(
            !e.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "T-XT")
        );
    }

    #[test]
    fn no_digimon_still_reveals_and_trashes_the_remainder() {
        static TAMER: CardDef = CardDef {
            number: "T-BLACK-TAMER",
            name: "Black tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &PLAIN, &XTRASH]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-BLACK-TAMER"]));
        g.players[0].hand.push("BT9-104".into());
        g.players[0].deck = vec!["T-XT".into(), "T-PL".into(), "T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::Idle);
        assert!(e.events().iter().any(|event| matches!(event,
            ClientEvent::Revealed { player: 0, cards } if cards.len() == 3)));
        assert!(e.committed().players[0].deck.is_empty());
        assert_eq!(e.committed().players[0].trash.len(), 4);
    }
}
