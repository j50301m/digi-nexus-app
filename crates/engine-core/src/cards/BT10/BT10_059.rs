//! BT10-059 Spadamon（スパーダモン） — Black/Red Digimon, Lv.3, DP 2000, play cost 4, Rookie,
//! [Weapon]/[Legend-Arms]/[Xros Heart], Free.
//! Digivolve: Black Lv.2: Cost 1 / Red Lv.2: Cost 1 (two single-colour OR lines).
//! Effect: [On Play] By placing this Digimon under 1 of your Digimon with [Legend-Arms] or [Xros
//!           Heart] in its traits as its bottom digivolution card, ＜De-Digivolve 1＞ 1 of your
//!           opponent's Digimon.
//! Inherited: [When Attacking][Once Per Turn] Reveal the top 3 cards of your deck. Add 1 card with
//!           [Legend-Arms] or [Xros Heart] in its traits among them to your hand. Place the rest at
//!           the bottom of your deck in any order.
//! Security: (none)
//!
//! - digivolve: two single-colour OR lines (Black/Red Lv.2 cost 1).
//!
//! References: Q1986, §15-7.

use crate::card_query::catalog::bt10_059 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_059::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt10_059::REVEAL_PICK;

/// A card with the [Legend-Arms] or [Xros Heart] trait (rule-trait view).
/// Asked of BOTH a revealed card (the inherited box) and a board card (the `[On Play]` placement
/// host), so it takes the shared [`CardFacts`] view.
fn legend_arms_or_xros_heart(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1) || c.matches_trait(&query::PRINTED_2)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_UNDER_GATE_PROMPT),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |d| legend_arms_or_xros_heart(d),
        prompt: &PLACE_UNDER_HOST_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }]))
    }),
});

fn inherited_reveal_add_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen =
                pick_one_revealed_where(ctx, &revealed, legend_arms_or_xros_heart, &REVEAL_PICK)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-059",
    name: "スパーダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WEAPON,
        crate::TypeTrait::LEGEND_ARMS,
        crate::TypeTrait::XROS_HEART,
    ],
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
                "[On Play] By placing this Digimon under 1 of your Digimon with [Legend-Arms] or [Xros Heart] in its traits as its bottom digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of 1 of your opponent's Digimon. Stop trashing when you would trash a level 3 card or the Digimon's last card.)",
                "【登場時】このデジモンを特徴に「Legend-Arms」か「クロスハート」を持つ自分のデジモン1体の進化元の下に置くことで、相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。",
                "【登場時】將此數碼寶貝放置在1隻我方擁有「Legend-Arms」或「Xros Heart」特徵的數碼寶貝的進化元下面，並將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
                "【登场时】可将此数码宝贝置于我方1只拥有“Legend-Arms”或“Xros Heart”特征的数码宝贝进化源最下方，并将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Reveal the top 3 cards of your deck. Add 1 card with [Legend-Arms] or [Xros Heart] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【アタック時】[ターンに1回]自分のデッキの上から3枚オープンする。その中の特徴に「Legend-Arms」か「クロスハート」を持つカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【攻擊時】［每回合1次］從我方卡組最上面翻開3張卡片。將其中1張擁有「Legend-Arms」或「Xros Heart」特徵的卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【攻击时】[每回合1次]翻开我方卡组最上方的3张卡牌。将其中1张拥有“Legend-Arms”或“Xros Heart”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_reveal_add_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LA_HOST: CardDef = CardDef {
        number: "T-LAH",
        name: "Legendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OPB",
        name: "Oppbasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: placing Spadamon under a [Legend-Arms] host (bottom), then De-Digivolve 1 the
    // opponent's Lv.4 (over a Lv.3 base) — its top is trashed back to the Lv.3.
    #[test]
    fn the_placement_is_the_cost_and_the_de_digivolve_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &LA_HOST, &OPP, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT10-059"]));
        g.players[0].battle.push(inst(10, &["T-LAH"]));
        g.players[1].battle.push(inst(20, &["T-OPB", "T-OPP"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT10-059".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("the placement cost must gate the ＜De-Digivolve＞ (§15-7-2)");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::PlaceUnderAsDigivolution {
                    source: 1,
                    host: 10
                }]
            ),
            "the cost batch holds the placement and nothing else: {cost:?}"
        );
    }

    #[test]
    fn on_play_places_under_host_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &LA_HOST, &OPP, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LAH"])); // the host
        g.players[0].hand = vec!["BT10-059".into()];
        g.players[1].battle.push(inst(10, &["T-OPB", "T-OPP"])); // opp Lv.4 over a Lv.3 base
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the placement
                // Two distinct ChooseDigimon decisions share the kind: the host pick offers iid 1
                // (the friendly [Legend-Arms] host), the De-Digivolve pick offers iid 10 (the
                // opponent). Pick whichever the offered options actually contain.
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&1) { 1 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Spadamon is now a digivolution card under the host (bottom).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT10-059"),
            "Spadamon placed at bottom"
        );
        // The opponent's Lv.4 was De-Digivolved back to the Lv.3 base.
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPB"),
            "De-Digivolved to the Lv.3"
        );
    }

    // Q1986: with no opponent Digimon, the placement still happens (the De-Digivolve has no target).
    #[test]
    fn on_play_places_even_without_dedigivolve_target() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LAH"]));
        g.players[0].hand = vec!["BT10-059".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The mandatory host pick (the De-Digivolve has no opponent target here).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT10-059"),
            "placed despite no De-Digivolve target"
        );
    }

    static HOST59: CardDef = CardDef {
        number: "T-HOST59",
        name: "Hostmon59",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LA_REV: CardDef = CardDef {
        number: "T-LAR",
        name: "LegendRevealed",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static PLAIN59: CardDef = CardDef {
        number: "T-PL59",
        name: "Plain59",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // inherited [When Attacking][OPT]: Spadamon must be BURIED for ActiveAt::Inherited to be live.
    // Reveal top 3, add the sole [Legend-Arms]/[Xros Heart] card, rest to deck bottom.
    #[test]
    fn inherited_when_attacking_reveals_and_adds_one() {
        let reg = Registry::new(vec![&CARD, &HOST59, &LA_REV, &PLAIN59]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT10-059", "T-HOST59"]));
        // top -> down: T-LAR, T-PL59, T-PL59.
        g.players[0].deck = vec!["T-PL59".into(), "T-PL59".into(), "T-LAR".into()];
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LAR"),
            "the [Legend-Arms] revealed card was added"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-PL59").count(),
            2,
            "the rest went to the deck bottom"
        );
    }

    #[test]
    fn two_color_or_lines() {
        assert_eq!(CARD.colors, &[Color::Black, Color::Red]);
        assert_eq!(CARD.digivolve.len(), 2);
    }
}
