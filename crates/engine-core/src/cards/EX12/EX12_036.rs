//! EX12-036 Ryugumon（リュウグウモン） — Digimon / Blue·Yellow / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Mollusk]/[Sanmyojin]/[Tentei Hachibushu]/[Shambala]/[TB].
//! Digivolve (standard): Blue·Yellow Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Aquatic]/[Shambala] trait: Cost 3
//! [Effect]
//!   ＜Barrier＞ ＜Evade＞ ＜Decode (Lv.5 or lower w/[Aqua]/[Sea Animal] in any trait or w/[TB]
//!     trait)＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 level 6 or lower
//!     card with [Aqua] or [Sea Animal] in any of its traits or the [TB] trait from your hand as
//!     this Digimon's bottom digivolution card, 1 of your Digimon may unsuspend.
//!   [All Turns] [Once Per Turn] When any of your Digimon are played or digivolve, 1 of your
//!     opponent's Digimon can't activate [When Digivolving] effects or suspend until their turn
//!     ends.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited] / [Security] (none)
//!
//! References: Q6785, Q6786, Q6787, Q6788, Q6789, Q6790–Q6794, §15-14-1, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_036::PLACE_GATE;
use crate::decision::prompt::catalog::ex12_036::PLACE_PICK;
use crate::decision::prompt::catalog::ex12_036::RESTRICT_PICK;
use crate::decision::prompt::catalog::ex12_036::UNSUSPEND_PICK;

/// "[Aqua] or [Sea Animal] in any of its traits or the [TB] trait" — the shared 水棲 substring
/// family for the first two, exact for [TB].
fn aqua_sea_or_tb(d: LiveCard<'_>) -> bool {
    has_aqua_trait(&d, &crate::card_query::catalog::ex12_036::TRAIT_CONTAINS_1)
        || crate::card_query::catalog::ex12_036::TRAIT_EXACT_1.matches(&d)
}

static DEC: DecodeSpec = DecodeSpec {
    level: Some(5),
    level_or_lower: true,
    is: Some(aqua_sea_or_tb),
    ..DecodeSpec::EMPTY
};

