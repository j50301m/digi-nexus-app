//! BT11-109 Astral Snatcher（アストラルスナッチャー） — Purple Option, play cost 7.
//! Effect: [Main] You may place up to 3 Digimon cards with [Bagra Army] in their traits from your trash
//!           under 1 of your Digimon as its bottom digivolution cards or under 1 of your Tamers. Then,
//!           if you have a Digimon or Tamer with [Bagra Army] in its traits in play, place 1 of your
//!           opponent's Digimon under 1 of your opponent's other Digimon as its bottom digivolution
//!           card.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q5208, Q5977.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_109::DEST_PICK;
use crate::decision::prompt::catalog::bt11_109::OPP_HOST_PICK;
use crate::decision::prompt::catalog::bt11_109::OPP_SOURCE_PICK;
use crate::decision::prompt::catalog::bt11_109::PLACE_PICK;

/// "a Digimon card with [Bagra Army] in its traits" (the §A7 rule-trait view).
fn bagra_army_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt11_109::TRAIT_EXACT_1.matches(&d)
}
/// "a Digimon OR Tamer with [Bagra Army] in its traits" (the in-play condition).
fn bagra_army_card(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer())
        && crate::card_query::catalog::bt11_109::TRAIT_EXACT_1.matches(&d)
}

fn main_astral(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // 1. "Place up to 3 [Bagra Army] Digimon cards from your trash under 1 of your Digimon (bottom) OR
    // under 1 of your Tamers." up-to-3 mass pick (label only). Destinations: your Digimon ∪ Tamers.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(bagra_army_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let your_digimon = ctx.all_digimons(Filter::your_digimon());
    let your_tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if !cands.is_empty() && (!your_digimon.is_empty() || !your_tamers.is_empty()) {
        let cap = (cands.len().min(3)) as u8;
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let mut destinations = your_digimon;
        destinations.extend(your_tamers);
        if let Some((picked, dest)) = ctx.for_ordered_placement(
            ctx.choose_cards_and_host(
                opts,
                vec![CardZone::Trash; cands.len()],
                (1, cap),
                &destinations,
                true,
                &PLACE_PICK,
                &DEST_PICK,
            ),
            &[CardZone::Battle],
        )? {
            let trash_indices: Vec<usize> = picked
                .iter()
                .filter_map(|&pos| cands.get(pos).map(|(i, _)| *i))
                .collect();
            ops.extend(
                Simultaneous::PlaceCardsUnder {
                    order: PlacementOrder::Selected,
                    host: dest,
                    cards: trash_indices
                        .into_iter()
                        .map(|index| UnderCardPlacement::Trash {
                            player: p,
                            index,
                            bottom: true,
                        })
                        .collect(),
                }
                .into_ops(),
            );
        }
    }
    if ops.is_empty() {
        return place_opponent(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| place_opponent(ctx)))
}

