//! ST13-03 ZubaEagermon（ズバイガーモン） — digimon / red / Lv.4 / DP 4000 / play 5 / Champion / Vaccine / [Weapon]·[Legend-Arms].
//! Digivolve: colors red·black; cost 2; level 3.
//! Effect: 【登場時】このデジモンを特徴に「Legend-Arms」を持つか黒の他の自分のデジモン1体の進化元の下に置くことで、DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【アタック時】特徴に「Legend-Arms」を持つか黒の自分のデジモンがいるとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st13_03::DELETE_LE3000;
use crate::decision::prompt::catalog::st13_03::DELETE_LE5000;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_UNDER_GATE_PROMPT),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |d| black_or_legend_arms(d, &crate::card_query::catalog::st13_03::TRAIT_EXACT_1),
        prompt: &PLACE_UNDER_HOST_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(t) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_LE5000,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
    }),
});

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        black_or_legend_arms(d, &crate::card_query::catalog::st13_03::TRAIT_EXACT_1)
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_LE3000,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST13-03",
    name: "ズバイガーモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::WEAPON, crate::TypeTrait::LEGEND_ARMS],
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
                "[On Play] By placing this Digimon under 1 of your other Digimon that's black or has [Legend-Arms] in its traits as its bottom digivolution card, delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【登場時】このデジモンを特徴に「Legend-Arms」を持つか黒の他の自分のデジモン1体の進化元の下に置くことで、DP5000以下の相手のデジモン1体を消滅させる。",
                "【登場時】將此數碼寶貝放置在1隻我方其他擁有「Legend-Arms」特徵或黑色的數碼寶貝的進化元下面，並消滅對方1隻DP值5000以下的數碼寶貝。",
                "【登场时】可将此数码宝贝置于我方1只拥有“Legend-Arms”特征或其它黑色数码宝贝的进化源最下方，并消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Digimon that's black or has [Legend-Arms] in its traits in play, delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】特徴に「Legend-Arms」を持つか黒の自分のデジモンがいるとき、DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】場上存在我方擁有「Legend-Arms」特徵或黑色數碼寶貝時，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】当我方场上存在拥有“Legend-Arms”特征或黑色的数码宝贝时，消灭对方1只DP不高于3000的数码宝贝。",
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
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACKHOST: CardDef = CardDef {
        number: "T-BLACKHOST",
        name: "BlackHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5000: CardDef = CardDef {
        number: "T-OPP5000",
        name: "Opp5000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn the_placement_is_the_cost_and_the_delete_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &BLACKHOST, &OPP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST13-03"]));
        g.players[0].battle.push(stack_of(10, &["T-BLACKHOST"]));
        g.players[1].battle.push(stack_of(20, &["T-OPP5000"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("ST13-03".into()),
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
            panic!("the placement cost must gate the delete (§15-7-2)");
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
    fn on_play_places_self_under_then_deletes_le5000() {
        let reg = Registry::new(vec![&CARD, &BLACKHOST, &OPP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(10, &["T-BLACKHOST"])); // eligible host
        g.players[0].hand = vec!["ST13-03".into()];
        g.players[1].battle.push(stack_of(20, &["T-OPP5000"])); // ≤5000 → deletable
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // host pick
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // delete pick
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let p0 = &e.committed().players[0];
        let host = p0.battle.iter().find(|i| i.iid == 10).expect("host alive");
        assert_eq!(
            host.stack(),
            vec!["ST13-03".to_string(), "T-BLACKHOST".to_string()]
        );
        assert!(e.committed().players[1].battle.iter().all(|i| i.iid != 20)); // deleted
    }

    static OPP3000: CardDef = CardDef {
        number: "T-OPP3000",
        name: "Opp3000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[1] inherited [When Attacking]: while a black Digimon is controlled and the carrier
    // attacks, delete 1 opponent ≤3000 DP Digimon.
    #[test]
    fn inherited_when_attacking_deletes_le3000_with_black_digimon() {
        let reg = Registry::new(vec![&CARD, &BLACKHOST, &OPP3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 100;
        // Carrier (top T-BLACKHOST) with ZubaEagermon buried; the top is itself black.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST13-03", "T-BLACKHOST"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP3000"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 opponent was deleted via the inherited [When Attacking]"
        );
    }

    #[test]
    fn on_play_with_no_eligible_host_does_nothing() {
        // No black / Legend-Arms other Digimon → can't pay the placement cost → no deletion.
        let reg = Registry::new(vec![&CARD, &OPP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST13-03".into()];
        g.players[1].battle.push(stack_of(20, &["T-OPP5000"]));
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        // ZubaEagermon enters; with no host the [On Play] fizzles (no decision, no deletion).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 20)); // survived
    }
}