/// box1 `[On Play][When Digivolving][When Attacking][OPT]`: by placing 1 Lv.≤6 matching card
/// from the hand as this Digimon's bottom digivolution card, 1 of your Digimon may unsuspend.
static BY_PLACE_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: |d| d.printed_level().matches(|l| l <= 6) && aqua_sea_or_tb(d),
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // The benefit's "may": an up-to-1 pick over the controller's Digimon (§15-7-5 — picking an
            // unsuspended one is a legal no-op transition).
            let own = ctx.all_digimons(Filter::your_digimon());
            for iid in ctx.pick_from_iids_prompt(own, 0, 1, &UNSUSPEND_PICK)? {
                ops.push(Op::Unsuspend { iid });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// box2 `[All Turns][OPT]`: when any of YOUR Digimon are played or digivolve (self included,
/// Q6786), 1 opponent Digimon gets BOTH restrictions until their turn ends (mandatory).
fn your_played_or_digivolved(ctx: &Ctx) -> RunResult {
    // The play half is a both-boards broadcast — scope "any of YOUR Digimon" via the event's
    // player (the digivolve half's sweep is already owner-side only).
    if matches!(ctx.event.clone(), Event::CardsPlayed { .. })
        && !ctx
            .event
            .digimon_plays()
            .any(|play| play.player == ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let Some(iid) = ctx
        .pick_from_iids_prompt(opps, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: dur.clone(),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-036",
    name: "リュウグウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::MOLLUSK,
        crate::TypeTrait::SANMYOJIN,
        crate::TypeTrait::TENTEI_HACHIBUSHU,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    rule_traits: &["水棲型"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Aquatic]/[Shambala] trait: Cost 3.
        DigivolveReq {
            traits: &["水棲型"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Barrier,
        Property::Evade,
        Property::Decode { spec: &DEC },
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
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 level 6 or lower card with [Aqua] or [Sea Animal] in any of its traits or the [TB] trait from your hand as this Digimon's bottom digivolution card, 1 of your Digimon may unsuspend.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分の手札から、Lv.6以下の、特徴に「水棲」を含むか特徴「TB」を持つカード1枚をこのデジモンの進化元の下に置くことで、自分のデジモン1体をアクティブにできる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中，將1張Lv.6以下、含有「水棲」特徵或擁有「TB」特徵的卡片放置在此數碼寶貝的進化元下面，我方1隻數碼寶貝可置為活動狀態。",
                "【登场时】【进化时】【攻击时】[每回合1次]可从我方的手牌中，将1张等级不高于Lv.6，且特征中包含“水栖”或拥有“TB”特征的卡牌置于此数码宝贝的进化源最下方，并可以将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon are played or digivolve, 1 of your opponent's Digimon can't activate [When Digivolving] effects or suspend until their turn ends.",
                "【お互いのターン】[ターン1回]自分のデジモンが登場/進化したとき、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、レストできない。",
                "【雙方回合】［每回合1次］我方數碼寶貝登場/進化時，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、無法休息。",
                "【双方的回合】[每回合1次]当我方的数码宝贝登场/进化时，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且无法转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &BY_PLACE_UNSUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| your_played_or_digivolved(ctx),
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
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    // A red Lv.5 [Aquatic] — the SDC trait-line source (no standard-line overlap).
    static AQ5: CardDef = CardDef {
        number: "T-AQ5",
        name: "T-AQ5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static TB6: CardDef = CardDef {
        number: "T-TB6",
        name: "T-TB6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL36",
        name: "T-SMALL36",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "T-RED3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The Q6790 probe: a Lv.4 whose [When Digivolving][When Attacking] box pays its controller
    // 3 memory — visible from the p0-axis when it (wrongly) fires.
    static TESTBOX: CardDef = CardDef {
        number: "T-TESTBOX",
        name: "T-TESTBOX",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] plays P0's hand card 0 by effect — fires p0's box2 on P1's turn.
    static CROSS_PLAYER: CardDef = CardDef {
        number: "T-XPLAY36",
        name: "T-XPLAY36",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: 0,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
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
            &AQ5,
            &TB6,
            &SMALL,
            &RED3,
            &TESTBOX,
            &CROSS_PLAYER,
        ])
    }

    // Digivolving fires BOTH boxes: box1 places the Lv.6 [TB] hand card as the BOTTOM
    // digivolution card and unsuspends the suspended ally; box2 lands the double restriction
    // on the opponent's Digimon.
    #[test]
    fn digivolve_places_bottom_card_unsuspends_and_restricts() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-AQ5"]));
        let mut ally = inst(2, &["T-SMALL36"]);
        ally.suspended = true;
        g.players[0].battle.push(ally);
        g.players[0].hand = vec!["EX12-036".into(), "T-TB6".into()];
        g.players[0].deck = vec!["T-SMALL36".into(); 2];
        g.players[1].battle.push(inst(10, &["T-TB6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ if label == Some(UNSUSPEND_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                _ if label == Some(RESTRICT_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3 - 3, "the [Aquatic] SDC line costs 3");
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_bottom().map(|s| s.as_str()),
            Some("T-TB6"),
            "the placed card landed at the BOTTOM of the stack"
        );
        let ally = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(!ally.suspended, "1 of your Digimon unsuspended");
        let target = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            target.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Restrict(Restriction::WhenDigivolvingEffects)
            )),
            "the [When Digivolving]-lock landed"
        );
        assert!(
            target
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "…AND the can't-suspend landed on the SAME target"
        );
    }

    // Q6790: the restricted Digimon digivolves — its [When Digivolving][When Attacking] box does
    // NOT fire (no memory swing beyond the free line). Driven on the OPPONENT's turn via a
    // cross-player effect-play of one of OUR Digimon (box2 is [All Turns]).
    #[test]
    fn restricted_digimon_does_not_fire_when_digivolving() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["EX12-036"]));
        g.players[0].hand = vec!["T-SMALL36".into()];
        g.players[1].battle = vec![inst(10, &["T-RED3"]), inst(11, &["T-XPLAY36"])];
        g.players[1].hand = vec!["T-TESTBOX".into()];
        g.players[1].deck = vec!["T-RED3".into(); 2];
        let mut e = Engine::new(g, &reg);
        // The Tamer plays OUR Digimon by effect → AnyPlayed{player: 0} → p0's box2 → restrict 10.
        let r = e.act(Action::ActivateMain { iid: 11 });
        assert_eq!(r, StepResult::AwaitDecision, "the restrict pick pauses");
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().memory, 0);
        // Now the restricted iid 10 digivolves into TESTBOX (free line, draw 1): its
        // [When Digivolving] half is SUPPRESSED — the +3 memory (p0-axis −3) never lands.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .and_then(|i| i.stack_top())
                .map(|s| s.as_str()),
            Some("T-TESTBOX"),
            "the digivolve itself is legal (only its [When Digivolving] is locked)"
        );
        assert_eq!(
            c.memory, 0,
            "Q6790: the restricted [When Digivolving] box did not activate"
        );
    }

    #[test]
    fn static_shape_decode_spec_and_rule_trait() {
        assert_eq!(
            CARD.rule_traits,
            ["水棲型"],
            "(Rule) Trait: Has [Aquatic] Type"
        );
        assert!(CARD.properties.contains(&Property::Barrier));
        assert!(CARD.properties.contains(&Property::Evade));
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two colour lines + the two SDC trait lines"
        );
        // Substring trait matching: [Aquabeast]/[Aquatic] carry "Aqua"; [Sea Animal] exact-ish;
        // [TB] exact. A levelless card can never match the Lv.≤5 Decode spec.
        static AQUABEAST4: CardDef = CardDef {
            number: "T-AB4",
            name: "T-AB4",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::AQUABEAST],
            ..CardDef::EMPTY
        };
        static SEA5: CardDef = CardDef {
            number: "T-SEA5",
            name: "T-SEA5",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            traits: &[crate::TypeTrait::SEA_ANIMAL],
            ..CardDef::EMPTY
        };
        static PLAIN5: CardDef = CardDef {
            number: "T-PL5",
            name: "T-PL5",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            traits: &[crate::TypeTrait::DRAGONKIN],
            ..CardDef::EMPTY
        };
        assert!(DEC.matches(&AQUABEAST4), "'Aquabeast' contains [Aqua]");
        assert!(DEC.matches(&SEA5), "[Sea Animal] qualifies");
        assert!(!DEC.matches(&PLAIN5), "no matching trait");
        assert!(
            !DEC.matches(&CARD),
            "Ryugumon itself is Lv.6 — over the Decode cap"
        );
        // …but the RULE trait makes Ryugumon itself an "Aqua-substring" card for Lv.≤6 specs
        // (e.g. its own box1's placeable set).
        assert!(
            aqua_sea_or_tb(LiveCard::loose(&CARD)),
            "(Rule) [Aquatic] chains into base_traits"
        );
    }
}
