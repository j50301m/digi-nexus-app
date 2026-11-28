//! EX12-002 Mococomon（モココモン） — Digi-Egg / Yellow / Lv.2 / In-Training / [Smoke]/[Shambala]/[SW].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When any of your other [SW] trait Digimon are played, this
//!   Digimon may digivolve into an [SW] trait Digimon card in the hand with the cost reduced
//!   by 2.
//! [Security] (none)
//!
//! References: Q6723.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_002::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex12_002::DIGIVOLVE_PICK;

/// inherited `[Your Turn][OPT]`: another of your [SW] Digimon was played → the host may
/// digivolve into an [SW] hand card at cost −2.
fn on_other_sw_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn] only
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        let &CardPlayFacts {
            iid: ref subject,
            player,
            ..
        } = play.receipt();
        // "any of your OTHER [SW] trait Digimon": the controller's play, not the host itself, and
        // the played instance currently carries [SW] (board rule-trait view of its top card).
        if player != ctx.controller
            || *subject == host
            || !ctx
                .all_digimons(
                    Filter::your_digimon()
                        .with_trait(&crate::card_query::catalog::ex12_002::TRAIT_EXACT_1),
                )
                .contains(subject)
        {
            return false;
        }
        true
    })
}

fn on_other_sw_played(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Hand candidates: an [SW] trait Digimon card the host can digivolve into.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex12_002::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex12_002::TRAIT_EXACT_1.matches(&d)
        },
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pick) else {
            return Ok(Outcome::Nothing);
        };
        // §2-3-5-2: the −2 belongs to THIS digivolution's cost; it rides the operation and cannot
        // leak to a later digivolution when this one is barred.
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex12_002::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-002",
    name: "モココモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::SMOKE,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターン1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your other [SW] trait Digimon are played, this Digimon may digivolve into an [SW] trait Digimon card in the hand with the cost reduced by 2.",
            "【自分のターン】[ターン1回]特徴「SW」を持つ他の自分のデジモンが登場したとき、このデジモンを手札の特徴「SW」を持つデジモンカードに支払うコスト-2で進化できる。",
            "【我方回合】［每回合1次］我方其他擁有「SW」特徵的數碼寶貝登場時，此數碼寶貝可以耗費消耗值-2進化成手牌中擁有「SW」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方拥有“SW”特征的其它数码宝贝登场时，可以将此数码宝贝以需支付的费用-2进化成手牌中拥有“SW”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_other_sw_played_trigger)),
            run: |ctx| on_other_sw_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The host carrying Mococomon (a yellow Lv.3 — the digivolve source).
    static HOST: CardDef = CardDef {
        number: "T-HOST2",
        name: "T-HOST2",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The [SW] Lv.4 hand target with a printed Yellow Lv.3 line (cost 2 → −2 = 0).
    static TGT: CardDef = CardDef {
        number: "T-TGT2",
        name: "T-TGT2",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SW],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A second-step [SW] Lv.5 target (from a yellow Lv.4) — proves the OPT lock, not a lack
    // of candidates.
    static TGT5: CardDef = CardDef {
        number: "T-TGT2B",
        name: "T-TGT2B",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::SW],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // An [SW] Digimon to play (the trigger subject).
    static SWPLAY: CardDef = CardDef {
        number: "T-SWPLAY2",
        name: "T-SWPLAY2",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    // A trait-less Digimon (the negative subject gate).
    static VAN: CardDef = CardDef {
        number: "T-VAN2",
        name: "T-VAN2",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL2",
        name: "T-FILL2",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HOST, &TGT, &TGT5, &SWPLAY, &VAN, &FILL])
    }

    // Playing another [SW] Digimon offers the discounted digivolve: line cost 2 − 2 = 0.
    #[test]
    fn other_sw_play_digivolves_host_at_minus_two() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-002", "T-HOST2"]));
        g.players[0].hand = vec!["T-SWPLAY2".into(), "T-TGT2".into()];
        g.players[0].deck = vec!["T-FILL2".into(); 2]; // the §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the inherited gate pauses"
        );

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TGT2"),
            "the host digivolved into the [SW] hand card"
        );
        assert_eq!(
            c.memory, 6,
            "play cost 2 paid; the digivolve cost 2 − 2 = 0 (memory untouched by it)"
        );
        assert_eq!(c.players[0].deck.len(), 1, "the digivolve drew 1");
    }

    // A trait-less play never triggers the box (and the OPT stays unspent).
    #[test]
    fn non_sw_play_does_not_trigger() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-002", "T-HOST2"]));
        g.players[0].hand = vec!["T-VAN2".into(), "T-TGT2".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no [SW] subject → no gate"
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(host.stack_top().map(String::as_str), Some("T-HOST2"));
    }

    // [Once Per Turn]: the second [SW] play the same turn gets no offer, even with a fresh
    // valid target (T-TGT2B accepts the new Lv.4 top) still in hand.
    #[test]
    fn once_per_turn_blocks_the_second_play() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-002", "T-HOST2"]));
        g.players[0].hand = vec![
            "T-SWPLAY2".into(),
            "T-SWPLAY2".into(),
            "T-TGT2".into(),
            "T-TGT2B".into(),
        ];
        g.players[0].deck = vec!["T-FILL2".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        // Second [SW] play the same turn: the box is at cap → no gate at all.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "[Once Per Turn] — the second play offers nothing"
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TGT2"),
            "still the first digivolve's top — no second digivolve happened"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-TGT2B"));
    }
}
