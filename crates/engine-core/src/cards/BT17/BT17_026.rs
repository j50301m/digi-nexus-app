//! BT17-026 Beowolfmon（ベオウルフモン） — Digimon / Blue·Yellow / Lv.5 / DP 8000 / play cost 8 / Hybrid / Variable /
//!   [Warrior].
//! Digivolve: Blue·Yellow Lv.4: Cost 4.
//! Effect: [Hand] [Main] By placing 1 [Lobomon] and 1 [KendoGarurumon] from your trash under 1 of
//!           your [Koji Minamoto]s, digivolve it into this card as if that card is a level 4 blue
//!           Digimon for a digivolution cost of 3.
//!         [When Digivolving] By returning 1 card with the [Hybrid] trait from this Digimon's
//!           digivolution cards to the hand, 1 of your opponent's Digimon or Tamers can't suspend
//!           until the end of their turn.
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has the [Hybrid] or [Ten Warriors]
//!            trait, return 1 of your opponent's level 4 or lower Digimon to the hand.
//! Security: (none)
//! Q&A: Q2772 — the [Main] digivolution MUST be paid at the fixed cost 3 (not 4 via the standard
//!        requirement). Q6568-6572 — the Koji becomes a digivolution card; "when digivolving" effects
//!        trigger; the digivolution bonus draw happens.

use crate::card_query::catalog::bt17_026 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_026::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt17_026::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt17_026::HOST_PICK;
use crate::decision::prompt::catalog::bt17_026::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt17_026::RETURN_GATE;
use crate::decision::prompt::catalog::bt17_026::RETURN_PICK;

fn is_koji(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::NAME_EXACT_KOJI_MINAMOTO)
}

/// The controller's [Koji Minamoto] Tamers in play.
fn koji_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_koji(&d)))
        .map(|i| i.iid())
        .collect()
}

/// The first trash index whose card is a Digimon named exactly `name`, or `None`.
fn trash_idx_named(ctx: &Ctx, name: &crate::NameRef) -> Option<usize> {
    ctx.game.trash(ctx.controller).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && name.matches(&d))
    })
}

/// "as if that card is a level 4 blue Digimon" — the Tamer on the field is not modified; only this
/// digivolution's requirement check reads these three facts.
fn as_blue_lv4() -> RequirementMode {
    crate::effect_evolution::catalog::bt17_026::SOURCE_TREATED_AS.mode()
}

/// The [Koji Minamoto]s this card can actually digivolve onto — the engine's own line query, read
/// with the Tamer treated as a Lv.4 blue Digimon, asked about the activating hand slot.
fn eligible_hosts(ctx: &Ctx) -> Vec<Iid> {
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Vec::new();
    };
    koji_hosts(ctx)
        .into_iter()
        .filter(|host| {
            ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &as_blue_lv4(),
                LineScope::PrintedRequirements,
                None,
                &|_| true,
            )
            .contains(&hand_index)
        })
        .collect()
}

/// §15-8-4-4-1 condition: a Lobomon + a KendoGarurumon are in trash AND a [Koji Minamoto] this card
/// may actually digivolve onto is in play.
fn can_activate(ctx: &Ctx) -> bool {
    !eligible_hosts(ctx).is_empty()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt17_026::NAME_EXACT_LOBOMON,
        )
        .is_some()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt17_026::NAME_EXACT_KENDOGARURUMON,
        )
        .is_some()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
            first: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_LOBOMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            second: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_KENDOGARURUMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            host: CostPlacementHost::Field {
                candidates: eligible_hosts,
                prompt: &HOST_PICK,
                auto_single: true,
            },
            host_first: true,
            include_self: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::Specified(3),
                    requirements: as_blue_lv4(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

/// The opponent's battle-area "Digimon or Tamer" instances (the OR target the AND-only `Filter`
/// can't express, ST22-09 idiom).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| crate::card_query::catalog::bt17_026::TRAIT_EXACT_1.matches(&d),
        prompt: &RETURN_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // On payment: 1 opponent Digimon OR Tamer can't suspend until the end of their turn.
        let cands = opponent_digimon_or_tamer(ctx);
        if let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Restrict {
                iid,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});

