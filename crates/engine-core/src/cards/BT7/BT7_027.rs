//! BT7-027 Whamon（ホエーモン） — Blue Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Sea Animal], Vaccine.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [On Play] You may play 1 level 3 Digimon card from one of your Digimon's digivolution
//!         cards as another Digimon without paying its memory cost. If you do, you may place 1 blue
//!         Digimon card from your hand at the bottom of one of your Digimon's digivolution cards.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1546, Q1547, §4-4-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_027::PLACE_CARD_PICK;
use crate::decision::prompt::catalog::bt7_027::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt7_027::PLAY_UNDER_PICK;

/// All `(host_iid, stack_index, card)` triples where a Lv.3 Digimon sits UNDER the top of one of the
/// controller's battle-area Digimon (a digivolution card, §4-3-2).
fn lv3_under_candidates(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3) {
                out.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    out
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Step 1: optional "you may play 1 Lv.3 from a digivolution card as another Digimon for free".
    let cands = lv3_under_candidates(ctx);
    let played = if !cands.is_empty() {
        ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (0, 1),
                &PLAY_UNDER_PICK,
            ),
        )?
        .first()
        .cloned()
    } else {
        None
    };
    let Some(selected) = played else {
        return Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        });
    };
    ops.push(Op::PlayUnderCardAsDigimon {
        card: selected,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
    });
    Ok(Outcome::then_sequence(ops, |ctx, applied| {
        if applied.played().is_empty() {
            Ok(Outcome::Nothing)
        } else {
            place_from_fresh_hand(ctx)
        }
    }))
}

fn place_from_fresh_hand(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Step 2 ("If you did"): optional "you may place 1 blue Digimon from your hand at the bottom of
    // one of your Digimon's digivolution cards".
    let blue_digimon_in_hand: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Blue)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Q1546: any of your Digimon, including Whamon and the Lv.3 that actually entered.
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if !blue_digimon_in_hand.is_empty() && !hosts.is_empty() {
        let opts: Vec<CardId> = blue_digimon_in_hand
            .iter()
            .map(|(_, c)| c.clone())
            .collect();
        if let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &PLACE_CARD_PICK)?
            .first()
            && let Some((hand_index, _)) = blue_digimon_in_hand.get(j).cloned()
            && let Some(place_host) = ctx
                .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::PlaceHandCardUnderAsDigivolution {
                host: place_host,
                hand_index,
                bottom: true, // "at the bottom of … digivolution cards"
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-027",
    name: "ホエーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SEA_ANIMAL],
    effect_texts: &[EffectText {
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
            "[On Play] You may play 1 level 3 Digimon card from one of your Digimon's digivolution cards as another Digimon without paying its memory cost. If you do, you may place 1 blue Digimon card from your hand at the bottom of one of your Digimon's digivolution cards.",
            "【登場時】自分のデジモン1体の進化元のLv.3のデジモンカード1枚を、コストを支払わずに別のデジモンとして登場できる。そうしたとき、自分の手札から、青のデジモンカード1枚を自分のデジモン1体の進化元の1番下に置ける。",
            "【登場時】我方1隻數碼寶貝的進化元中的1張Lv.3數碼寶貝卡，可不耗費消耗值並作為新的數碼寶貝登場。同時，從我方手牌中，可以將1張藍色的數碼寶貝卡放置在我方1隻數碼寶貝的進化元的最下面。",
            "【登场时】可以将我方1只数码宝贝的进化源中1张Lv.3的数码宝贝卡牌，不支付费用作为另1只数码宝贝登场。那样做时，可以从我方的手牌中，将1张蓝色数码宝贝卡牌置于我方1只数码宝贝进化源的最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_HAND: CardDef = CardDef {
        number: "T-BHAND",
        name: "Bluehandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: play the Lv.3 under-card of an existing Digimon as a fresh (unsuspended) Digimon,
    // THEN place a blue Digimon from hand at the bottom of a Digimon's digivolution cards. Whamon is
    // played from hand so its [On Play] fires; the host (iid 2) over a Lv.3 under-card is SUSPENDED to
    // verify the played Lv.3 enters UNSUSPENDED regardless (Q1547).
    #[test]
    fn on_play_plays_lv3_under_then_places_blue_from_hand() {
        for (new_host, place) in [(false, true), (true, true), (false, false)] {
            let reg = Registry::new(vec![&CARD, &HOST, &LV3, &BLUE_HAND, &FILL]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 9;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(2, &["T-LV3", "T-HOST"], true)); // host over a Lv.3 under-card
            g.players[0].hand = vec!["BT7-027".into(), "T-BHAND".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut gates = 0;
            // gate1 yes → pick the Lv.3 under-card → gate2 yes → pick the blue hand card → pick the host.
            let mut decision_steps = 0;
            while r == StepResult::AwaitDecision {
                decision_steps += 1;
                assert!(decision_steps <= 32, "decision loop did not advance");
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        gates += 1;
                        if gates == 2 {
                            assert!(
                                e.game().players[0]
                                    .battle
                                    .iter()
                                    .any(|i| i.stack() == vec![LV3.number.to_string()]),
                                "the new Lv3 exists before the second gate"
                            );
                        }
                        e.answer_choice(Answer::Indices(if gates == 1 || place {
                            vec![0]
                        } else {
                            vec![]
                        }))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseDigimon { options, .. } => {
                        let iid = if new_host {
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.stack_top().map(String::as_str) == Some(LV3.number))
                                .unwrap()
                                .iid
                        } else {
                            2
                        };
                        assert!(options.contains(&iid));
                        e.answer_choice(Answer::Iids(vec![iid]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            // The Lv.3 under-card became its own UNSUSPENDED Digimon.
            let played = c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(LV3.number))
                .expect("Lv.3 played as a new Digimon");
            assert!(
                !played.suspended,
                "Q1547: the played Lv.3 enters unsuspended"
            );
            // The blue hand card was placed at the bottom of host iid 2's digivolution cards.
            let host = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == if new_host { played.iid } else { 2 })
                .expect("host");
            assert_eq!(
                host.stack_bottom().map(String::as_str),
                Some(if place { "T-BHAND" } else { "T-HOST" }),
                "blue Digimon placed at the BOTTOM of the stack"
            );
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &BLUE_HAND.number.to_string()),
                !place
            );
        }
    }

    // [On Play] declining step 1 → step 2 ("if you did") never offered.
    #[test]
    fn declining_play_skips_the_place_step() {
        let reg = Registry::new(vec![&CARD, &HOST, &LV3, &BLUE_HAND, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(2, &["T-LV3", "T-HOST"], false));
        g.players[0].hand = vec!["BT7-027".into(), "T-BHAND".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // First decision is the step-1 gate; decline it → resolve immediately (no place step).
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![]));
        assert_eq!(r, StepResult::Idle, "declining step 1 skips step 2");
        let c = e.committed();
        // The blue hand card is still in hand (never placed); the Lv.3 stays under the host.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BHAND".to_string())
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-LV3".to_string(), "T-HOST".to_string()]
        );
    }
}