fn place_opponent(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let have_bagra = ctx.game.battle(p).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| bagra_army_card(&d))
    });
    if have_bagra {
        let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
        if opp_digimon.len() >= 2
            && let Some(source) = ctx
                .pick_from_iids_prompt(opp_digimon.clone(), 1, 1, &OPP_SOURCE_PICK)?
                .first()
                .cloned()
        {
            // "another of their Digimon" — exclude the chosen source.
            let hosts: Vec<Iid> = opp_digimon.into_iter().filter(|i| *i != source).collect();
            if let Some(host) = ctx
                .pick_from_iids_prompt(hosts, 1, 1, &OPP_HOST_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::PlaceUnderAsDigivolution { source, host });
            }
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT11-109",
    name: "アストラルスナッチャー",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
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
                "[Main] You may place up to 3 Digimon cards with [Bagra Army] in their traits from your trash under 1 of your Digimon as its bottom digivolution cards or under 1 of your Tamers. Then, if you have a Digimon or Tamer with [Bagra Army] in its traits in play, place 1 of your opponent's Digimon under 1 of your opponent's other Digimon as its bottom digivolution card.",
                "【メイン】自分のトラッシュから、特徴に「バグラ軍」を持つデジモンカード3枚までを自分のデジモン1体の進化元の下か、自分のテイマー1体の下に置ける。その後、特徴に「バグラ軍」を持つ自分のデジモンかテイマーがいるとき、相手のデジモン1体を他の相手のデジモン1体の進化元の下に置く。",
                "【主要】從我方廢卡區中，可將至多3張擁有「巴古拉軍」特徵的數碼寶貝卡放置在我方1隻數碼寶貝的進化元下面，或我方1隻馴獸師的下面。之後，場上存在我方擁有「巴古拉軍」特徵的數碼寶貝或馴獸師時，將對手1隻數碼寶貝放置在對手1隻其他數碼寶貝的進化元下面。",
                "【主要】可以从我方的废弃区中，将最多3张拥有“巴格拉军”特征的数码宝贝卡牌置于我方1只数码宝贝的进化源最下方或我方1张驯兽师的下方。此后，当我方的场上存在拥有“巴格拉军”特征的数码宝贝或驯兽师时，将对方1只数码宝贝置于对方另1只数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_astral(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_astral(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Bagra Army] Digimon (trash card to place + the in-play condition source).
    static BAGRA: CardDef = CardDef {
        number: "T-BAG",
        name: "バグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Main]: place 2 [Bagra Army] cards from trash under a Tamer, then (have a Bagra Army Digimon in
    // play) place 1 opp Digimon under another opp Digimon (Q5977: it leaves play + stack trashed).
    #[test]
    fn main_places_under_tamer_then_opp_under_opp() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &TAMER, &OPP, &UNDER]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-109".into()];
        g.players[0].battle.push(inst(1, &["T-BAG"])); // a [Bagra Army] Digimon in play + §4-22 colour
        g.players[0].battle.push(inst(2, &["T-TAM"])); // destination Tamer
        g.players[0].trash = vec!["T-BAG".into(), "T-BAG".into()]; // 2 [Bagra Army] Digimon cards
        // opponent: a host (iid 10) + a source-to-place (iid 11 over an under-card).
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-UND", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // place pick (up to 3): choose both trash Bagra cards.
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let mut indices = groups[0].eligible.clone();
                    indices.push(
                        locations
                            .iter()
                            .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 2))
                            .unwrap(),
                    );
                    e.answer_choice(Answer::Indices(indices))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..options.len()).collect()),
                    )
                }
                // destination pick: the Tamer (iid 2).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                // opp source pick: place iid 11 (it will LEAVE play).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&11) && options.contains(&10) =>
                {
                    let tamer = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap();
                    assert_eq!(
                        tamer.stack().iter().filter(|c| *c == "T-BAG").count(),
                        2,
                        "place both cards before choosing the opponent's source"
                    );
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![11]),
                    )
                }
                // opp host pick: under iid 10.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The 2 Bagra cards are now under the Tamer.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer alive");
        assert_eq!(
            tamer.stack().iter().filter(|x| *x == "T-BAG").count(),
            2,
            "2 Bagra placed under the Tamer"
        );
        // Q5977: the placed opp Digimon (iid 11) LEFT the battle area; its under-card trashed.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "placed opp Digimon left play"
        );
        let host = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host alive");
        assert!(
            host.stack()
                .iter()
                .any(|x| x == "T-OPP" && host.stack().len() > 1),
            "host gained a bottom digivolution card"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UND"),
            "the placed Digimon's stack was trashed (Q5977)"
        );
    }

    // [Main]: place under a Digimon as bottom digivolution cards.
    #[test]
    fn main_places_under_digimon_bottom() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &HOST, &OPP]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-109".into()];
        g.players[0].battle.push(inst(1, &["T-HOST"])); // host Digimon
        g.players[0].battle.push(inst(2, &["T-BAG"])); // a [Bagra Army] in play for step 2's condition + §4-22
        g.players[0].trash = vec!["T-BAG".into()];
        // only 1 opp Digimon → step 2 (needs ≥2) is skipped.
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let host = locations
                        .iter()
                        .position(|loc| loc.as_ref().is_some_and(|loc| loc.iid == 1))
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![0, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // destination: the host Digimon (iid 1).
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
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        // Bagra placed at the BOTTOM (index 0), under the host top.
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-BAG"),
            "placed as the bottom digivolution card"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-HOST"),
            "host kept its top"
        );
        // step 2 skipped (only 1 opp Digimon) → that opp survives.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "single opp Digimon untouched"
        );
    }

    // [Main]: no [Bagra Army] in play → step 2 does NOT fire even with 2 opp Digimon.
    #[test]
    fn main_no_bagra_in_play_skips_opp_placement() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-109".into()];
        g.players[0].battle.push(inst(1, &["T-HOST"])); // §4-22 colour, but NOT [Bagra Army]
        g.players[0].trash = vec![]; // nothing to place in step 1
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [Bagra Army] in play → no opp placement"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "both opp Digimon untouched"
        );
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-OPP"])); // p1 attacker (ALSO an opponent Digimon for step 2)
        g.players[0].security = vec!["BT11-109".into()];
        // p0 (security owner) has a [Bagra Army] in play so step 2's condition holds.
        g.players[0].battle.push(inst(2, &["T-BAG"]));
        // p1 (the security owner's opponent) has the placeable source (iid 11) + a host (iid 10);
        // the attacker (iid 1) is a third opponent Digimon, so it appears in both pools.
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-UND", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // no trash cards to place → the opp SOURCE pick (drive it onto iid 11, the placeable
                // source-to-place), then the opp HOST pick (drive it onto iid 10). Both pools also
                // contain the attacker iid 1, so key the arms on the intended iids.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "[Security] ran the [Main] opp-under-opp placement"
        );
    }
}
