//! BT20-003 Bibimon（ビビモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Lesser][Abadin
//! Electronics][SEEKERS].
//! Effect: (none)
//! Inherited: [End of Your Turn] [Once Per Turn] You may place 1 of your Tamers with [Pulsemon] in
//!            its text or the [SoC] or [SEEKERS] trait as the bottom digivolution card of this Digimon
//!            with no Tamer cards in its digivolution cards.
//! Security: (none)
//!
//! References: Q4283.

use crate::card_query::catalog::bt20_003 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_003::PLACE_GATE;
use crate::decision::prompt::catalog::bt20_003::TAMER_PICK;

/// Whether the carrier `iid` already has a Tamer among its digivolution cards (strictly below top).
fn has_tamer_under(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
}

fn inherited_end_of_your_turn(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.turn() != p {
        return Ok(Outcome::Nothing); // [End of Your Turn] only
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // PRECONDITION: the carrier must have NO Tamer in its digivolution cards.
    if has_tamer_under(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    let candidates: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer()
                    && (crate::card_query::catalog::bt20_003::TEXT_PULSEMON.matches(&d)
                        || d.matches_trait(&query::TRAIT_EXACT_SOC)
                        || d.matches_trait(&query::TRAIT_EXACT_SEEKERS))
            })
        })
        .map(|inst| inst.iid())
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(source) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &TAMER_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
            source,
            host: me,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-003",
    name: "ビビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::ABADIN_ELECTRONICS,
        crate::TypeTrait::SEEKERS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn] [Once Per Turn]",
            "【自分のターン終了時】[ターンに1回]",
            "【我方回合結束時】［每回合1次］",
            "【我方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Your Turn] [Once Per Turn] You may place 1 of your Tamers with [Pulsemon] in its text or the [SoC] or [SEEKERS] trait as the bottom digivolution card of this Digimon with no Tamer cards in its digivolution cards.",
            "【自分のターン終了時】[ターンに1回]「パルスモン」の記述があるか特徴に「SoC」/「シーカーズ」を持つ自分のテイマー1体を進化元にテイマーカードがないこのデジモンの進化元の下に置ける。",
            "【我方回合結束時】［每回合1次］可將我方1隻有記載「脈衝獸」或擁有「SoC」/「追尋者」特徵的馴獸師放置在進化元沒有馴獸師卡的此數碼寶貝的進化元下面。",
            "【我方的回合结束时】[每回合1次]可以将我方1张记述有“脉冲兽”或拥有“SoC”/“SEEKERS”特征的驯兽师置于进化源中没有驯兽师卡牌的此数码宝贝进化源最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_end_of_your_turn(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [SEEKERS]-trait Tamer (qualifies via trait).
    static SEEKER_TAMER: CardDef = CardDef {
        number: "T-SEEK",
        name: "Seekerguy",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEEKERS],
        ..CardDef::EMPTY
    };
    // A plain Tamer (no [Pulsemon] text, no [SoC]/[SEEKERS]) — never a candidate.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plainguy",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Another Tamer to pre-bury under the carrier (blocks the precondition).
    static UNDER_TAMER: CardDef = CardDef {
        number: "T-UT",
        name: "Underguy",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The battlefield copy moves; the matching hand copy stays.
    #[test]
    fn places_qualifying_tamer_as_bottom_dv() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SEEKER_TAMER, &PLAIN_TAMER]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn] — p0's turn ending
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // §6-6-4: postponed turn end (stays p0) so the placement is observable
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-003", "T-CAR"])); // Bibimon buried, no Tamer under
        g.players[0].hand = vec!["T-PT".into(), "T-SEEK".into()];
        g.players[0].battle.push(inst(2, &["T-SEEK"]));
        g.players[0].battle.push(inst(3, &["T-PT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Only the [SEEKERS] Tamer is offered (the plain Tamer is not a candidate).
                    assert_eq!(options.len(), 1, "only the qualifying Tamer is offered");
                    assert_eq!(options, vec![2]);
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_bottom().map(String::as_str),
            Some("T-SEEK"),
            "the Tamer was placed as the BOTTOM digivolution card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEEK"),
            "the hand copy is not a battlefield Tamer"
        );
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PT"),
            "the non-qualifying Tamer stays in hand"
        );
    }

    // Precondition fails: the carrier already has a Tamer under it → nothing offered.
    #[test]
    fn no_offer_when_tamer_already_under() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SEEKER_TAMER, &UNDER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // Carrier already has UNDER_TAMER as a digivolution card.
        g.players[0]
            .battle
            .push(inst(1, &["BT20-003", "T-UT", "T-CAR"]));
        g.players[0].hand = vec!["T-SEEK".into()];
        g.players[0].battle.push(inst(2, &["T-SEEK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no placement offered when a Tamer is already under the carrier"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEEK"),
            "the hand Tamer stays (precondition unmet)"
        );
    }

    // A qualifying hand card is not a battlefield Tamer.
    #[test]
    fn no_offer_without_qualifying_tamer() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PLAIN_TAMER, &SEEKER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-003", "T-CAR"]));
        g.players[0].hand = vec!["T-PT".into(), "T-SEEK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no placement offered from the hand"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PT"),
            "hand untouched"
        );
    }
}
