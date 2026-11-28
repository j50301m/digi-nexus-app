//! BT18-060 Vemmon（ベムモン） — Digimon / Black / Lv.3 / DP 1000 / play cost 3 / Rookie / Unknown / [Unknown]·
//!   [LIBERATOR].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with [Vemmon] in its
//!   text to the hand and place 1 [Vemmon] as any of your Digimon's bottom digivolution card. Return
//!   the rest to the bottom of the deck.
//! [Inherited] [Your Turn] [Once Per Turn] When this Digimon would digivolve into a Digimon card with
//!   [Vemmon] in its text, reduce the digivolution cost by 1.
//! [Security] (none)
//! Q&A: Q2992 — you MUST add/place as many as possible (add 1 [Vemmon]-text if present, place 1
//!   [Vemmon] under a Digimon if present — both mandatory when available).

use crate::card_query::catalog::bt18_060 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_060::GROUP_VEMMON_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_060::GROUP_VEMMON_PLACE;

use crate::decision::prompt::catalog::bt18_060::ADD_PICK;
use crate::decision::prompt::catalog::bt18_060::HOST_PICK;
use crate::decision::prompt::catalog::bt18_060::VEMMON_PICK;

/// "into a Digimon card with [Vemmon] in its text" — the inherited cost-reduction target predicate.
fn into_vemmon_text_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::bt18_060::TEXT_VEMMON.matches(d)
}

