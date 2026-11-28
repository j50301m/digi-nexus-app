//! EX4-045 MetalGreymon（メタルグレイモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Cyborg], Virus.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Blocker＞
//!         [When Digivolving] 1 of your other Digimon may digivolve into a level 6 or lower Digimon
//!         card with [Garurumon] in its name in your hand for the digivolution cost. When that Digimon
//!         would digivolve by this effect, reduce the digivolution cost by 2.
//! Inherited: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!            the opponent to attack it instead.)
//! Security: (none)

use crate::card_query::catalog::ex4_045 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_045::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex4_045::SOURCE_PICK;
use crate::decision::prompt::catalog::ex4_045::TARGET_PICK;

fn garurumon_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(6)
        && query::NAME_CONTAINS_GARURUMON.matches(&d)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let sources = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
    let hand_cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, c)| {
            ctx.registry.get(c).is_some_and(garurumon_le6)
                && sources.iter().any(|source| {
                    ctx.hand_digivolution_payment_allows(
                        source,
                        *index,
                        &Payment::PrintedCost { discount: 2 },
                    )
                })
        })
        .map(|(i, _)| i)
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = hand_cands
            .iter()
            .flat_map(|&hand_index| {
                sources
                    .iter()
                    .filter(move |&source| {
                        ctx.hand_digivolution_payment_allows(
                            source,
                            hand_index,
                            &Payment::PrintedCost { discount: 2 },
                        )
                    })
                    .cloned()
                    .map(move |source| (hand_index, source))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex4_045::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-045",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] 1 of your other Digimon may digivolve into a level 6 or lower Digimon card with [Garurumon] in its name in your hand for the digivolution cost. When that Digimon would digivolve by this effect, reduce the digivolution cost by 2.",
            "【進化時】他の自分のデジモン1体を手札の名称に「ガルルモン」を含むLv.6以下の自分のデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
            "【進化時】我方1隻其他的數碼寶貝可以耗費進化消耗值進化成手牌中名稱包含「加魯魯獸」Lv.6以下的數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
            "【进化时】可以支付进化费用将我方另1只数码宝贝进化成手牌中的名称中包含“加鲁鲁兽”且等级不高于Lv.6的数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-2。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GARURUMON4: CardDef = CardDef {
        number: "T-GARU4",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SRC2: CardDef = CardDef {
        number: "T-SRC2",
        name: "Src2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Blocker＞ on the top box.
    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["T-SRC4", "EX4-045"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [When Digivolving]: another Digimon digivolves into a Lv.4 Garurumon in hand for 3 − 2 = 1.
    #[test]
    fn other_digimon_digivolves_into_garurumon_reduced() {
        let reg = Registry::new(vec![&CARD, &SRC4, &SRC3, &GARURUMON4, &SRC2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        // MetalGreymon digivolves from a Lv.4 source (iid 1).
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        // Another Digimon over a Lv.3 source → digivolves into the hand Garurumon.
        g.players[0].battle.push(inst(2, &["T-SRC3"]));
        g.players[0].hand = vec!["EX4-045".into(), "T-GARU4".into()];
        g.players[0].deck = vec!["T-SRC2".into(); 3];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.stack_top().map(String::as_str) == Some("T-GARU4")),
            "the OTHER Digimon digivolved into the hand Garurumon"
        );
        // MetalGreymon cost 3 + Garurumon line (3 − 2 = 1) = 4 memory.
        assert_eq!(crate::memory_from(c, 0), before - 4);
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
