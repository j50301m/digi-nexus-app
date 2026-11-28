//! EX12-059 Machinedramon ACE（ムゲンドラモンACE） — Digimon / Black·Purple / Lv.6 / DP 12000 / play 7 / Mega /
//!   Virus / [Machine]/[ME].
//! Digivolve (standard): Black·Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Cyborg]/[ME] trait: Cost 3
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without
//!     paying the cost.)
//!   ＜Reboot＞ ＜Fragment ≪2≫＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 3＞ 1 of your
//!     opponent's Digimon. Then, by placing 2 level 5 or lower [Machine], [Cyborg] or [ME] trait
//!     cards from your hand or trash as this Digimon's bottom digivolution cards, your opponent's
//!     effects can't trash any of your Digimon's stacked cards until their turn ends.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area
//!   other than those, lose 4 memory.)
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q6858 — the "by placing 2" cost is ALL-OR-NOTHING (placing 1 never unlocks the protection);
//!   Q6859 — the protection blocks BOTH top-trashing (＜De-Digivolve＞) and bottom-trashing (trash
//!   digivolution cards) by opponent effects.
//!
//! References: Q4563, §15-7, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_059::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex12_059::PLACE_GATE;
use crate::decision::prompt::catalog::ex12_059::PLACE_PICK;

/// A lv≤5 card with the [Machine], [Cyborg] or [ME] trait (any card type — "cards").
fn machine_cyborg_me_le5(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::ex12_059::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_059::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex12_059::TRAIT_EXACT_3.matches(&d))
}

/// `{Hand}[Counter]` ＜Blast Digivolve＞: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX12-059");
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

