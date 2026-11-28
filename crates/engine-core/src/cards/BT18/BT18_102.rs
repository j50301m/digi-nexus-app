//! BT18-102 Susanoomon ACE（スサノオモンACE） — digimon / white / Lv.7 / DP 16000 / play 9 / Mega / Vaccine / [Shaman].
//! Digivolve: colors ; cost 6; level 6.
//! Effect: [特殊進化] 〔進化〕特徴に「ハイブリッド体」を持つカードが下に10枚ある「神原拓也」/「源輝二」:コスト6
//! [手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【進化時】【アタック時】DP10000以下の相手のデジモン1体を消滅させる。このデジモンの進化元の色1色ごとに、このDP消滅効果の上限+2000。【アタック時】このデジモンの進化元から、テイマーカード5枚までをセキュリティの下に置くことで、置いた1枚ごとに、相手のセキュリティを上から1枚破棄する。〈ルール〉特徴:形態「ハイブリッド体」を持つ。
//! [特別ルール] ≪オーバーフロー《-5》≫（エリアかカードの下から、それ以外の場所に送られる場合、メモリー-5）
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_102::DELETE_PICK;
use crate::decision::prompt::catalog::bt18_102::PLACE_SEC_PICK;

fn is_hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_102::TRAIT_EXACT_1.matches(&d)
}

