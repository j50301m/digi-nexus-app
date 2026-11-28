//! EX6-066 Sea of Destruction（天星壊海） — Option / Blue / play cost 6.
//! [Effect]
//!   [Main] By placing 1 Digimon card with [Aqua] or [Sea Animal] in one of its traits from your hand
//!     as 1 of your blue Digimon's bottom digivolution card, return all of your opponent's Digimon
//!     with the same level as the placed card to the hand.
//! [Inherited] (none)
//! [Security] [Security] Return all of your opponent's Digimon with the lowest level to the hand.
//! Q&A:
//!   Q3817 — "the placed card" = the Digimon card with [Aqua] or [Sea Animal] placed from the HAND as
//!     the bottom digivolution card (NOT the blue host Digimon). So the "same level" compares against
//!     that hand card's printed level.
//!
//! - effect[0] `[Main]` (`ActiveAt::Top`, on-use): §15-7 "By placing 1 [Aqua]/[Sea Animal] hand
//!   Digimon under 1 of your BLUE Digimon as its bottom digivolution card" is the COST (both an
//!   eligible hand card AND a blue host must exist, else the whole effect can't run — a labeled
//!   yes/no gate). On pay: `Op::PlaceHandCardUnderAsDigivolution { bottom: true }`, then read the
//!   placed hand card's PRINTED level and return EVERY opponent Digimon whose printed level equals it
//!   to the hand (a deterministic mass `Op::ReturnToHand`, no pick). A level-less placed card has no
//!   level to match → no returns (`Filter::min_level`/`max_level` exclude level-less targets).
//! - effect[1] `[Security]`: return ALL of the opponent's LOWEST-level Digimon to the hand — the
//!   mass-min-level idiom (compute the minimum printed level over the opponent's levelled Digimon,
//!   then `Op::ReturnToHand` every opponent Digimon at that level). Level-less opponent Digimon carry
//!   no level and are never the "lowest level" target.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_066::PLACE_GATE;
use crate::decision::prompt::catalog::ex6_066::PLACE_HAND_PICK;
use crate::decision::prompt::catalog::ex6_066::PLACE_HOST_PICK;

/// A Digimon card with [Aqua] or [Sea Animal] in one of its traits (over PRINTED + rule traits).
fn aqua_or_sea_animal(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && has_aqua_trait(&d, &crate::card_query::catalog::ex6_066::TRAIT_CONTAINS_1)
}

static MAIN_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: aqua_or_sea_animal,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_HAND_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
            prompt: &PLACE_HOST_PICK,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let Some(host) = paid.placement_host(0) else {
            return Ok(Outcome::Nothing);
        };
        let placed_level = paid
            .applied()
            .placed_cards(0, host)
            .next()
            .and_then(|card| ctx.registry.get(card))
            .map_or(CardNumber::ABSENT, |d| d.printed_level());

        // "return all of your opponent's Digimon with the SAME LEVEL as the placed card to the
        // hand." A level-less placed card matches no opponent Digimon (nothing to compare).
        let level = placed_level;
        if !level.exists() {
            return Ok(Outcome::Nothing);
        };
        Ok(ops_or_nothing(
            Simultaneous::ReturnToHand {
                targets: ctx
                    .all_digimons(Filter::opponent_digimon().min_level(level).max_level(level)),
            }
            .into_ops(),
        ))
    }),
});

