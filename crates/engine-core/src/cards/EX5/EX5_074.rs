//! Q3690–Q3691: Digimon-effect immunity includes security Digimon effects, not attacker grants.
//! The printed attribute is NO DATA, not Unknown; it is retained as an untyped trait.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_074::RETURN_UP_TO_4;

/// A card with the [Deva] or [Four Sovereigns] trait (the trash-return pool).
fn deva_or_foursov(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex5_074::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex5_074::TRAIT_EXACT_2.matches(&d)
}

/// `[On Play]/[When Attacking]`: return up to 4 [Deva]/[Four Sovereigns] cards from the trash to the
/// deck bottom; for each returned, all opponent Digimon get -4000 DP for the turn.
static RETURN_THEN_DEBUFF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: deva_or_foursov,
        count: CostCardCount::UpTo(4),
        prompt: &RETURN_UP_TO_4,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let k = input.paid().map_or(0, |paid| paid.applied().count(0)) as i32;
        {
            Ok(ops_or_nothing(vec![Op::AddTimedDigimonAura {
                controller: ctx.controller,
                dp: -4000 * k,
                restriction: None,
                max_digivolution_cards: None,
                max_level: None,
                suspended: None,
                side: AuraSide::Opponent,
                duration: Duration::ThisTurn,
            }]))
        }
    }),
});

/// `[When Attacking]`: for each of your [Four Sovereigns] Digimon, trash the top of the opponent's
/// security stack. (Fanglongmon is [God Beast] → does not self-count.)
fn trash_security_per_foursov(ctx: &Ctx) -> RunResult {
    let n = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| crate::card_query::catalog::ex5_074::TRAIT_EXACT_2.matches(&d))
        })
        .count();
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: u8::try_from(n).unwrap_or(u8::MAX),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-074",
    name: "ファンロンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.6 w/[Four Sovereigns] trait: Cost 4.
        DigivolveReq {
            level: Some(6),
            cost: 4,
            traits: &["四聖獣"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::GOD_BEAST],
    attribute: Attribute::NoData,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play][When Attacking] By returning up to 4 cards with the [Deva] or [Four Sovereigns] trait from your trash to the bottom of the deck, for each one, all your opponent's Digimon get -4000 DP for the turn.",
                "【登場時】【アタック時】自分のトラッシュから、特徴に「デーヴァ」/「四聖獣」を持つカード4枚までをデッキの下に戻すことで、戻した1枚ごとに、ターン終了まで、相手のデジモン全てをDP-4000。",
                "【登場時】【攻擊時】從我方廢卡區中，將至多4張擁有「十二神將」/「四聖獸」特徵的卡片放回卡組下面，每放回1張，在回合結束前，對方全體數碼寶貝的DP值-4000。",
                "【登场时】【攻击时】可从我方的废弃区中，将最多4张拥有“十二神将”/“四圣兽”特征的卡牌放回到卡组最下方，每放回1张，直到回合结束为止，对方所有数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] For each of your Digimon with the [Four Sovereigns] trait, trash the top card of your opponent's security stack.",
                "【アタック時】特徴に「四聖獣」を持つ自分のデジモン1体ごとに、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】我方每有1隻擁有「四聖獸」特徵的數碼寶貝，從對方安全區最上面廢除1張卡片。",
                "【攻击时】我方场上每存在1只拥有“四圣兽”特征的数码宝贝，丢弃对方安防区最上方的1张卡牌。",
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
                stages: &RETURN_THEN_DEBUFF_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_THEN_DEBUFF_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_security_per_foursov(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOV6: CardDef = CardDef {
        number: "T-SOV6",
        name: "Sovereign6",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };
    // A [Deva]/[Four Sovereigns] card living in the trash (the return pool).
    static DEVA_TRASH: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.attribute.as_trait(), ["NODATA"]);
        assert!(test_base_traits(&CARD).any(|t| t == "NODATA"));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(6) && r.cost == 6)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["四聖獣"] && r.cost == 4)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"神獣型")
        );
        assert_eq!(
            CARD.persistent.len(),
            1,
            "the [All Turns] immunity persistent"
        );
    }

    // [On Play]: return 2 [Deva]/[Four Sov] cards from the trash to the deck bottom → all opponent
    // Digimon get -8000 DP for the turn (−4000 × 2).
    #[test]
    fn on_play_returns_up_to_4_and_debuffs_all_opponents() {
        let reg = Registry::new(vec![&CARD, &DEVA_TRASH, &FOE, &FILL, &SOV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-074".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].trash = vec!["T-DEVA".into(), "T-DEVA".into(), "T-FILL".into()]; // 2 returnable
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // DP 9000
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // DP 9000
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // Return both [Deva] cards (the two returnable trash entries).
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..options.len()).collect()),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "9000 − 8000 (2 returned × 4000)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            1000,
            "the debuff hit every opponent Digimon"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| x.as_str() == "T-DEVA")
                .count(),
            0,
            "the 2 [Deva] left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-DEVA"),
            "…to the deck bottom"
        );
    }

    // [When Attacking] (effect index 1): the same return-then-debuff body off an attack — returning
    // 2 [Deva]/[Four Sovereigns] cards from the trash gives every opponent Digimon -8000 DP.
    #[test]
    fn when_attacking_returns_trash_cards_and_debuffs_all_opponents() {
        let reg = Registry::new(vec![&CARD, &DEVA_TRASH, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-074"], false)); // the attacker
        g.players[0].trash = vec!["T-DEVA".into(), "T-DEVA".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // the suspended attack target
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // a bystander that keeps the debuff
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Number(2), Answer::Indices(vec![0, 1])], // return both trash cards
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            9000 - 8000,
            "-4000 DP per returned card, on every opponent Digimon"
        );
        assert!(c.players[0].trash.is_empty(), "both cards left the trash");
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-DEVA"),
            "…to the BOTTOM of the deck"
        );
    }

    // [When Attacking] (effect[2]): with 1 OTHER [Four Sovereigns] Digimon (Fanglongmon is [God Beast],
    // not counted), trash 1 card from the top of the opponent's security stack. Attacking a suspended
    // Digimon avoids a player security check muddying the count.
    #[test]
    fn attack_trashes_opponent_security_per_foursov() {
        let reg = Registry::new(vec![&CARD, &SOV6, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        let mut fang = inst(1, &["EX5-074"], false); // God Beast → does not self-count
        fang.entered_turn = 0;
        g.players[0].battle.push(fang);
        g.players[0].battle.push(inst(2, &["T-SOV6"], false)); // the 1 [Four Sovereigns] Digimon → N = 1
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // a suspended target (no player check)
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the "up to 4" return (empty trash anyway)
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "1 opponent security card was trashed (1 [Four Sovereigns] Digimon; Fanglongmon excluded)"
        );
    }

    // [All Turns]: Fanglongmon carries `Immunity::OpponentDigimonEffects` (Q3690/Q3691 edges are the
    // immunity's own source-scoping).
    #[test]
    fn immune_to_opponent_digimon_effects() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-074"], false));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "the [All Turns] immunity is live"
        );
    }
}
