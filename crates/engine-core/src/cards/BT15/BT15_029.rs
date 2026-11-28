//! BT15-029 MegaSeadramon（メガシードラモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / digivolve Blue 3 from Lv.4
//! Traits: Aquatic · Form Ultimate · Attribute Data
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 of your other blue Digimon as this Digimon's bottom
//!     digivolution card, return 1 of your opponent's Digimon whose level is less than or equal to the
//!     placed card's level to the bottom of the deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] By placing 1 of your other blue Digimon as this Digimon's bottom
//!     digivolution card, unsuspend this Digimon.
//! [Security] (none)
//!
//! - inherited `[When Attacking][OPT]`: same "by placing 1 of your other blue Digimon under this"
//!   cost, then unsuspend this Digimon (the carrier).
//!
//! References: §15-7, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_029::PLACE_GATE;
use crate::decision::prompt::catalog::bt15_029::PLACE_SOURCE;
use crate::decision::prompt::catalog::bt15_029::RETURN_PICK;
use crate::decision::prompt::catalog::bt15_029::UNSUSPEND_GATE;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
        prompt: &PLACE_SOURCE,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let Some(source) = paid.field_target(0) else {
            return Ok(Outcome::Nothing);
        };
        let cap = paid
            .applied()
            .departed_card(source)
            .map_or(CardNumber::ABSENT, |card| card.level());
        if !cap.exists() {
            return Ok(Outcome::Nothing);
        }
        let Some(victim) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(cap),
            false,
            &RETURN_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: victim,
            top: false,
        }]))
    }),
});

static INHERITED_ATTACK_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| matches!(ctx.event.clone(), Event::Attacking { iid, .. } if ctx.self_iid.clone() == Some(iid.clone())),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
            prompt: &PLACE_SOURCE,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-029",
    name: "メガシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 of your other blue Digimon as this Digimon's bottom digivolution card, return 1 of your opponent's Digimon whose level is less than or equal to the placed card's level to the bottom of the deck.",
                "【登場時】【進化時】他の青の自分のデジモン1体をこのデジモンの進化元の下に置くことで、置いたカードのLv.以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】將我方1隻其他的藍色數碼寶貝放置到此數碼寶貝的進化元下面，並將對方1隻Lv.低於等於放置卡片的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】可将我方另1只蓝色数码宝贝置于此数码宝贝的进化源最下方，并将对方1只等级不高于放置卡牌Lv.的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 of your other blue Digimon as this Digimon's bottom digivolution card, unsuspend this Digimon.",
                "【アタック時】［ターンに1回］他の青の自分のデジモン1体をこのデジモンの進化元の下に置くことで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］將我方1隻其他的藍色數碼寶貝放置到此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可将我方另1只蓝色数码宝贝置于此数码宝贝的进化源最下方，并将此数码宝贝转换为活跃状态。",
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
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_ATTACK_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A no-effect Tamer security card: it does NOT battle the attacker, so the carrier survives the
    // player attack and we can observe the inherited unsuspend.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-SECT",
        name: "SecTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: digivolve onto a Lv.4 blue source, place a blue Lv.5 under self (cap 5),
    // return an opp Lv.5 (≤ 5) to the deck bottom. The opp Lv.6 (> 5) is NOT eligible.
    #[test]
    fn when_digivolving_places_blue_then_returns_le_level_opponent() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"], false)); // Lv.4 blue digivolve source
        g.players[0].battle.push(inst(2, &["T-B5"], false)); // blue Lv.5 to place (cap 5)
        g.players[0].hand = vec!["BT15-029".into()];
        g.players[0].deck = vec!["T-B4".into(); 3];
        g.players[1].battle.push(inst(20, &["T-O5"], false)); // opp Lv.5 ≤ 5
        g.players[1].battle.push(inst(21, &["T-O6"], false)); // opp Lv.6 > 5 (ineligible)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut return_opts: Option<Vec<crate::Iid>> = None;
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    digimon_picks += 1;
                    if digimon_picks == 1 {
                        e.answer_choice(Answer::Iids(vec![2])) // place the blue Lv.5 (cost)
                    } else {
                        return_opts = Some(options.clone());
                        e.answer_choice(Answer::Iids(vec![20])) // return the opp Lv.5
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Only the opp Lv.5 was offered (the Lv.6 is above the placed card's level 5).
        assert!(
            return_opts
                .as_ref()
                .is_some_and(|o| o.contains(&20) && !o.contains(&21)),
            "only the ≤-level opponent (Lv.5) is offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed blue Digimon left the field"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opp Lv.5 left the field"
        );
        assert!(
            c.players[1].deck.first().map(|card| card.as_str()) == Some("T-O5"),
            "returned to the deck bottom"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the opp Lv.6 stays (> placed level)"
        );
    }

    // [On Play]: place a blue Lv.5 under self (cap 5), return an opp Lv.5 (≤ 5) to the deck bottom.
    #[test]
    fn on_play_places_blue_then_returns_le_level_opponent() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-B5"], false)); // blue Lv.5 to place (cap 5)
        g.players[0].hand = vec!["BT15-029".into()];
        g.players[1].battle.push(inst(20, &["T-O5"], false));
        g.players[1].battle.push(inst(21, &["T-O6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut return_opts: Option<Vec<crate::Iid>> = None;
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    digimon_picks += 1;
                    if digimon_picks == 1 {
                        e.answer_choice(Answer::Iids(vec![2]))
                    } else {
                        return_opts = Some(options.clone());
                        e.answer_choice(Answer::Iids(vec![20]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            return_opts
                .as_ref()
                .is_some_and(|o| o.contains(&20) && !o.contains(&21)),
            "only the ≤-level opponent (Lv.5) is offered"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opp Lv.5 left the field"
        );
    }

    // inherited [When Attacking]: place a blue Digimon under the carrier → unsuspend it.
    #[test]
    fn inherited_places_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP3, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Carrier (top) with MegaSeadramon buried — its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT15-029", "T-B3"], false));
        g.players[0].battle.push(inst(2, &["T-B3"], false)); // a blue Digimon to place (cost)
        // A Tamer in security does NOT battle the carrier, so the carrier survives the attack.
        g.players[1].security = vec![SecCard::down("T-SECT".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // The placed blue Digimon (iid 2) left the field, buried under the carrier.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed Digimon left the field"
        );
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            !carrier.suspended,
            "the carrier was unsuspended (it would normally suspend on attack)"
        );
        assert!(
            carrier.stack_bottom().map(String::as_str) == Some("T-B3"),
            "placed at the bottom"
        );
    }
}