/// `[Security]`: return ALL of the opponent's LOWEST-level Digimon to the hand.
fn security_return_lowest(ctx: &Ctx) -> RunResult {
    // Minimum printed level over the opponent's LEVELLED Digimon (level-less carry no level).
    let min_level = CardNumber::lowest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );
    let level = min_level;
    if !level.exists() {
        return Ok(Outcome::Nothing); // no levelled opponent Digimon
    };
    let ops: Vec<Op> = Simultaneous::ReturnToHand {
        targets: ctx.all_digimons(Filter::opponent_digimon().min_level(level).max_level(level)),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX6-066",
    name: "天星壊海",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(6),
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
                "[Main] By placing 1 Digimon card with [Aqua] or [Sea Animal] in one of its traits from your hand as 1 of your blue Digimon's bottom digivolution card, return all of your opponent's Digimon with the same level as the placed card to the hand.",
                "【メイン】自分の手札から、特徴に「水棲」を含むデジモンカード1枚を青の自分のデジモン1体の進化元の下に置くことで、置いたカードと同じLv.の相手のデジモン全てを手札に戻す。",
                "【主要】從我方手牌中，將1張含有「水棲」特徵的數碼寶貝卡放置在我方1隻藍色數碼寶貝的進化元下面，並將對方Lv.和放置的卡片相同的數碼寶貝全數放回手牌。",
                "【主要】可从我方的手牌中，将1张特征中包含“水栖”的数码宝贝卡牌置于我方1只蓝色数码宝贝的进化源最下方，并将对方所有与放置的卡牌Lv.数值相同的数码宝贝放回到其手牌中。",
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
                "[Security] Return all of your opponent's Digimon with the lowest level to the hand.",
                "【セキュリティ】最もLv.の低い相手のデジモン全てを手札に戻す。",
                "【安全區】將對方Lv.最低的數碼寶貝全數放回手牌。",
                "【安防】将对方所有Lv.数值最低的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_PLACE_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_return_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [Aqua] hand Digimon — the placement candidate.
    static AQUA4: CardDef = CardDef {
        number: "T-AQ4",
        name: "Aqua4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    // A blue host Digimon (the placement destination).
    static BLUEHOST: CardDef = CardDef {
        number: "T-BH",
        name: "Bluehostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Opponent Digimon at various levels.
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place a Lv.4 [Aqua] under a blue host → all opponent Lv.4 Digimon return to hand;
    // opponent Lv.3 stays. Revert-proof: swap the placed card to a Lv.3 and Lv.4 opponent survives.
    #[test]
    fn main_returns_opponent_digimon_of_placed_level() {
        let reg = Registry::new(vec![&CARD, &AQUA4, &BLUEHOST, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BH"])); // the blue host
        g.players[0].hand = vec!["EX6-066".into(), "T-AQ4".into()];
        g.players[1].battle.push(inst(10, &["T-O3"])); // Lv.3 — kept
        g.players[1].battle.push(inst(11, &["T-O4"])); // Lv.4 — returned (same as placed)
        g.players[1].battle.push(inst(12, &["T-O4"])); // Lv.4 — returned
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Placed under the host.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-AQ4"),
            "placed at the bottom"
        );
        // Both Lv.4 opponent Digimon returned; the Lv.3 stayed.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Lv.3 survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opponent Lv.4 returned"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "opponent Lv.4 returned"
        );
        assert!(c.players[1].hand.iter().filter(|x| *x == "T-O4").count() == 2);
    }

    // [Main] cost gate: with no blue host, the effect can't run (a no-op — nothing returned).
    #[test]
    fn main_no_op_without_blue_host() {
        let reg = Registry::new(vec![&CARD, &AQUA4, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-066".into(), "T-AQ4".into()]; // Aqua in hand, but no host
        g.players[1].battle.push(inst(11, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no host → nothing returned"
        );
    }

    // [Security]: return all opponent LOWEST-level Digimon (Lv.3) to hand; the Lv.4 stays.
    #[test]
    fn security_returns_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-O4"])); // p1 attacker (also an opponent target from p0's view)
        // p0's opponent = p1: give p1 a Lv.3 and Lv.4 to test the min.
        g.players[1].battle.push(inst(10, &["T-O3"])); // lowest — returned
        g.players[1].battle.push(inst(11, &["T-O3"])); // lowest — returned
        g.players[1].battle.push(inst(12, &["T-O4"])); // higher — kept
        g.players[0].security = vec!["EX6-066".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "a lowest (Lv.3) returned"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "a lowest (Lv.3) returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.4 (not lowest) stays"
        );
    }
}
