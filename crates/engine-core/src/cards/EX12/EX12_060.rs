//! EX12-060 Chaosdramon.
//! digimon; black, purple, red; play cost 15; level 7; DP 15000.
//! Traits: Machine, ME.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! black/purple/red Lv.6: Cost 5.
//! Effect:
//! [Special Digivolution Condition] [DNA Digivolve] Red/black Lv.6 + purple/yellow Lv.6: Cost 0
//! ＜Piercing＞ ＜Security A. +1＞ ＜Fragment ≪2≫＞ ＜Engage＞ (At the end of your turn, this Digimon may attack.)[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 2＞ all of your opponent's Digimon. Then, by placing 2 level 5 or lower [Machine], [Cyborg] or [ME] trait cards from your hand or trash as this Digimon's bottom digivolution cards, delete 2 of your opponent's Digimon with as high or lower a play cost as the number of this Digimon's digivolution cards.
//! [Special Play Condition] Assembly -8: 6 Lv.6 or lower [Machine]/[Cyborg]/[ME] trait cards w/different names
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_060::DELETE_PICK;
use crate::decision::prompt::catalog::ex12_060::PLACE_GATE;
use crate::decision::prompt::catalog::ex12_060::PLACE_PICK;

/// A lv≤5 card with the [Machine], [Cyborg] or [ME] trait (the by-place cost pool).
fn machine_cyborg_me_le5(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::ex12_060::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_060::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex12_060::TRAIT_EXACT_3.matches(&d))
}

/// The Assembly material: a lv≤6 card with the [Machine], [Cyborg] or [ME] trait.
fn machine_cyborg_me_le6(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 6)
        && (crate::card_query::catalog::ex12_060::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_060::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex12_060::TRAIT_EXACT_3.matches(&d))
}