/// The union main box: ＜De-Digivolve 3＞, then the by-place-2 → stack-trash protection.
static MAIN_BOX_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return Ok(vec![]);
        }
        let mut ops = Vec::new();
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
        {
            ops.push(Op::DeDigivolve {
                iid: target,
                max: 3,
            });
        }
        // "by placing 2 … from your hand or trash" — the shared mixed-zone all-or-nothing cost pick
        // (Q6858: exactly 2 or nothing; <2 candidates ⇒ the whole step is silently skipped).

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
            // The protection: ALL your Digimon (incl. later entrants), until their turn ends.
            Ok(Outcome::Sequence(vec![Op::AddTimedAura {
                suspended: None,
                recipient: None,
                controller: ctx.controller,
                dp: 0,
                keyword: None,
                requires_keyword: None,
                attack_unsuspended_scope: None,
                restriction: None,
                immunity: Some(Immunity::DigivolutionTrashByEffects),
                max_digivolution_cards: None,
                min_level: None,
                max_level: None,
                required_trait: None,
                effect: None,
                side: AuraSide::Own,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-059",
    name: "ムゲンドラモンACE",
    also_named: &["ムゲンドラモン"],
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["サイボーグ型"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ME"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::BlastDigivolve,
        Property::Reboot,
        Property::Fragment { count: 2 },
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わず進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, by placing 2 level 5 or lower [Machine], [Cyborg] or [ME] trait cards from your hand or trash as this Digimon's bottom digivolution cards, your opponent's effects can't trash any of your Digimon's stacked cards until their turn ends.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のデジモン1体を≪退化3≫。その後、自分の手札/トラッシュから、特徴「マシーン型」/「サイボーグ型」/「ME」を持つLv.5以下のカード2枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、自分のデジモン全てに重ねられているカードは相手の効果で破棄されない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化3》。之後，從我方手牌/廢卡區中，將2張擁有「機械型」/「生化型」/「ME」特徵Lv.5以下的卡片放置在此數碼寶貝的進化元下面，在對方回合結束前，疊放在我方全數數碼寶貝的卡片不會因對方的效果被廢除。",
                "【登场时】【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝《退化3》。此后，可从我方的手牌/废弃区中，将2张拥有“机械型”/“改造型”/“ME”特征且等级不高于Lv.5的卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，我方所有数码宝贝中重叠的卡牌不会因对方效果而被丢弃。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(1), PassiveEffectRef::Property(2)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Reboot＞ ＜Fragment ≪2≫＞",
                "≪再起動≫≪フラグメント《2》≫",
                "《再起動》《破碎《2》》",
                "《重启》《碎片<2>》",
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
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &MAIN_BOX_STAGES,
            },
        ),
    ],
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
        number: "T-ME559",
        name: "T-ME559",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    static BIG_OPP: CardDef = CardDef {
        number: "T-BIG59",
        name: "T-BIG59",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID59",
        name: "T-MID59",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW59",
        name: "T-LOW59",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLAST5: CardDef = CardDef {
        number: "T-BLAST559",
        name: "T-BLAST559",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] ＜De-Digivolve 1＞s p0's iid 1 (an OPPONENT stack-trash effect).
    static OPP_DEDIGI: CardDef = CardDef {
        number: "T-OPPDD59",
        name: "T-OPPDD59",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::DeDigivolve {
                            iid: ctx.game.test_reference(1),
                            max: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &ME5,
            &BIG_OPP,
            &MID,
            &LOW,
            &OPP_DEDIGI,
            &BLAST5,
        ])
    }

    // Box coverage: the `{Hand}[Counter]` ＜Blast Digivolve＞ registration (effect[0]) —
    // while the opponent attacks, this card comes out of the hand onto a field source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = registry();
        let mut g = game();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.memory = -10; // p0-axis: memory sits on the TURN PLAYER p1's side (§16-16)
        g.players[0].battle.push(inst(1, &["T-BLAST559"])); // the blast source (Black Lv.5)
        g.players[0].hand = vec!["EX12-059".into()];
        let mut target = inst(4, &["T-LOW59"]);
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[1].battle.push(inst(10, &["T-BIG59"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(4),
            },
            // The blast source, then the ＜De-Digivolve＞ target the arriving [When Digivolving]
            // body asks for. The lone sourceless opponent is a legal target the effect
            // cannot peel, so the question IS asked (marked inert) instead of skipped.
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-059"),
            "blast-digivolved onto the source"
        );
        assert!(c.players[0].hand.is_empty(), "the card left the hand");
        assert_eq!(c.memory, -10, "＜Blast Digivolve＞ pays no cost");
        assert_eq!(
            c.players[1].battle[0].stack(),
            vec!["T-BIG59".to_string()],
            "and naming the unpeelable target took nothing off it"
        );
    }

    #[test]
    fn main_box_dedigivolves_places_two_mixed_and_protects() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-059".into(), "T-ME559".into()];
        g.players[0].trash = vec!["T-ME559".into()];
        // The opp stack: LOW(bottom) MID MID BIG(top) — ＜De-Digivolve 3＞ trashes BIG+MID+MID
        // (stops at the lv3 LOW).
        g.players[1]
            .battle
            .push(inst(10, &["T-LOW59", "T-MID59", "T-MID59", "T-BIG59"]));
        let mut e = Engine::new(g, &reg);
        // Play 059 (cost 7): De-Digivolve pick → gate yes → pick both ME5 copies (hand + trash).
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![10])); // De-Digivolve target
        assert_eq!(r, StepResult::AwaitDecision);
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(3)); // resolve the declared peel before any cost question
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.game().players[1].battle[0].stack(), vec!["T-LOW59"]);
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])); // both candidates (hand ME5 + trash ME5)
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-LOW59"],
            "＜De-Digivolve 3＞ stopped at the Lv.3 base"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX12-059"))
            .expect("059 on the field");
        assert_eq!(
            me.stack().len(),
            3,
            "both placed cards landed as digivolution cards"
        );
        assert_eq!(me.stack()[0], "T-ME559");
        assert_eq!(me.stack()[1], "T-ME559");
        assert!(
            c.timed_auras()
                .iter()
                .any(|a| a.immunity == Some(Immunity::DigivolutionTrashByEffects)),
            "the stack-trash protection aura is live"
        );
    }

    #[test]
    fn q6859_protection_blocks_opponent_stack_trash_until_their_turn_ends() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        // p0's protected Digimon (NOT the 059 itself — "any of your Digimon"): a stacked MID.
        g.players[0].battle.push(inst(1, &["T-LOW59", "T-MID59"]));
        g.players[1].battle.push(inst(10, &["T-OPPDD59"]));
        // The aura as 059's effect would have pushed it (own side, until their turn ends —
        // granted on p0's turn would be UntilNextTurn; here it's p1's turn = ThisTurn).
        g.timed_auras_mut().push(TimedAura {
            display_origin: None,
            recipient: None,
            suspended: None,
            dp_source: None,
            id: 0,
            controller: 0,
            dp: 0,
            play_cost: 0,
            digimon_only: false,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: Some(Immunity::DigivolutionTrashByEffects),
            max_play_cost: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            provenance: None,
            until: crate::DurationData::ThisTurn,
        });
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 10 }), StepResult::Idle);
        let c = e.committed();
        let prot = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            prot.stack().len(),
            2,
            "Q6859: the opponent's ＜De-Digivolve＞ could not trash the stacked card"
        );
    }

    #[test]
    fn by_place_is_all_or_nothing_with_one_candidate() {
        // Q6858: with only ONE qualifying card the by-cost is unpayable — no gate is offered,
        // no protection lands (the De-Digivolve half still resolves).
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-059".into(), "T-ME559".into()];
        g.players[1].battle.push(inst(10, &["T-LOW59", "T-MID59"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // De-Digivolve pick — then NO gate should follow
        assert_eq!(
            r,
            StepResult::Idle,
            "one candidate ⇒ the by-place step is skipped"
        );
        let c = e.committed();
        assert!(
            c.timed_auras().is_empty(),
            "no protection without paying the full 2-card cost"
        );
    }
}
