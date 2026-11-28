//! BT20-021 Jesmon GX ACE（ジエスモンGXACE） — Digimon / Red·Black / Lv.7 / DP 16000 / play 9 / Mega / Data /
//!   [Holy Warrior]/[X Antibody]/[Royal Knight].
//! Digivolve: Red/Black Lv.6: Cost 6.
//! Effect: [Special Digivolution Condition] [DNA Digivolve] Lv.6 w/[Jesmon] in name + Lv.6 w/[Gankoomon]
//!           in name: Cost 0
//!         {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!           the cost.)
//!         [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 [Royal Knight]
//!           trait card from your hand or trash as this Digimon's bottom digivolution card, delete 1 of
//!           your opponent's Digimon with as much or less DP as this Digimon.
//!         [When Attacking] [Once per Turn] This Digimon unsuspends. Then, for every 2 [Royal Knight]
//!           trait cards in this Digimon's digivolution cards, trash your opponent's top security card.
//!         [Special Rule] ＜Overflow (-5)＞
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q4310 — when ＜Blast Digivolve＞ is used at counter timing, it CANNOT digivolve via the DNA
//!   digivolution requirements (Blast uses the printed standard line only — handled: Blast reads the
//!   printed Red/Black Lv.6 lines, never `dna`). Q4311 — the two [When Attacking] effects trigger
//!   simultaneously; the player chooses their activation order.
//!
//! - digivolve: the printed "Red/Black Lv.6 cost 6" requirement is §4-24 OR → TWO single-colour lines
//!   (red Lv.6 cost 6 / black Lv.6 cost 6), NEVER one `&[Red, Black]` AND line. The DNA special is
//!   separate (`dna`).
//!
//! - effect[1..3] `[On Play]`/`[When Digivolving]`/`[When Attacking]` `[Once Per Turn]` (one shared
//!   body, §15-7 cost-then-benefit): the OPTIONAL "by placing 1 [Royal Knight] trait card from hand OR
//!   trash as this Digimon's BOTTOM digivolution card" cost (a labeled yes/no gate, payable only when a
//!   [Royal Knight] hand/trash card exists), then delete 1 opponent Digimon with EFFECTIVE DP ≤ this
//!   Digimon's effective DP.
//!
//! - properties: ＜Blast Digivolve＞ icon + ＜Overflow (-5)＞ (the `[Special Rule]` line is the Property).
//!
//! References: §16-26, §2-3-1-3, §2-3-1-4, §4-3-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_021::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_021::PLACE_GATE;
use crate::decision::prompt::catalog::bt20_021::PLACE_PICK;

/// A [Royal Knight]-trait card (the placement-cost candidate, in hand or trash).
fn royal_knight(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt20_021::TRAIT_EXACT_1.matches(&d)
}

/// `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26): a source must meet a PRINTED requirement line
/// (Q4310: NOT the DNA req — `blast_digivolve_sources` reads `def.printed_digivolve_requirements()`, the Red/Black Lv.6 lines).
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT20-021");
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

/// Shared `[On Play]`/`[When Digivolving]`/`[When Attacking]` body: place 1 [Royal Knight] from hand
/// OR trash as the bottom digivolution card (§15-7 optional cost), then delete 1 opponent Digimon with
/// DP ≤ this Digimon's DP.
static PLACE_ROYAL_KNIGHT_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: royal_knight,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        {
            // "delete 1 of your opponent's Digimon with as much or less DP as this Digimon" — this
            // Digimon's DP is read after the placement, which is a digivolution card it now carries.
            let my_dp = ctx.dp(&me);
            let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(my_dp),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
        }
    }),
});

/// `[When Attacking][Once per Turn]`: unsuspend this Digimon, then per 2 [Royal Knight] trait cards
/// among its digivolution cards, trash that many of the opponent's top security cards.
fn when_attacking_unsuspend_trash(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(unsuspend_then_trash(me))
}