/// The union main box: mass ＜De-Digivolve 2＞, then by-place-2 → delete 2 cost-capped.
static MAIN_BOX_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return Ok(vec![]);
        }
        // "＜De-Digivolve 2＞ ALL of your opponent's Digimon" — no pick, one op per opponent Digimon.
        let ops = Simultaneous::DeDigivolve {
            targets: ctx.all_digimons(Filter::opponent_digimon()),
            max: 2,
        }
        .into_ops();

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
            accept: machine_cyborg_me_le5,
            count: CostCardCount::Exact(2),
            pick: CostMixedCardPick::Together(&PLACE_PICK),
            host: CostPlacementHost::This,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            // "with as high or lower a play cost as the number of this Digimon's digivolution cards" —
            // counted on the stack the placements left.
            let threshold = i32::try_from(digivolution_card_count(ctx.game, me)).unwrap_or(0);
            let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(threshold));
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let n = cands.len().min(2) as u8;
            Ok(ops_or_nothing(
                Simultaneous::Delete {
                    targets: ctx.pick_from_iids_prompt(cands, n, n, &DELETE_PICK)?,
                }
                .into_ops(),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-060",
    name: "カオスドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // "[DNA] Red/black Lv.6 + purple/yellow Lv.6: Cost 0" — one line per colour combination.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 8,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: machine_cyborg_me_le6,
            count: 6,
        }]),
        distinct_names: true,
    }),
    properties: &[
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::Fragment { count: 2 },
        Property::Engage,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 2＞ all of your opponent's Digimon. Then, by placing 2 level 5 or lower [Machine], [Cyborg] or [ME] trait cards from your hand or trash as this Digimon's bottom digivolution cards, delete 2 of your opponent's Digimon with as high or lower a play cost as the number of this Digimon's digivolution cards.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のデジモン全てを≪退化2≫。その後、自分の手札/トラッシュから、特徴「マシーン型」/「サイボーグ型」/「ME」を持つLv.5以下のカード2枚をこのデジモンの進化元の下に置くことで、登場コストがこのデジモンの進化元枚数以下の相手のデジモン2体を消滅させる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］將對方全數數碼寶貝《退化2》。之後，從我方手牌/廢卡區中，將2張擁有「機械型」/「生化型」/「ME」特徵Lv.5以下的卡片放置在此數碼寶貝的進化元下面，消滅對方2隻登場消耗值少於等於此數碼寶貝進化元張數的數碼寶貝。",
                "【登场时】【进化时】【攻击时】[每回合1次]将对方所有的数码宝贝《退化2》。此后，可从我方的手牌/废弃区中，将2张拥有“机械型”/“改造型”/“ME”特征且等级不高于Lv.5的卡牌置于此数码宝贝的进化源最下方，并消灭对方2只登场费用不高于此数码宝贝进化源张数的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
                PassiveEffectRef::Property(3),
            ],
            id: "upper-passive",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ ＜Security A. +1＞ ＜Fragment ≪2≫＞ ＜Engage＞ (At the end of your turn, this Digimon may attack.)",
                "≪貫通≫≪Sアタック+1≫≪フラグメント《2》≫≪急襲≫（自分のターン終了時、このデジモンでアタックできる）",
                "《貫通》《S攻擊+1》《破碎《2》》《突襲》（我方回合結束時，可使用此數碼寶貝進行攻擊）",
                "《贯通》《安防攻击+1》《碎片<2>》《急袭》（当我方的回合结束时，可以用此数码宝贝进行攻击）",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::WhenPlayedDigivolvingOrAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &MAIN_BOX_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    static ME5: CardDef = CardDef {
        number: "T-ME560",
        name: "T-ME560",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID60",
        name: "T-MID60",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW60",
        name: "T-LOW60",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG60",
        name: "T-BIG60",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ME5, &MID, &LOW, &BIG])
    }

    #[test]
    fn main_box_mass_dedigivolves_places_and_deletes_cost_capped() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-060".into(), "T-ME560".into()];
        g.players[0].trash = vec!["T-ME560".into()];
        // TWO opponent Digimon — BOTH are ＜De-Digivolve 2＞d ("all"), no pick.
        g.players[1]
            .battle
            .push(inst(10, &["T-LOW60", "T-MID60", "T-MID60"]));
        g.players[1].battle.push(inst(11, &["T-LOW60", "T-MID60"]));
        // A BIG (cost 11) — above the post-place threshold (0 + 2 = 2)… cost ≤2 nothing matches?
        // The two de-digivolved LOWs have play cost 3 > 2 — so NO delete pick this run: assert
        // the threshold gating below via a second scenario. Here play 060 raw (play cost 15).
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        // The first opponent's peel amount is declared and both peels complete before the cost.
        assert_eq!(r, StepResult::AwaitDecision);
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(2));
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .all(|i| i.stack() == ["T-LOW60"])
        );
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])); // hand ME5 + trash ME5
        assert_eq!(
            r,
            StepResult::Idle,
            "a newly played non-Rush Engage carrier has no attack choice"
        );
        assert!(e.decision().is_none());
        assert_eq!(
            e.game().memory,
            -5,
            "the legal 10-memory fixture paid all 15"
        );

        let c = e.committed();
        let a = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        let b = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert_eq!(
            a.stack(),
            vec!["T-LOW60"],
            "mass ＜De-Digivolve 2＞ hit ALL opponents"
        );
        assert_eq!(b.stack(), vec!["T-LOW60"]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX12-060"))
            .unwrap();
        assert_eq!(me.stack().len(), 3, "both cost cards placed under");
    }

    #[test]
    fn delete_threshold_reads_post_place_dv_count() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-060".into(), "T-ME560".into(), "T-ME560".into()];
        // Digivolve 060 onto a BIG stack later — simpler: seed 060 already stacked with 2 under
        // cards, then drive [When Attacking] via a direct attack (union When half).
        g.players[0]
            .battle
            .push(inst(1, &["T-ME560", "T-ME560", "EX12-060"]));
        g.players[0].battle[0].entered_turn = 1; // not sickness-gated (entered last turn)
        g.players[0].hand = vec!["T-ME560".into(), "T-ME560".into()];
        // Opponent: a suspended attack target + two low-cost Digimon (cost 3/4 ≤ 2+2+2=… the
        // threshold = current dv count (2) + 2 placed = 4 → cost ≤4 deletes hit LOW(3)+MID(4)).
        let mut tgt = inst(10, &["T-BIG60"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        g.players[1].battle.push(inst(11, &["T-LOW60"]));
        g.players[1].battle.push(inst(12, &["T-MID60"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])); // both hand ME5s
        assert_eq!(r, StepResult::AwaitDecision, "the cost-≤4 delete pick");
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![11, 12]));
        // The attack then proceeds to battle (15000 vs 11000 → target deleted).
        while r == StepResult::AwaitDecision {
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(max))
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11)
                && !c.players[1].battle.iter().any(|i| i.iid == 12),
            "both cost-≤4 Digimon were deleted (threshold = 2 under + 2 placed = 4)"
        );
    }
}
