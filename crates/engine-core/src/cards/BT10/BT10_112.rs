//! BT10-112 Jesmon GX（ジエスモンGX） — Red/Black Digimon, Lv.7, DP 15000, play cost 15, Mega, Data,
//!         [Holy Warrior]/[Royal Knight]/[X-Antibody].
//! Digivolve: Red Lv.6: Cost 5 / Black Lv.6: Cost 5 (two single-colour OR lines) +
//!         [Special Digivolution Condition] [Digivolve] 5 from a Lv.6 w/[Royal Knight] in its traits.
//! Effect: [When Digivolving] You may place 1 card with [Royal Knight] in its traits and a play cost
//!         of 13 or less from your hand or trash under this Digimon as its bottom digivolution card.
//!         Activate 1 of that card's [When Digivolving] effects as an effect of this Digimon. Then,
//!         ＜Blitz＞.
//!         [All Turns] While a card with [Royal Knight] in its traits is in this Digimon's
//!         digivolution cards, this Digimon gains ＜Piercing＞ and ＜Blocker＞, and gains ＜Security
//!         Attack +1＞ for each such card.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_112::PLACE_PICK;

/// "a card with [Royal Knight] in its traits and a play cost of 13 or less" — the place predicate.
fn rk_le13(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt10_112::TRAIT_EXACT_1.matches(&d) && d.is_play_cost_at_most(13)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // OPTIONAL "you may place 1 …" — candidates from hand and trash, (zone, index, card).
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(rk_le13) {
            cands.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(rk_le13) {
            cands.push((Zone::Trash, i, c.clone()));
        }
    }
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Hand => CardZone::Hand,
                _ => CardZone::Trash,
            })
            .collect();
        if let Some(&j) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
            .first()
            && let Some((zone, index, _)) = cands.get(j).cloned()
        {
            match zone {
                Zone::Hand => ops.push(Op::PlaceHandCardUnderAsDigivolution {
                    host: me.clone(),
                    hand_index: index,
                    bottom: true, // "as its bottom digivolution card"
                }),
                Zone::Trash => ops.push(Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Choose,
                    player: p,
                    host: me.clone(),
                    indices: vec![index],
                    below_top: false, // false = the BOTTOM of the stack (§4-4-2)
                }),
                _ => {}
            }
        }
    }
    if ops.is_empty() {
        return blitz(ctx);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
        if applied.count(0) == 0 {
            return blitz(ctx);
        }
        // Only the actual placed card's printed box is referenced (Q2043).
        // Existing sources are not alternatives when placement failed or was declined.
        Ok(Outcome::then_sequence(
            vec![Op::ActivateEffectBox {
                target_iid: me.clone(),
                invocation: EffectInvocation {
                    as_this_effect: Some(me),

                    all_boxes: false,
                    under_card: None,
                    optional: false,
                },
                when: When::WhenDigivolving,
                include_under: true,
                only_bottom: true,
                only_top_under: false,
            }],
            |ctx, _| blitz(ctx),
        ))
    }))
}

