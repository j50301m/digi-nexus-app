//! EX3-014 Dorbickmon（ドルビックモン） — digimon / red / Lv.6 / DP 12000 / play 13 / Mega / Virus / [Dragonkin]·[Big Death-Stars].
//! Digivolve: colors red; cost 4; level 5.
//! Effect: ≪速攻≫（このデジモンは登場したターンでもアタックできる）【登場時】DP3000以下の相手のデジモン1体を消滅させる。このデジモンの進化元の特徴に「竜」を含むカード1枚ごとに、このDP消滅効果の上限+2000。
//! [特殊登場] デジクロス-2:特徴に「竜」を含む名称の異なるデジモンカード5枚登場するとき、手札/バトルエリアからこのカードの下に置ける。1枚ごとに登場コストをマイナスする
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_014::DELETE_PROMPT;

/// 「特徴に「竜」を含む」 — Q3377: one family, read as a substring of the Japanese trait.
fn has_dragon_key(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex3_014::TRAIT_CONTAINS_1.matches(&d)
}

/// +2000 per under-card of THIS Digimon whose trait matches a dragon keyword (Q3377).
fn dp_cap_bonus(ctx: &Ctx) -> i32 {
    let Some(me) = ctx.self_iid.clone() else {
        return 0;
    };
    let Some((p, ix)) = crate::find_instance(ctx.game, me) else {
        return 0;
    };
    let Some(inst) = ctx.game.battle(p).nth(ix) else {
        return 0;
    };
    let count = inst
        .under_cards(ctx.registry)
        .filter(|(_, d)| has_dragon_key(*d))
        .count();
    2000i32.saturating_mul(count as i32)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(3000_i32).plus(dp_cap_bonus(ctx));
    // "Delete 1 … with [cap] DP or less" — mandatory when a target exists (§4-10 numeric delete).
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(cap.plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-014",
    name: "ドルビックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::BIG_DEATH_STARS,
    ],
    properties: &[Property::Rush],
    // M6 DigiXros -2: up to 5 differently-named cards each with a [Dragon]/[saur]/[Ceratopsian] trait.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            trait_fragments: &["竜"],
            max: 5,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: true, // "w/different names"
    }],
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
            "[On Play] Delete 1 of your opponent's Digimon with 3000 DP or less. For each card with [Dragon], [saur], or [Ceratopsian] in one of its traits in this Digimon's digivolution cards, add 2000 to the maximum DP you can choose with this effect.",
            "【登場時】DP3000以下の相手のデジモン1体を消滅させる。このデジモンの進化元の特徴に「竜」を含むカード1枚ごとに、このDP消滅効果の上限+2000。",
            "【登場時】消滅對方1隻DP值3000以下的數碼寶貝。此數碼寶貝的進化元中每有1張含有「龍」特徵的卡片，此DP消滅效果的上限+2000。",
            "【登场时】消灭对方1只DP不高于3000的数码宝贝。此数码宝贝的进化源中每存在1张特征中包含“龙”的卡牌，此DP消灭效果的上限+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAGON_U: CardDef = CardDef {
        number: "T-DRGU",
        name: "Dragonunder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        traits: &[crate::TypeTrait::DRAGON],
        ..CardDef::EMPTY
    };
    static DP3000: CardDef = CardDef {
        number: "T-3K",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DP5000: CardDef = CardDef {
        number: "T-5K",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Five differently-NAMED cards, each with an exact dragon trait (the M6 DigiXros materials).
    static M_A: CardDef = CardDef {
        number: "T-MA",
        name: "AlphaDrag",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        // [Dragonkin] — a COMPOUND trait that CONTAINS "Dragon": satisfies the slot via
        // substring match (Q3377), but NOT under the former exact `e == t` (so this bites a revert).
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    static M_B: CardDef = CardDef {
        number: "T-MB",
        name: "BetaSaur",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static M_C: CardDef = CardDef {
        number: "T-MC",
        name: "GammaCerat",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CERATOPSIAN],
        ..CardDef::EMPTY
    };
    static M_D: CardDef = CardDef {
        number: "T-MD",
        name: "DeltaDrag",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DRAGON],
        ..CardDef::EMPTY
    };
    static M_E: CardDef = CardDef {
        number: "T-ME",
        name: "EpsilonDrag",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DRAGON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Base cap 3000: played fresh from hand (no dragon under-cards), a 3000-DP opponent Digimon is
    // deletable, a 5000-DP one is not. (Cost 13 with memory 13 → 0, which is not < 0, so p0's turn
    // continues.)
    #[test]
    fn on_play_deletes_within_base_cap() {
        let reg = Registry::new(vec![&CARD, &DP3000, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-014".into()];
        g.players[1].battle.push(inst(10, &["T-3K"]));
        g.players[1].battle.push(inst(11, &["T-5K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "cap 3000: only the 3000-DP target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3000-DP Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000-DP Digimon survives"
        );
    }

    // The cap rises +2000 per dragon-trait under-card (Q3377 substring): DigiXros ONE [Dragon] material
    // under Dorbickmon → the [On Play] cap is 3000 + 2000 = 5000, so a 5000-DP opponent becomes
    // deletable. (The DigiXros places the dragon card as an under-card, then the [On Play] fires.)
    #[test]
    fn on_play_cap_raised_by_dragon_undercards() {
        let reg = Registry::new(vec![&CARD, &DRAGON_U, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-014".into(), "T-DRGU".into()]; // DigiXros material = the [Dragon] card
        g.players[1].battle.push(inst(10, &["T-5K"])); // a 5000-DP target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Hand(1)], // the [Dragon] under-card
        });
        let mut guard = 0;
        let mut saw_target = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "cap raised to 5000 → the 5000-DP Digimon is a target"
                    );
                    saw_target = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_target,
            "the [On Play] offered the 5000-DP target (cap raised by the dragon under-card)"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000-DP Digimon deleted under the raised cap"
        );
    }

    // M6 DigiXros: 5 differently-named dragon-trait materials → base 13 − 2×5 = 3 cost paid.
    #[test]
    fn digixros_five_distinct_names_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &M_A, &M_B, &M_C, &M_D, &M_E]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 13;
        g.next_iid = 20;
        g.players[0].hand = vec![
            "EX3-014".into(),
            "T-MA".into(),
            "T-MB".into(),
            "T-MC".into(),
            "T-MD".into(),
            "T-ME".into(),
        ];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
                crate::XrosMaterialData::Hand(3),
                crate::XrosMaterialData::Hand(4),
                crate::XrosMaterialData::Hand(5),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            r = e.answer_choice(Answer::Iids(vec![])); // [On Play]: no opponent target
        }
        let c = e.committed();
        let dor = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX3-014"))
            .expect("Dorbickmon on the field");
        assert_eq!(dor.stack().len(), 6, "5 materials placed under Dorbickmon");
        assert_eq!(
            before - c.memory,
            3,
            "DigiXros -2 × 5 materials: 13 − 10 = 3 paid"
        );
    }

    // M6 distinct_names: two materials that SHARE a name (different card numbers) don't fit the
    // distinct-names line → the DigiXros is a no-op.
    #[test]
    fn digixros_rejects_duplicate_names() {
        // T-MA and T-MA2 share the name "AlphaDrag" but differ in card number.
        static M_A2: CardDef = CardDef {
            number: "T-MA2",
            name: "AlphaDrag",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::DRAGON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &M_A, &M_A2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 13;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX3-014".into(), "T-MA".into(), "T-MA2".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ], // same NAME
        });
        assert_eq!(r, StepResult::Idle, "illegal DigiXros → no-op");
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX3-014")),
            "same-named materials violate distinct_names → no DigiXros"
        );
        assert_eq!(c.memory, before, "no cost paid");
    }

    // Stage C (Q8, user ruling 2026-08-25): "w/different names" compares the names the
    // materials have RIGHT NOW (Q2080, grade A−). Both directions, on the BATTLE field — the only
    // zone where an instance can carry a rename.
    //
    // Revert proof (both tests): put the printed comparison back in
    // `xros_materials_distinct_names` (`sim/xros_link.rs`) —
    //   `let names: Vec<&str> = materials.iter().filter_map(|m| m.map(|c| c.printed_name_for_test())).collect();`
    // is not expressible (no raw printed-name getter). The equivalent single-line revert is to hand
    // the comparison a printed carrier in `Reader::xros_materials_accepted` (`sim/xros_link.rs`,
    // the `XrosMaterial::Battle` arm):
    //   `self.registry.get(&candidate.display).map(|def| crate::LiveCard::as_if_top(self.game, self.registry, *iid, def))`
    // in place of `crate::FieldCard::in_battle(self.game, self.registry, *iid)` — its NAME is the
    // print while its colours still fold the board. Both tests below then go red.
    #[test]
    fn distinct_names_reads_the_names_the_materials_have_now() {
        // T-MA and T-MA2 both print "AlphaDrag"; renaming ONE of them makes them different.
        static M_A2: CardDef = CardDef {
            number: "T-MA2",
            name: "AlphaDrag",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::DRAGON],
            ..CardDef::EMPTY
        };
        static M_B: CardDef = CardDef {
            number: "T-MB14",
            name: "BetaDrag",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::DRAGON],
            ..CardDef::EMPTY
        };
        /// `rename` = the name each battle material is given, `None` = leave the print alone.
        fn xros(cards: [&'static CardDef; 2], rename: [Option<&str>; 2]) -> bool {
            let reg = Registry::new(vec![&CARD, cards[0], cards[1]]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 13;
            g.next_iid = 20;
            for (i, (def, name)) in cards.iter().zip(rename).enumerate() {
                let mut m = inst(1 + i as crate::Iid, &[def.number]);
                if let Some(name) = name {
                    m.buffs_mut().push(Buff::rule(
                        BuffKind::OverrideCardInfo {
                            name: Some(name.to_string()),
                            colors: Vec::new(),
                            base_dp: None,
                        },
                        crate::DurationData::ThisTurn,
                    ));
                }
                g.players[0].battle.push(m);
            }
            g.players[0].hand = vec!["EX3-014".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![
                    crate::XrosMaterialData::Battle(1),
                    crate::XrosMaterialData::Battle(2),
                ],
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                if let Some(DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                }) = e.decision().map(|d| &d.kind)
                {
                    let order = constraints.complete_order(selected, &[]).unwrap();
                    r = e.answer_choice(Answer::Indices(order));
                    continue;
                }
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                r = match kind {
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX3-014"))
        }
        assert!(
            !xros([&M_A, &M_A2], [None, None]),
            "control: two [AlphaDrag] on the field violate w/different names"
        );
        assert!(
            xros([&M_A, &M_A2], [None, Some("GammaDrag")]),
            "renaming one of them makes the two names different — the DigiXros fits"
        );
        assert!(
            !xros([&M_A, &M_B], [None, Some("AlphaDrag")]),
            "renaming one INTO the other's name makes them the same — the DigiXros stops fitting"
        );
    }
}
