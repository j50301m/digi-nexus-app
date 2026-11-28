//! ST13-02 Zubamon（ズバモン） — digimon / red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Weapon]·[Legend-Arms].
//! Digivolve: colors red·black; cost 0; level 2.
//! Effect: 【登場時】このデジモンを特徴に「Legend-Arms」を持つか黒の他の自分のデジモン1体の進化元の下に置くことで、自分のデッキの上から1枚オープンする。そのカードが特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカードならコストを支払わずに登場できる。残りは手札に加える。
//! Inherited: 【アタック時】特徴に「Legend-Arms」を持つか黒の自分のデジモンがいるとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st13_02::DELETE_LE3000;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_UNDER_GATE_PROMPT),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |d| black_or_legend_arms(d, &crate::card_query::catalog::st13_02::TRAIT_EXACT_1),
        prompt: &PLACE_UNDER_HOST_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        reveal_then_play_one(
            ctx,
            1,
            RevealRest::Hand,
            false,
            |argument_0| {
                legend_arms_digimon_le7(
                    argument_0,
                    &crate::card_query::catalog::st13_02::TRAIT_EXACT_1,
                )
            },
            |_| Ok(Outcome::Sequence(Vec::new())),
        )
    }),
});

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        black_or_legend_arms(d, &crate::card_query::catalog::st13_02::TRAIT_EXACT_1)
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
    number: "ST13-02",
    name: "ズバモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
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
            level: Some(2),
            cost: 0,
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
                "[On Play] By placing this Digimon under 1 of your other Digimon that's black or has [Legend-Arms] in its traits as its bottom digivolution card, you may reveal the top card of your deck. If that card is a Digimon card with [Legend-Arms] in its traits and a play cost of 7 or less, you may play it without paying its memory cost. Add the rest to your hand.",
                "【登場時】このデジモンを特徴に「Legend-Arms」を持つか黒の他の自分のデジモン1体の進化元の下に置くことで、自分のデッキの上から1枚オープンする。そのカードが特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカードならコストを支払わずに登場できる。残りは手札に加える。",
                "【登場時】將此數碼寶貝放置在1隻我方其他擁有「Legend-Arms」特徵或黑色的數碼寶貝的進化元下面，並從我方卡組最上面翻開1張卡片。若是擁有「Legend-Arms」特徵且登場消耗值7以下的數碼寶貝卡則不需耗費消耗值即可登場。其餘卡片加入手牌。",
                "【登场时】可将此数码宝贝置于我方1只拥有“Legend-Arms”特征或其它黑色数码宝贝的进化源最下方，并翻开我方卡组最上方的1张卡牌。若翻开的卡牌为拥有“Legend-Arms”特征的登场费用不高于7的数码宝贝卡牌时可以不支付费用登场。剩余的卡牌加入手牌。",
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
    static LA3: CardDef = CardDef {
        number: "T-LA3",
        name: "LegendArms3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BLACKHOST, &LA3, &OPP3000])
    }

    #[test]
    fn on_play_places_self_under_and_plays_revealed_legend_arms() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(10, &["T-BLACKHOST"])); // the only eligible host
        g.players[0].hand = vec!["ST13-02".into()];
        g.players[0].deck = vec!["T-LA3".into()]; // top card = a Legend-Arms ≤7 Digimon
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        // Play Zubamon → [On Play] asks to pay the "By placing …" cost.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // pay "By placing …" → host pick
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // host chosen → reveal play pick
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // play the revealed LA
        let p0 = &e.committed().players[0];
        // Zubamon is gone from the field; it now sits at the BOTTOM of the host's stack.
        let host = p0.battle.iter().find(|i| i.iid == 10).expect("host alive");
        assert_eq!(
            host.stack(),
            vec!["ST13-02".to_string(), "T-BLACKHOST".to_string()]
        );
        // The revealed Legend-Arms Digimon was played to the field (deck now empty).
        assert!(
            p0.battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LA3"))
        );
        assert!(p0.deck.is_empty());
    }

    #[test]
    fn the_placement_is_the_cost_and_the_reveal_is_what_it_buys() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST13-02"]));
        g.players[0].battle.push(stack_of(10, &["T-BLACKHOST"]));
        g.players[0].deck = vec!["T-LA3".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("ST13-02".into()),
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
            panic!("the placement cost must gate the reveal (§15-7-2)");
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
    fn inherited_when_attacking_deletes_small_opponent() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Attacker: a black carrier with Zubamon as its inherited (bottom) card.
        let mut atk = stack_of(10, &["ST13-02", "T-BLACKHOST"]);
        atk.played_this_turn = false;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(20, &["T-OPP3000"])); // ≤ 3000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        // The [When Attacking] delete asks for a target.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![20]));
        }
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 20),
            "the ≤3000 opponent Digimon was deleted by the inherited [When Attacking]"
        );
    }
}