/// Inherited `[Your Turn][OPT]` `When::WouldDigivolve`: while this Vemmon is a digivolution card under
/// the CARRIER, a digivolve of the carrier INTO a [Vemmon]-text Digimon costs 1 less.
fn inherited_would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // The inherited box fires for the CARRIER instance it sits under (`ctx.self_iid` = carrier).
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    if !ctx
        .registry
        .get(into)
        .is_some_and(|card| (into_vemmon_text_digimon)(&card))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_revealed,
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
        revealed_offsets_where(&reveal, pred)
    };
    // Q2992: maximize the disjoint add/place roles; a lone Vemmon goes to the first role.
    let add_offsets = offsets_where(&|candidate| {
        crate::card_query::catalog::bt18_060::TEXT_VEMMON.matches(candidate)
    });
    let host_cands = ctx.all_digimons(Filter::your_digimon());
    let vemmon_offsets = offsets_where(&|d| d.matches_name(&query::PRINTED_1));
    let add_cands = if host_cands.is_empty() {
        add_offsets
    } else {
        joint_first_role_cands(&add_offsets, &vemmon_offsets)
    };
    let mut roles = vec![RevealRoleSpec {
        label: ADD_PICK.clone(),
        groups: vec![RevealGroup {
            label: GroupLabel::Text(GROUP_VEMMON_ADD.clone()),
            eligible: add_cands,
            min: 1, // "add 1 …" — mandatory when available (Q2992)
            max: 1,
        }],
    }];
    if !host_cands.is_empty() {
        roles.push(RevealRoleSpec {
            label: VEMMON_PICK.clone(),
            groups: vec![RevealGroup {
                label: GroupLabel::Text(GROUP_VEMMON_PLACE.clone()),
                eligible: vemmon_offsets,
                min: 1, // "place 1 [Vemmon]" — mandatory when available (Q2992)
                max: 1,
            }],
        });
    }
    let sets = ctx.pick_roles_from_revealed_prompt(&reveal, roles, &REVEAL_ROLES_WINDOW)?;
    let add_chosen: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    let vemmon_chosen: Vec<DeckOffset> = sets.get(1).cloned().unwrap_or_default();
    let place_batch = batch.clone();
    let place = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        if !vemmon_chosen.is_empty() {
            let hosts = ctx.all_digimons(Filter::your_digimon());
            if let Some(host) = ctx
                .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::PlaceRevealedUnder {
                    batch: place_batch.clone(),
                    offsets: vemmon_chosen.clone(),
                    host,
                    below_top: false,
                });
            }
        }
        ops.push(Op::ReturnRevealed {
            batch: place_batch,
            to_top_offsets: vec![],
        });
        Ok(Outcome::Sequence(ops))
    };
    if add_chosen.is_empty() {
        place(ctx)
    } else {
        Ok(Outcome::then_sequence(
            vec![Op::AddRevealedToHand {
                batch,
                offsets: add_chosen,
            }],
            move |ctx, _| place(ctx),
        ))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-060",
    name: "ベムモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNKNOWN, crate::TypeTrait::LIBERATOR],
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
                "[On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with [Vemmon] in its text to the hand and place 1 [Vemmon] as any of your Digimon's bottom digivolution card. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ベムモン」の記述があるカード1枚を手札に加え、「ベムモン」1枚を自分のデジモンの進化元の下に置く。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「異眼獸」的卡片加入手牌，1張「異眼獸」放置在我方數碼寶貝的進化元下面。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“贝姆兽”的卡牌加入手牌，1张“贝姆兽”置于我方数码宝贝的进化源最下方。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon would digivolve into a Digimon card with [Vemmon] in its text, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが「ベムモン」の記述があるデジモンカードに進化するとき、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化為有記載「異眼獸」的數碼寶貝卡時，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化成记述有“贝姆兽”的数码宝贝卡牌时，需支付的进化费用-1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_digivolve_reduce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEM: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Vemmon]-text Digimon hand target (Lv.4, printed cost 6) for the inherited cost-cut test.
    static SNATCH: CardDef = CardDef {
        number: "BT18-065",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 (Vemmon, Vemmon, Fill), add 1 Vemmon to hand, place 1 Vemmon under the host,
    // rest to deck bottom.
    #[test]
    fn on_play_adds_and_places_vemmon() {
        let reg = Registry::new(vec![&CARD, &VEM, &FILL, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-060".into()];
        g.players[0].battle.push(inst(1, &["T-HOST"])); // a host Digimon
        // revealed top 3 (tail = top): Vemmon(o0), Vemmon(o1), Fill(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-VEM".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        e.game().players[0].hand,
                        vec![VEM.number.to_string()],
                        "the add role completed before choosing the place host"
                    );
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEM"),
            "1 Vemmon added to hand"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-VEM".to_string()),
            "Vemmon placed under the host as bottom dv-card"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "the rest went to deck bottom"
        );
    }

    // Q2992 joint satisfiability: the reveal holds the only actual Vemmon (in BOTH sets — a
    // [Vemmon]-text card AND the [Vemmon] to place) plus Snatchmon (Vemmon-TEXT only, by number).
    // LOAD-BEARING ordering: the Vemmon is ON TOP, so the greedy answer adds it to hand and
    // starves the place role unless the pre-filter reserves it — the maximum is add Snatchmon
    // AND place the Vemmon.
    #[test]
    fn overlap_prefilter_keeps_place_role_fillable() {
        let reg = Registry::new(vec![&CARD, &VEM, &SNATCH, &FILL, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-060".into()];
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        // revealed top 3 (tail = top): Vemmon(o0, overlap), Snatchmon(o1, text-only), Fill(o2).
        g.players[0].deck = vec!["T-FILL".into(), "BT18-065".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-065"),
            "the text-only Snatchmon fills the hand-add role"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-VEM".to_string()),
            "the Vemmon is reserved for (and placed by) the place role"
        );
    }

    // Tie-break: a SINGLE Vemmon is both roles' only candidate → the hand add (first role, text
    // order) takes it and the place is skipped — it must NOT be diverted under the host.
    #[test]
    fn single_vemmon_goes_to_hand_not_under() {
        let reg = Registry::new(vec![&CARD, &VEM, &FILL, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-060".into()];
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        // revealed top 3 (tail = top): Vemmon(o0), Fill(o1), Fill(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    resume_with_reveal_order(&mut e, greedy_role_answer(&roles))
                }
                DecisionKind::ChooseDigimon { options, .. } => resume_with_reveal_order(
                    &mut e,
                    Answer::Iids(options.first().copied().into_iter().collect()),
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEM"),
            "the lone Vemmon goes to the HAND (first role, text order)"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-HOST".to_string()),
            "nothing was placed under the host"
        );
    }

    // Inherited [Your Turn] cost cut: digivolving a Vemmon-carrying source INTO a [Vemmon]-text
    // Digimon (Snatchmon) costs 1 less (6 → 5).
    #[test]
    fn inherited_cost_cut_into_vemmon_text() {
        let reg = Registry::new(vec![&CARD, &VEM, &SNATCH, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // A Lv.3 black source with Vemmon (BT18-060) as a digivolution card under it.
        g.players[0].battle.push(inst(1, &["BT18-060", "T-VEM"]));
        g.players[0].hand = vec!["BT18-065".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            5,
            "Snatchmon line cost 6 − 1 = 5 (10 → 5)"
        );
    }
}