fn blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}
pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT10-112",
    name: "ジエスモンGX",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // Two single-colour OR lines from a Lv.6, cost 5.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition]: Lv.6 w/[Royal Knight] in traits, cost 5.
        DigivolveReq {
            colors: &[],
            level: Some(6),
            cost: 5,
            traits: &["ロイヤルナイツ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may place 1 card with [Royal Knight] in its traits and a play cost of 13 or less from your hand or trash under this Digimon as its bottom digivolution card. Activate 1 of that card's [When Digivolving] effects as an effect of this Digimon. Then, ＜Blitz＞.",
            "【進化時】自分の手札かトラッシュから、特徴に「ロイヤルナイツ」を持つ登場コスト13以下のカード1枚をこのデジモンの進化元の下に置ける。置いたカードの【進化時】効果1つをこのデジモンの効果として発揮する。その後、≪進撃≫。",
            "【進化時】從我方的手牌或廢卡區中，可將1張擁有「皇家騎士」特徵登場消耗值13以下的卡片放置在此數碼寶貝的進化元下面。放置的卡片中1項【進化時】效果將作為此數碼寶貝的效果發揮。之後，《進擊》。",
            "【进化时】可以从我方的手牌或废弃区中，将1张拥有“皇家骑士”特征且登场费用不高于13的卡牌置于此数码宝贝的进化源最下方。将所放置卡牌的1个【进化时】效果作为此数码宝贝的效果发动。此后，《进击》。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_under(pctx.self_iid.as_ref()?, |_, d| {
                    crate::card_query::catalog::bt10_112::TRAIT_EXACT_1.matches(&d)
                })
                .nonzero()
            },
            grants: &[
                CountedModifier::Keyword {
                    minimum: 1,
                    property: Property::Piercing,
                },
                CountedModifier::Keyword {
                    minimum: 1,
                    property: Property::Blocker,
                },
                CountedModifier::SecurityAttack(1),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 [Royal Knight] source (digivolve base, also matches the special line).
    static RK6: CardDef = CardDef {
        number: "T-RK6",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    // A [Royal Knight] card (cost 10 ≤ 13) with a [When Digivolving] box that DRAWS 1 — the place
    // target + the M5 canary.
    static RK_PLACE: CardDef = CardDef {
        number: "T-RKP",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a [Royal Knight] from hand under self, its [When Digivolving] box runs
    // (draws 1); with memory on its own side, Blitz offers no attack.
    #[test]
    fn when_digivolving_places_rk_invokes_box_with_memory_on_own_side() {
        let reg = Registry::new(vec![&CARD, &RK6, &RK_PLACE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-RK6"])); // Lv.6 [Royal Knight] source
        g.players[0].hand = vec!["BT10-112".into(), "T-RKP".into()]; // GX + the RK card to place
        g.players[0].deck = vec!["T-RK6".into(); 5]; // §8-1-3 draw + the M5 draw target
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // place yes
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the RK card
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // single box auto/pick
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let gx = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Jesmon GX on field");
        // The RK card is now the BOTTOM digivolution card.
        assert_eq!(
            gx.stack_bottom().map(String::as_str),
            Some("T-RKP"),
            "RK placed at the bottom"
        );
        // §8-1-3 draw (1) + the placed RK card's [When Digivolving] (1) = 2 deck cards consumed.
        assert_eq!(
            deck_before - c.players[0].deck.len(),
            2,
            "the placed card's [When Digivolving] ran (M5)"
        );
        // With memory still on its own side, Blitz offers no attack or later permission.
        assert!(crate::has_keyword(c, &reg, 1, Property::Blitz));
    }

    // box1 [All Turns]: with a [Royal Knight] under-card → ＜Piercing＞ + ＜Blocker＞ + ＜Sec A.+1＞.
    #[test]
    fn all_turns_grants_per_royal_knight_under_card() {
        let reg = Registry::new(vec![&CARD, &RK6]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.turn = 0;
        // Jesmon GX over ONE [Royal Knight] under-card.
        g.players[0].battle.push(inst(1, &["T-RK6", "BT10-112"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "＜Piercing＞ with an RK under-card"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞ with an RK under-card"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "＜Sec A.+1＞ for 1 RK under-card"
        );
        // TWO [Royal Knight] under-cards → ＜Sec A.+2＞.
        let mut g2 = Game::new();
        g2.phase = Phase::Main;
        g2.turn_count = 4;
        g2.turn = 0;
        g2.players[0]
            .battle
            .push(inst(1, &["T-RK6", "T-RK6", "BT10-112"]));
        assert!(
            crate::has_keyword(&g2, &reg, 1, Property::SecurityAttack(2)),
            "＜Sec A.+2＞ for 2 RK under-cards"
        );
    }

    // box1 [All Turns]: no [Royal Knight] under-card → no grant.
    #[test]
    fn all_turns_no_grant_without_royal_knight() {
        static PLAIN6: CardDef = CardDef {
            number: "T-PLN6",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN6]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["T-PLN6", "BT10-112"])); // non-RK under-card
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "no grant without an RK under-card"
        );
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
