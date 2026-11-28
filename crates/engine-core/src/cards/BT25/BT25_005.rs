//! BT25-005 Pagumon（パグモン） — Digi-Egg / Black / Lv.2 / In-Training / [Lesser]/[Iliad]/[TS].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When [Three Musketeers] trait cards are placed in this
//!            Digimon's digivolution cards, it may digivolve into a Digimon card with
//!            [Three Musketeers] in its text or the [TS] trait in the hand with the cost reduced
//!            by 2.
//! Security: (none)
//! JA: 【自分のターン】[ターン1回]このデジモンの進化元に特徴「三銃士」を持つカードが置かれたとき、
//!     このデジモンを手札の「三銃士」の記述があるか特徴「TS」を持つデジモンカードに支払うコスト-2で
//!     進化できる。
//! Q&A: Q6252 — "a card with X in its text" = the specified text/icon anywhere on the card:
//!      name, TRAITS, effects, inherited effects, (Rule), digivolution/DNA/DigiXros/burst/
//!      App-Fusion/Link/Assembly requirements. So [Three Musketeers] TRAIT holders qualify.
//!
//! References: §8-1-2-7, §8-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_005::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_005::DIGIVOLVE_PICK;

/// Inherited `[Your Turn][OPT]`: a [Three Musketeers] trait card was placed under the carrier →
/// it may digivolve into a hand Digimon card ([Three Musketeers] in text or [TS] trait) at −2.
fn inherited_under_placed_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { host, placed, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let host = host.clone();
    if ctx.self_iid.clone() != Some(host.clone()) {
        return Ok(Outcome::Nothing); // "in THIS Digimon's digivolution cards" (the carrier)
    }
    // "[Three Musketeers] trait cards are placed" — ANY placed card with the trait (no
    // card-type gate; the JA says カード).
    if !placed.iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| crate::card_query::catalog::bt25_005::TRAIT_EXACT_1.matches(&d))
    }) {
        return Ok(Outcome::Nothing);
    }
    // A "can't digivolve" restriction on the host forbids the offer (the −2 waives only memory).
    if ctx.restricted(&host, Restriction::Digivolve) {
        return Ok(Outcome::Nothing);
    }
    // Candidates: hand DIGIMON cards matching the text-or-trait predicate that the host can

    let mut cands: Vec<usize> = Vec::new();
    for i in ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon
            && (crate::card_query::catalog::bt25_005::TEXT_THREEMUSKETEERS.matches(&d)
                || crate::card_query::catalog::bt25_005::TRAIT_EXACT_2.matches(&d))
    }) {
        cands.push(i);
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&pick) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: host,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 2 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-005",
    name: "パグモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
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
            "[Your Turn] [Once Per Turn] When [Three Musketeers] trait cards are placed in this Digimon's digivolution cards, it may digivolve into a Digimon card with [Three Musketeers] in its text or the [TS] trait in the hand with the cost reduced by 2.",
            "【自分のターン】[ターン1回]このデジモンの進化元に特徴「三銃士」を持つカードが置かれたとき、このデジモンを手札の「三銃士」の記述があるか特徴「TS」を持つデジモンカードに支払うコスト-2で進化できる。",
            "【我方回合】［每回合1次］擁有「三槍手」特徵的卡片放置在此數碼寶貝的進化元時，此數碼寶貝可以耗費消耗值-2進化成手牌中有記載「三槍手」或擁有「TS」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当此数码宝贝的进化源中放置拥有“三枪手”特征的卡牌时，可以将此数码宝贝以需支付的费用-2进化成手牌中记述有“三枪手”或拥有“TS”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_under_placed_digivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST3: CardDef = CardDef {
        number: "T-H3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Three Musketeers] trait card sitting in the trash (the placement payload).
    static MUSKET: CardDef = CardDef {
        number: "T-3M",
        name: "Musketmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A plain card — placing it must NOT trigger.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 [TS] target: digivolves from a black Lv.3 for cost 3 (→ −2 = 1).
    static TS4: CardDef = CardDef {
        number: "T-TS4",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A `[Main]` driver: places the controller's trash card 0 under the carrier iid 1.
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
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

    fn base(trash_card: &str) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-005", "T-H3"])); // carrier, Pagumon buried
        g.players[0].battle.push(inst(2, &["T-DRV"]));
        g.players[0].hand = vec!["T-TS4".into()];
        g.players[0].trash = vec![(trash_card.to_string()).into()];
        g.players[0].deck = vec!["T-H3".into(); 3];
        g
    }

    fn drive(e: &mut Engine, mut r: StepResult, yes: bool) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if !yes && matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo | DecisionKind::Confirm) => {
                    e.answer_choice(Answer::Bool(yes))
                }
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        r
    }

    // An effect places a [Three Musketeers] trait card under the carrier → it digivolves into
    // the [TS] hand card at cost 3 − 2 = 1.
    #[test]
    fn digivolves_at_discount_when_musketeer_placed_under() {
        let reg = Registry::new(vec![&CARD, &HOST3, &MUSKET, &PLAIN, &TS4, &DRIVER]);
        let mut e = Engine::new(base("T-3M"), &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive(&mut e, r, true), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TS4"),
            "digivolved into the [TS] hand card"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-3M"),
            "the placed Musketeer card sits under the carrier"
        );
        assert_eq!(c.memory, 7, "cost 3 − 2 = 1 paid");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "used the target, drew the §8-1-3 bonus"
        );
    }

    // A placed card WITHOUT the [Three Musketeers] trait never triggers the box.
    #[test]
    fn non_musketeer_placement_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST3, &MUSKET, &PLAIN, &TS4, &DRIVER]);
        let mut e = Engine::new(base("T-PLAIN"), &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive(&mut e, r, true), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-H3"),
            "no digivolve"
        );
        assert_eq!(c.memory, 8, "nothing paid");
    }

    // Declining the gate: the placement stands, nothing digivolves, nothing is paid.
    #[test]
    fn declining_leaves_the_stack() {
        let reg = Registry::new(vec![&CARD, &HOST3, &MUSKET, &PLAIN, &TS4, &DRIVER]);
        let mut e = Engine::new(base("T-3M"), &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive(&mut e, r, false), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-H3"),
            "no digivolve"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-3M"),
            "the placement itself stands"
        );
        assert_eq!(c.memory, 8, "nothing paid");
    }

    // The predicate: trait-holders and text-referencing numbers qualify; plain cards don't.
    #[test]
    fn musketeer_text_predicate_shape() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&MUSKET),
            "a trait-holder qualifies"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&CARD),
            "BT25-005 prints the token itself"
        );
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&PLAIN),
            "a plain card does not"
        );
    }
}