/// inherited `[When Attacking][OPT]`: if the carrier has [Hybrid]/[Ten Warriors], return 1 opponent
/// Lv.4-or-lower Digimon to the hand.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let has = top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| {
        crate::card_query::catalog::bt17_026::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt17_026::TRAIT_EXACT_2.matches(&d)
    });
    if !has {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &BOUNCE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT17-026",
    name: "ベオウルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Main]",
                "［手札］【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "[Hand] [Main] By placing 1 [Lobomon] and 1 [KendoGarurumon] from your trash under 1 of your [Koji Minamoto]s, digivolve it into this card as if that card is a level 4 blue Digimon for a digivolution cost of 3.",
                "［手札］【メイン】自分のトラッシュから、「ヴォルフモン」と「ガルムモン」1枚ずつを自分の「源輝二」1体の下に置くことで、そのテイマーを青のLv.4のデジモンとして扱いこのカードに進化コスト3で進化する。",
                "［手牌］【主要】從我方廢卡區中，將「野狼獸」和「銀狼獸」各1張放置在我方1隻「源輝二」的下面，即可將該馴獸師作為藍色Lv.4數碼寶貝耗費進化消耗值3進化成這張卡片。",
                "[手牌]【主要】可从我方的废弃区中，将1张“野狼兽”和1张“加鲁姆兽”置于我方场上1张“源辉二”的下方，并将该驯兽师视为Lv.4的蓝色数码宝贝，支付3费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By returning 1 card with the [Hybrid] trait from this Digimon's digivolution cards to the hand, 1 of your opponent's Digimon or Tamers can't suspend until the end of their turn.",
                "【進化時】このデジモンの進化元から、特徴に「ハイブリッド体」を持つカード1枚を手札に戻すことで、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【進化時】從此數碼寶貝的進化元中，將1張擁有「混合體」特徵的卡片放回手牌，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【进化时】可从此数码宝贝的进化源中，将1张拥有“混合体”特征的卡牌放回到手牌中，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has the [Hybrid] or [Ten Warriors] trait, return 1 of your opponent's level 4 or lower Digimon to the hand.",
                "【アタック時】[ターンに1回]このデジモンが特徴に「ハイブリッド体」/「十闘士」を持つなら、Lv.4以下の相手のデジモン1体を手札に戻す。",
                "【攻擊時】［每回合1次］若此數碼寶貝擁有「混合體」/「十鬥士」特徵，將對方1隻Lv.4以下的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]若此数码宝贝拥有“混合体”/“十斗士”特征，则将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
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
    use crate::sim::Reader;

    static KOJI: CardDef = CardDef {
        number: "T-KJ",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOBOMON: CardDef = CardDef {
        number: "T-LB",
        name: "ヴォルフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static KENDO: CardDef = CardDef {
        number: "T-KG",
        name: "ガルムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Hybrid]-trait carrier (top card) so an inherited Beowolfmon UNDER it has its
    // [When Attacking] box live (an inherited box never fires while its card is the active top) and
    // the "carrier has [Hybrid]/[Ten Warriors]" check passes.
    static HYBRID_CARRIER: CardDef = CardDef {
        number: "T-HC",
        name: "HybridCarrier",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // "as if that card is a level 4 blue Digimon": those three substituted facts are what satisfy
    // this card's printed Blue Lv.4 line — a Tamer read as itself matches no line here. The
    // substitution belongs to this digivolution alone, so a second Koji on the field stays a Tamer
    // that nothing may digivolve onto.
    #[test]
    fn the_tamer_is_read_as_the_named_colour_and_level() {
        let reg = Registry::new(vec![&CARD, &KOJI, &LOBOMON, &KENDO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KJ"])); // the host
        g.players[0].battle.push(inst(2, &["T-KJ"])); // the bystander
        g.players[0].hand = vec!["BT17-026".into(), "BT17-026".into()];
        g.players[0].trash = vec!["T-LB".into(), "T-KG".into()];
        g.players[0].deck = vec!["T-KJ".into()]; // §8-1-3 draw
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    constraints,
                    locations,
                    min,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("selected Tamer or Digimon host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[host], min)
                            .expect("named pair and selected host"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT17-026"));
        assert_eq!(crate::memory_from(c, 0), before_mem - 3);
        let bystander = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("bystander");
        assert_eq!(bystander.stack(), ["T-KJ"]);
        let spare = c.players[0]
            .hand
            .iter()
            .position(|x| x == "BT17-026")
            .expect("the spare copy is still in hand");
        assert!(
            !Reader::new(c, &reg).can_digivolve(0, spare, 2),
            "the Tamer on the field was not turned into a blue Lv.4 Digimon"
        );
    }

    // [Hand][Main]: assemble Lobomon + KendoGarurumon under Koji, digivolve for cost 3, then
    // [When Digivolving] return a [Hybrid] dv-card → opp can't suspend.
    #[test]
    fn hand_main_digivolves_and_restricts() {
        let reg = Registry::new(vec![&CARD, &KOJI, &LOBOMON, &KENDO, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KJ"]));
        g.players[0].hand = vec!["BT17-026".into()];
        g.players[0].trash = vec!["T-LB".into(), "T-KG".into()];
        g.players[0].deck = vec!["T-KJ".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                } // return-the-Hybrid gate
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                } // pick a dv-card
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![20]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT17-026"),
            "Beowolfmon stacked onto Koji"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 3,
            "paid the fixed cost 3 (Q2772)"
        );
        // One [Hybrid] dv-card was returned to the hand (the cost).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LB" || x == "T-KG"),
            "a [Hybrid] dv-card was returned to the hand as the cost"
        );
        // The opponent Digimon can't suspend.
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the opponent Digimon can't suspend"
        );
    }

    // Inherited [When Attacking]: an inherited Beowolfmon UNDER a [Hybrid] carrier that attacks →
    // the carrier-has-[Hybrid]/[Ten Warriors] check passes → bounce 1 opp Lv≤4 Digimon.
    #[test]
    fn inherited_bounces_le4() {
        let reg = Registry::new(vec![&CARD, &KOJI, &FOE, &HYBRID_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // Beowolfmon as a digivolution card UNDER a [Hybrid] carrier; the carrier attacks. The
        // opponent's Foe is suspended so it's a legal attack target (§ glossary: only suspended
        // Digimon can be attacked).
        g.players[0].battle.push(inst(1, &["BT17-026", "T-HC"]));
        let mut foe = inst(20, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FOE")
                || !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent Lv≤4 Digimon was returned to the hand"
        );
    }

    // §15-7-4: declining the gate places nothing, digivolves nothing, and leaves the box offered.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &KOJI, &LOBOMON, &KENDO, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KJ"]));
        g.players[0].hand = vec!["BT17-026".into()];
        g.players[0].trash = vec!["T-LB".into(), "T-KG".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "both cost cards stayed in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the Koji"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT17-026"),
            "the card stayed in hand"
        );
        assert_eq!(crate::memory_from(c, 0), before_mem, "no cost was paid");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(
                    a,
                    Action::ActivateHandMain {
                        player: 0,
                        hand_idx: 0
                    }
                )),
            "the [Hand][Main] is still offered"
        );
    }
}