fn unsuspend_then_trash(me: Iid) -> Outcome {
    Outcome::then_sequence(vec![Op::Unsuspend { iid: me.clone() }], move |ctx, _| {
        let rk_count = ctx.game.instance(&me).map_or(0, |inst| {
            inst.under_cards(ctx.registry)
                .filter(|(_, d)| royal_knight(*d))
                .count()
        });
        let trashes = (rk_count / 2) as u8;
        Ok(if trashes == 0 {
            Outcome::Nothing
        } else {
            Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: trashes,
            }])
        })
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT20-021",
    name: "ジエスモンGXACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        // Printed "Red/Black Lv.6 cost 6" = §4-24 OR → two single-colour lines (NOT one AND line).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolution] Lv.6 w/[Jesmon] in name + Lv.6 w/[Gankoomon] in name: Cost 0 — the
    // names ride the index-aligned `dna_card_reqs` pair (§2-3-1-3 contains,).
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Contains("ジエスモン")),
        Some(DnaCardReq::Contains("ガンクゥモン")),
    ]],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name.
    also_named: &["ジエスモンGX"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 [Royal Knight] trait card from your hand or trash as this Digimon's bottom digivolution card, delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【登場時】【進化時】【アタック時】[ターンに1回]自分の手札/トラッシュから、特徴に「ロイヤルナイツ」を持つカード1枚をこのデジモンの進化元の下に置くことで、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，將1張擁有「皇家騎士」特徵的卡片放置在此數碼寶貝的進化元下面，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】【攻击时】[每回合1次]可从我方的手牌/废弃区中，将1张拥有“皇家骑士”特征的卡牌置于此数码宝贝的进化源最下方，并消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once per Turn] This Digimon unsuspends. Then, for every 2 [Royal Knight] trait cards in this Digimon's digivolution cards, trash your opponent's top security card.",
                "【アタック時】[ターンに1回]このデジモンをアクティブにする。その後、このデジモンの進化元の特徴に｢ロイヤルナイツ｣を持つカード2枚ごとに、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】［每回合1次］將此數碼寶貝置為活動狀態。之後，此數碼寶貝的進化元中每有2張擁有「皇家騎士」特徵的卡片，從對方安全區最上面廢除1張卡片。",
                "【攻击时】[每回合1次]将此数码宝贝转换为活跃状态。此后，此数码宝贝的进化源中每有2张拥有“皇家骑士”特征的卡牌，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &PLACE_ROYAL_KNIGHT_THEN_DELETE_STAGES,
        };
        &[
            Effect::hand(
                HandTiming::Counter,
                EffectProgram {
                    turn: TurnScope::Unmarked,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| hand_counter_blast(ctx),
                },
            ),
            BOX_0.at(When::OnPlay),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| when_attacking_unsuspend_trash(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 [Royal Knight] source meeting a printed line (red Lv.6) — the Blast Digivolve source.
    static SRC6: CardDef = CardDef {
        number: "T-S6",
        name: "ガンクゥモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    // A [Royal Knight] card to place (in hand/trash) as the bottom digivolution card.
    static RK_CARD: CardDef = CardDef {
        number: "T-RK",
        name: "Sleipmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "OppSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(17000),
        play_cost: CardNumber::new(17),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_alias_lines_and_dna() {
        assert!(crate::test_name_is(&CARD, "ジエスモンGX"), "§2-3-1-4 alias");
        assert!(CARD.properties.contains(&Property::Overflow(5)));
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        ); // HYPHEN canonical
        // Printed "Red/Black Lv.6" = §4-24 OR → all single-colour lines (NOT one AND line).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        for c in [Color::Red, Color::Black] {
            assert!(
                CARD.digivolve
                    .iter()
                    .any(|r| r.colors == [c] && r.level == Some(6) && r.cost == 6)
            );
        }
        // DNA req: Lv.6 + Lv.6 with the [Jesmon]/[Gankoomon] contains-names.
        assert_eq!(CARD.dna.len(), 1);
        assert_eq!(CARD.dna[0].left.level, Some(6));
        assert_eq!(CARD.dna[0].right.level, Some(6));
        assert_eq!(
            CARD.dna_card_reqs,
            &[[
                Some(DnaCardReq::Contains("ジエスモン")),
                Some(DnaCardReq::Contains("ガンクゥモン")),
            ]]
        );
    }

    // Regression: the DNA line requires the NAMES "w/[Jesmon] in name" + "w/[Gankoomon]
    // in name" — two wrong-named Lv.6s (the old bare Lv.6+Lv.6 approximation's accepted shape)
    // are rejected, and a [Jesmon (X Antibody)] + [Gankoomon] pair fuses in EITHER §8-2-2 order.
    // Revert `dna_card_reqs` to `&[]` → the wrong-named pair fuses → this fails.
    #[test]
    fn dna_requires_jesmon_and_gankoomon_names() {
        static NONAME_A: CardDef = CardDef {
            number: "T-NA",
            name: "Anon6amon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static NONAME_B: CardDef = CardDef {
            number: "T-NB",
            name: "Anon6bmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static JESMON_X: CardDef = CardDef {
            number: "T-JX",
            name: "ジエスモンX抗体",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NONAME_A, &NONAME_B, &JESMON_X, &SRC6]);
        // Negative: bare Lv.6 + Lv.6 without the names is rejected.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-NA"]));
        g.players[0].battle.push(inst(2, &["T-NB"]));
        g.players[0].hand = vec!["BT20-021".into()];
        g.players[0].deck = vec!["T-NA".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT20-021".to_string()),
            "a wrong-named Lv.6+Lv.6 pair no longer satisfies the named line (r={r:?})"
        );
        // Positive + §8-2-2 either-order: [Gankoomon] (SRC6) listed FIRST, [Jesmon (X Antibody)]
        // (a §2-3-1-3 contains match for "w/[Jesmon] in name") second.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 8;
        g2.memory = 5;
        g2.next_iid = 50;
        g2.players[0].battle.push(inst(1, &["T-S6"])); // Gankoomon
        g2.players[0].battle.push(inst(2, &["T-JX"])); // Jesmon (X Antibody)
        g2.players[0].hand = vec!["BT20-021".into()];
        g2.players[0].deck = vec!["T-NA".into(); 3];
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r2 = match e2.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e2.answer_choice(Answer::Bool(false))
                } // decline the place-cost
                _ => e2.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e2.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-021")),
            "[Gankoomon]+[Jesmon (X Antibody)] fuses in the swapped §8-2-2 order"
        );
    }

    // box0 {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks the player, Jesmon GX ACE
    // blast-digivolves out of hand onto a matching printed-line source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S6"]));
        g.players[0].hand = vec!["BT20-021".into()];
        g.players[0].security = vec!["T-S6".into()]; // 1 check → 1 counter window
        g.players[1].battle.push(inst(20, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT20-021"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [On Play]: place a [Royal Knight] from hand as the BOTTOM digivolution card, then delete an
    // opponent Digimon with DP ≤ this Digimon's DP (16000). The 17000 foe is NOT a candidate.
    #[test]
    fn on_play_places_royal_knight_then_deletes_le_this_dp() {
        let reg = Registry::new(vec![&CARD, &RK_CARD, &OPP_SMALL, &OPP_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT20-021".into(), "T-RK".into()]; // the ACE + a [Royal Knight] cost
        g.players[1].battle.push(inst(10, &["T-OS"])); // DP 12000 ≤ 16000 → deletable
        g.players[1].battle.push(inst(11, &["T-OB"])); // DP 17000 > 16000 → survives
        let mut e = Engine::new(g, &reg);
        // Play the ACE from hand (idx 0) → [On Play].
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ), // pay the placement
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Royal Knight]
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤16000 foe offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT20-021"))
            .expect("Jesmon GX on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-RK"),
            "the [Royal Knight] was placed as the BOTTOM digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤16000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 17000 foe survives"
        );
    }

    // box2 [When Digivolving] (same body as box1 [On Play]): place a [Royal Knight] from hand as the
    // BOTTOM digivolution card, then delete an opponent Digimon with DP ≤ this Digimon's, via a real
    // digivolve.
    #[test]
    fn when_digivolving_places_royal_knight_then_deletes_le_this_dp() {
        let reg = Registry::new(vec![&CARD, &SRC6, &RK_CARD, &OPP_SMALL, &OPP_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S6"])); // the Lv.6 digivolve source
        g.players[0].hand = vec!["BT20-021".into(), "T-RK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OS"])); // DP 12000 ≤ 16000 → deletable
        g.players[1].battle.push(inst(11, &["T-OB"])); // DP 17000 > 16000 → survives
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤16000 foe offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-RK"),
            "the [Royal Knight] was placed as the BOTTOM digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤16000 foe deleted"
        );
    }

    // box3 [When Attacking] (same body as box1/box2): place a [Royal Knight] from hand, then delete an
    // opponent Digimon with DP ≤ this Digimon's, via a real attack.
    #[test]
    fn when_attacking_places_royal_knight_then_deletes_le_this_dp() {
        let reg = Registry::new(vec![&CARD, &RK_CARD, &OPP_SMALL, &OPP_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        let mut me = inst(1, &["BT20-021"]);
        me.entered_turn = 0; // not freshly played → may attack
        g.players[0].battle.push(me);
        g.players[0].hand = vec!["T-RK".into()];
        g.players[1].battle.push(inst(10, &["T-OS"])); // DP 12000 ≤ 16000 → deletable
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) {
                        10
                    } else {
                        options[0]
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let me2 = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me2.stack_bottom().map(String::as_str),
            Some("T-RK"),
            "the [Royal Knight] was placed as the BOTTOM digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤16000 foe deleted"
        );
    }

    // [When Attacking] (the 2nd box): unsuspend this Digimon, then per 2 [Royal Knight] dv cards trash
    // the opponent's top security. 4 [Royal Knight] under-cards → trash 2 security.
    #[test]
    fn when_attacking_unsuspends_and_trashes_per_two_royal_knight() {
        let reg = Registry::new(vec![&CARD, &RK_CARD, &SRC6, &OPP_SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        // Jesmon GX (the active top) over 4 [Royal Knight] digivolution cards → 4/2 = 2 security trashed.
        let mut me = inst(1, &["T-RK", "T-RK", "T-RK", "T-RK", "BT20-021"]);
        me.entered_turn = 1;
        // Starts UNSUSPENDED (a suspended Digimon can't declare an attack, §11-1). Declaring the attack
        // suspends it; the [When Attacking] effect unsuspends it again → unsuspended at the end.
        me.suspended = false;
        g.players[0].battle.push(me);
        // Attack a SUSPENDED opponent Digimon (a legal §11-3 target, DP 12000 < the 16000 attacker so the
        // attacker survives the battle) — attacking a Digimon performs NO player-security check, so the
        // only security removal is the [When Attacking] effect's trash, isolating "4 [Royal Knight] dv
        // cards → trash 2".
        let mut foe = inst(11, &["T-OS"]);
        foe.entered_turn = 1;
        foe.suspended = true;
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // Decline the place-Royal-Knight box (no hand/trash [Royal Knight] anyway); resolve the rest.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let me2 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(!me2.suspended, "[When Attacking] unsuspended this Digimon");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "4 [Royal Knight] dv cards → 2 security trashed (3 − 2 = 1 left)"
        );
    }

    // Engine contract for an already-running continuation, not pending activation eligibility.
    #[test]
    fn absent_host_after_failed_unsuspend_has_no_sources_to_count() {
        static DRIVER: CardDef = CardDef {
            number: "T-DRIVER",
            name: "Driver",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| Ok(unsuspend_then_trash(ctx.game.test_reference(999))),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&DRIVER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-DRIVER"]));
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert_eq!(e.committed().players[1].security.len(), 3);
        assert!(e.committed().players[1].trash.is_empty());
    }
}
