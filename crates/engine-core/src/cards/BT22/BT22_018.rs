//! BT22-018 Sangomon（サンゴモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Mollusk]·[LIBERATOR].
//! (Rule) Trait: Has [Aquatic] Type.
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect] [On Play] By placing this Digimon as the bottom digivolution card of any of your other
//!   Digimon with [Aqua] or [Sea Animal] in any of their traits, until your opponent's turn ends,
//!   that Digimon gains ＜Blocker＞ and can't be deleted in battle.
//! [Inherited] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

/// A host "with [Aqua] or [Sea Animal] in any of their traits" (digi-types, rule-trait aware).
fn aqua_or_sea(d: &impl CardTraits) -> bool {
    has_aqua_trait(d, &crate::card_query::catalog::bt22_018::TRAIT_CONTAINS_1)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_UNDER_GATE_PROMPT),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |d| aqua_or_sea(d),
        prompt: &PLACE_UNDER_HOST_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        let dur = until_their_turn_end(ctx);

        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![host.clone()],
                keyword: Kw::Blocker,
                duration: dur.clone(),
            },
            Op::GrantImmunity {
                targets: vec![host],
                immunity: Immunity::DeletionInBattle,
                duration: dur,
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT22-018",
    name: "サンゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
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
            "[On Play] By placing this Digimon as the bottom digivolution card of any of your other Digimon with [Aqua] or [Sea Animal] in any of their traits, until your opponent's turn ends, that Digimon gains ＜Blocker＞ and can't be deleted in battle.",
            "【登場時】このデジモンを特徴に「水棲」を含む他の自分のデジモンの進化元の下に置くことで、相手のターン終了まで、そのデジモンは≪ブロッカー≫を得て、バトルで消滅しない。",
            "【登場時】將此數碼寶貝放置在我方其他含有「水棲」特徵的數碼寶貝的進化元下面，在對方回合結束前，該數碼寶貝獲得《格擋》，且不會在對戰中消滅。",
            "【登场时】可将此数码宝贝置于我方其它特征中包含“水栖”的数码宝贝进化源最下方，直到对方的回合结束为止，该数码宝贝获得《阻挡者》效果，且不会因战斗而被消灭。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    // inherited ＜Jamming＞ — a grant to the host while this sits as a digivolution card.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AQUA_HOST: CardDef = CardDef {
        number: "T-AQUA",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn the_placement_is_the_cost_and_the_grants_are_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &AQUA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT22-018"]));
        g.players[0].battle.push(inst(10, &["T-AQUA"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT22-018".into()),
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
            panic!("the placement cost must gate the host's grants (§15-7-2)");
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

    // [On Play]: place Sangomon under an [Sea Animal] host → the host gains ＜Blocker＞ + can't-be-deleted-in-battle.
    #[test]
    fn on_play_places_and_grants_host() {
        let reg = Registry::new(vec![&CARD, &AQUA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AQUA"])); // the [Sea Animal] host
        g.players[0].hand = vec!["BT22-018".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT22-018"),
            "buried as bottom dv card"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Keyword(Property::Blocker)),
            "host gained ＜Blocker＞"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "host can't be deleted in battle"
        );
    }

    // No [Aqua]/[Sea Animal] host in play → the [On Play] does nothing (the cost can't be paid).
    #[test]
    fn on_play_noop_without_eligible_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLN"]));
        g.players[0].hand = vec!["BT22-018".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Sangomon entered as its own instance (not placed under), host untouched.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-018"))
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            !mods.contains(&Modifier::Keyword(Property::Blocker)),
            "no grant without an eligible host"
        );
    }

    // inherited ＜Jamming＞ grants the host the keyword while Sangomon is a digivolution card.
    #[test]
    fn inherited_jamming_grant() {
        let reg = Registry::new(vec![&CARD, &AQUA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-018", "T-AQUA"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Keyword(Property::Jamming)),
            "inherited ＜Jamming＞ live on the host"
        );
    }
}