/// `{Hand}[Counter]` ＜Blast Digivolve＞: a legal source blast-digivolves into THIS card for cost 0.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT18-102");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// effect[1]/[2] `[When Digivolving]`/`[When Attacking]`: delete 1 opponent Digimon with effective DP
/// ≤ (10000 + 2000 × distinct colours in THIS card's digivolution cards).
fn when_digivolving_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cap = CardNumber::new(10000_i32).plus(
        CardNumber::new(distinct_colors_under(ctx.game, ctx.registry, me) as i32).times(2000),
    );
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(cap.plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// effect[3] `[When Attacking]` (N3): place up to 5 Tamer under-cards of SELF as the bottom security
/// cards (PLAYER-ORDERED, Q3054), then trash the opponent's top security card once per placed card.
static PLACE_SECURITY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::PlaceDigivolutionOnSecurity {
        host: CostPlacementHost::This,
        accept: |d| d.printed_card_type() == CardType::Tamer,
        count: CostCardCount::UpTo(5),
        prompt: &PLACE_SEC_PICK,
        bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: input.paid().unwrap().applied().count(0) as u8,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT18-102",
    name: "スサノオモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(9),
    // (Multicolor) Lv.6 cost-6 line — unconstrained colour (`colors: &[]`).
    digivolve: &[DigivolveReq {
        level: Some(6),
        cost: 6,
        ..DigivolveReq::EMPTY
    }],
    // N2: spirit onto a [Takuya Kanbara] OR [Koji Minamoto] with ≥10 [Hybrid] cards under it, treated
    // as a Lv.6 Digimon, for a fixed memory cost of 6 (Q3055 — ≥10).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 6,
        },
        names: &["神原拓也", "源輝二"],

        cost: SpiritCost::Memory(6),
        min_under_cards: 10,
        under_pred: Some(is_hybrid_card),
        ..SpiritEvolution::EMPTY
    }],
    traits: &[crate::TypeTrait::SHAMAN],
    // (Rule) Trait: Has [Hybrid] Form — treated as having the [Hybrid] trait (base_traits).
    rule_traits: &["ハイブリッド体"],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "Susanoomon" too.
    also_named: &["スサノオモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] Delete 1 of your opponent's 10000 DP or lower Digimon. For each color in this Digimon's digivolution cards, add 2000 to this DP deletion effect's maximum.",
                "【進化時】【アタック時】DP10000以下の相手のデジモン1体を消滅させる。このデジモンの進化元の色1色ごとに、このDP消滅効果の上限+2000。",
                "【進化時】【攻擊時】消滅對方1隻DP值10000以下數碼寶貝。此數碼寶貝的進化元每有1種顏色，此DP消滅效果的上限+2000。",
                "【进化时】【攻击时】消灭对方1只DP不高于10000的数码宝贝。此数码宝贝的进化源中每有1种颜色，此DP消灭效果的上限+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By placing up to 5 Tamer cards from this Digimon's digivolution cards as your bottom security cards, for each one, trash your opponent's top security card.",
                "【アタック時】このデジモンの進化元から、テイマーカード5枚までをセキュリティの下に置くことで、置いた1枚ごとに、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】從此數碼寶貝的進化元中，將至多5張馴獸師卡放置在安全區下面，每放置1張，從對方安全區最上面廢除1張卡片。",
                "【攻击时】可从此数码宝贝的进化源中，将最多5张驯兽师卡牌置于安防区的最下方，每放置1张，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_attacking(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_SECURITY,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KOJI: CardDef = CardDef {
        number: "T-KOJI",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID_R: CardDef = CardDef {
        number: "T-HR",
        name: "HybridRmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static HYBRID_B: CardDef = CardDef {
        number: "T-HB",
        name: "HybridBmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon: 10000 DP (deletable at base cap) and 12000 DP (deletable only with +colour cap).
    static OPP_10K: CardDef = CardDef {
        number: "T-O10",
        name: "Opp10mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static OPP_12K: CardDef = CardDef {
        number: "T-O12",
        name: "Opp12mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_alias_and_rule_trait() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(5)));
        assert!(crate::test_name_is(&CARD, "スサノオモン"));
        assert!(crate::test_name_is(&CARD, "スサノオモンACE"));
        // (Rule) Has [Hybrid] Form → base_traits yields "Hybrid".
        assert!(
            test_base_traits(&CARD).any(|t| t == "ハイブリッド体"),
            "treated as [Hybrid]"
        );
        // The spirit line is the TWO-name OR (Takuya OR Koji), ≥10 [Hybrid] under, cost 6.
        let se = CARD.digivolve_onto_tamer.first().expect("spirit");
        assert_eq!(se.names, &["神原拓也", "源輝二"]);
        assert_eq!(se.min_under_cards, 10);
        assert!(matches!(se.cost, SpiritCost::Memory(6)));
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: a legal Lv.6 source blast-digivolves into the ACE
    // for free, during an opponent's attack.
    #[test]
    fn blast_digivolve_into_self() {
        static LV6: CardDef = CardDef {
            number: "T-L6",
            name: "Source6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV6, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L6"], false)); // a Lv.6 blast source
        g.players[0].hand = vec!["BT18-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The [When Digivolving] combined delete, fired by the blast itself: target iid 10.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-102"),
            "blast-digivolved into the ACE"
        );
    }

    // N2 spirit: digivolve onto a [Koji Minamoto] with ≥10 [Hybrid] under it (cost 6), then the
    // combined [When Digivolving] deletes an opponent Digimon within the colour-boosted DP cap.
    #[test]
    fn n2_spirit_onto_koji_with_10_hybrid_then_delete() {
        let reg = Registry::new(vec![
            &CARD, &TAKUYA, &KOJI, &HYBRID_R, &HYBRID_B, &FILL, &OPP_10K, &OPP_12K,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 12;
        g.memory = 10;
        g.next_iid = 50;
        // A [Koji Minamoto] Tamer with 10 [Hybrid] cards under it (5 red + 5 blue = 2 colours → cap
        // 10000 + 2*2000 = 14000). Top is the Tamer.
        g.players[0].battle.push(inst(
            1,
            &[
                "T-HR", "T-HR", "T-HR", "T-HR", "T-HR", "T-HB", "T-HB", "T-HB", "T-HB", "T-HB",
                "T-KOJI",
            ],
            false,
        ));
        g.players[0].hand = vec!["BT18-102".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // A 12000-DP opponent Digimon (deletable only because the 2-colour cap raises it to 14000).
        g.players[1].battle.push(inst(20, &["T-O12"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-102"),
            "Susanoomon spirit-evolved onto Koji (≥10 [Hybrid] under)"
        );
        // The 12000-DP opponent was deleted (within the 14000 colour-boosted cap).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "12000-DP opponent deleted (2-colour cap = 14000)"
        );
    }

    // Without 10 [Hybrid] under, the spirit line is illegal (the digivolve is a no-op).
    #[test]
    fn n2_spirit_blocked_without_10_hybrid() {
        let reg = Registry::new(vec![&CARD, &KOJI, &HYBRID_R, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 12;
        g.memory = 10;
        g.next_iid = 50;
        // Only 9 [Hybrid] under → below the ≥10 gate.
        g.players[0].battle.push(inst(
            1,
            &[
                "T-HR", "T-HR", "T-HR", "T-HR", "T-HR", "T-HR", "T-HR", "T-HR", "T-HR", "T-KOJI",
            ],
            false,
        ));
        g.players[0].hand = vec!["BT18-102".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-KOJI"),
            "the spirit line is illegal with only 9 [Hybrid] under (≥10 required)"
        );
    }

    // N3 [When Attacking]: place up to 5 Tamer under-cards as bottom security, trashing opponent's top
    // security once per placed card.
    #[test]
    fn n3_places_tamers_as_security_and_trashes_opp_top() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &KOJI, &FILL, &OPP_10K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 12;
        g.memory = 6;
        g.next_iid = 50;
        // Susanoomon on the field carrying TWO Tamer under-cards (Takuya + Koji) under it.
        let mut susa = inst(1, &["T-TK", "T-KOJI", "BT18-102"], false);
        susa.entered_turn = 0;
        g.players[0].battle.push(susa);
        g.players[0].security = vec!["T-FILL".into()];
        // Opponent: a Digimon to attack + a 2-card security stack to be trashed.
        g.players[1].battle.push(inst(20, &["T-O10"], true));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The [When Digivolving]/[When Attacking] delete (combined box on attack) — delete the
                // 10000-DP opponent if offered.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::OrderCards {
                    selected,
                    constraints,
                    ..
                } => {
                    assert_eq!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack(),
                        vec!["T-TK", "T-KOJI", "BT18-102"]
                    );
                    assert_eq!(e.game().players[0].security.len(), 1);
                    assert_eq!(e.game().players[1].security.len(), opp_sec_before);
                    e.answer_choice(Answer::Indices(
                        constraints.complete_order(&selected, &selected).unwrap(),
                    ))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Two Tamers placed as the controller's bottom security (security grew by 2 from those).
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-TK")
                && c.players[0].security.iter().any(|s| s.card == "T-KOJI"),
            "both Tamer under-cards placed as bottom security"
        );
        // The opponent's top security trashed once per placed card (2 placed → 2 trashed).
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before - 2,
            "opponent's top security trashed once per placed Tamer (2)"
        );
    }
    #[test]
    fn ordered_tamer_placements_preserve_duplicates_and_failed_costs() {
        static HOST: CardDef = CardDef {
            number: "T-ORDER-HOST",
            name: "OrderHost",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(7),
            dp: CardNumber::new(16000),
            play_cost: CardNumber::new(9),
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &PLACE_SECURITY,
                },
            )],
            ..CardDef::EMPTY
        };
        for locked in [false, true] {
            let reg = Registry::new(vec![&HOST, &TAKUYA, &KOJI, &FILL]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.no_effect_security_adds_for = locked.then_some(0);
            g.players[0].battle.push(inst(
                1,
                &[
                    TAKUYA.number,
                    FILL.number,
                    TAKUYA.number,
                    KOJI.number,
                    HOST.number,
                ],
                false,
            ));
            g.players[0].security = vec![FILL.number.into()];
            g.players[1].security = vec![FILL.number.into(); 3];
            g.ensure_card_ids();
            let original = g.players[0].battle[0].stack().to_vec();
            let mut e = Engine::new(g, &reg);
            if locked {
                assert!(
                    !crate::legal_actions(e.committed(), &reg)
                        .expect("board query settles")
                        .iter()
                        .any(|action| matches!(action, Action::ActivateMain { iid: 1 }))
                );
            } else {
                assert_eq!(
                    e.act(Action::ActivateMain { iid: 1 }),
                    StepResult::AwaitDecision
                );
                assert_eq!(e.game().players[0].battle[0].stack(), original);
                assert_eq!(e.game().players[0].security.len(), 1);
                assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1, 2]);
                let snapshot = serde_json::to_vec(&e.snapshot()).unwrap();
                let mut restored =
                    Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &reg);
                assert_eq!(
                    restored.answer_choice(Answer::Indices(vec![2, 0, 1])),
                    StepResult::Idle
                );
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![2, 0, 1])),
                    StepResult::Idle
                );
                assert_eq!(
                    serde_json::to_value(e.committed()).unwrap(),
                    serde_json::to_value(restored.committed()).unwrap()
                );
            }
            if locked {
                assert_eq!(e.game().players[0].battle[0].stack(), original);
                assert_eq!(e.game().players[0].security.len(), 1);
                assert_eq!(e.game().players[1].security.len(), 3);
            } else {
                assert_eq!(
                    e.game().players[0].battle[0].stack(),
                    vec![FILL.number.to_string(), HOST.number.to_string()]
                );
                let cards: Vec<_> = e.game().players[0]
                    .security
                    .iter()
                    .map(|c| c.card.as_str())
                    .collect();
                assert_eq!(
                    cards,
                    vec![TAKUYA.number, TAKUYA.number, KOJI.number, FILL.number]
                );
                assert!(e.game().players[1].security.is_empty());
            }
        }
    }
}
