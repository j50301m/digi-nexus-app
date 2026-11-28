//! BT21-101 Gaiamon（ガイアモン） — Digimon / White·Red / Lv.6 / DP 13000 / play 13 / God/Appmon / God / [Creation].
//! Digivolve: 赤 Lv.5から5; 全 極から5 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Globemon] & [Charismon]: Cost 0 (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Blocker＞ ＜Link +1＞ (Add 1 to this Digimon's maximum links.)
//!   [When Digivolving] [When Attacking] You may link 1 Digimon card with the [Appmon] trait from your
//!     hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When your Digimon get linked, by unsuspending this Digimon, trash your
//!     opponent's top security card.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4527, Q4591.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_101::LINK_CARD;
use crate::decision::prompt::catalog::bt21_101::LINK_GATE;
use crate::decision::prompt::catalog::bt21_101::LINK_HOST;
use crate::decision::prompt::catalog::bt21_101::N7_GATE;

/// "a Digimon card with the [Appmon] trait" — the link-effect source card.
fn appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt21_101::TRAIT_EXACT_1.matches(&d)
}

/// Link 1 [Appmon] Digimon card from hand or this Digimon's digivolution cards to 1 of your Digimon.
fn link_appmon_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let hosts = ctx.all_digimons(Filter::your_digimon());

    let mut cands: Vec<(LinkCandidate, CardId, Vec<Iid>)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if !ctx.registry.get(c).is_some_and(appmon_digimon) {
                continue;
            }
            let valid: Vec<Iid> = hosts
                .iter()
                .filter(|&h| ctx.link_condition_ok(c, p, h))
                .cloned()
                .collect();
            if !valid.is_empty() {
                cands.push((LinkCandidate::Hand(i), c.clone(), valid));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if !ctx.registry.get(c).is_some_and(appmon_digimon) {
                continue;
            }
            let valid: Vec<Iid> = hosts
                .iter()
                .filter(|&host| ctx.link_condition_ok(c, p, host))
                .cloned()
                .collect();
            if !valid.is_empty() {
                cands.push((
                    LinkCandidate::SourceStack {
                        src: me.clone(),
                        stack_idx: si,
                    },
                    c.clone(),
                    valid,
                ));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _, _)| source.clone()).collect();
        let pairs: Vec<_> = cands
            .iter()
            .enumerate()
            .flat_map(|(index, (_, _, hosts))| hosts.iter().map(move |host| (index, host.clone())))
            .collect();
        let Some((source, host)) =
            ctx.choose_link_pair_prompt(Some(me), &requests, &pairs, &LINK_CARD, &LINK_HOST)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][Once Per Turn]` When one of your Digimon gets linked, by unsuspending
/// this Digimon, trash the opponent's top security card.
static N7_UNSUSPEND_TRASH_SECURITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Linked { .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        if !is_suspended(ctx.game, me) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&N7_GATE),
        payment: CostPlan::One(CostPart::UnsuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-101",
    name: "ガイアモン",
    card_type: CardType::Digimon,
    colors: &[Color::White, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 極, cost 5. Form is a trait.
        DigivolveReq {
            traits: &["極"],
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CREATION],
    attribute: Attribute::God,
    form: Form::AppGod,
    app_fusion: &[
        AppFusionReq {
            link_card: "カリスモン",
            from_name: "グローブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "グローブモン",
            from_name: "カリスモン",
            cost: 0,
        },
    ],
    properties: &[Property::Blocker, Property::LinkPlus(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] You may link 1 Digimon card with the [Appmon] trait from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost.",
                "【進化時】【アタック時】自分の手札かこのデジモンの進化元から、特徴に「アプモン」を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【進化時】【攻擊時】從我方手牌中或從此數碼寶貝的進化元中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【进化时】【攻击时】可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与我方1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your Digimon get linked, by unsuspending this Digimon, trash your opponent's top security card.",
                "【自分のターン】[ターンに1回]自分のデジモンがリンクしたとき、このデジモンをアクティブにすることで、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］我方數碼寶貝連線時，將此數碼寶貝置為活動狀態，並從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当我方的数码宝贝进行链接时，可将此数码宝贝转换为活跃状态，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_appmon_free(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_appmon_free(ctx),
            },
        ),
        Effect::staged(
            When::AnyLinked,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &N7_UNSUSPEND_TRASH_SECURITY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP4: CardDef = CardDef {
        number: "T-A4",
        name: "App4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: link a Lv.4 [Appmon] from hand onto Gaiamon (self) for free, on digivolve.
    #[test]
    fn when_digivolving_links_appmon_from_hand_free() {
        static RED5: CardDef = CardDef {
            number: "T-R5",
            name: "Red5",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED5, &APP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"], false));
        g.players[0].hand = vec!["BT21-101".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-A4".into(); 3]; // §8-1-3 digivolve draw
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options,
                    groups,
                    locations,
                    ..
                } => {
                    let source = groups[0]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| options[index] == "T-A4")
                        .expect("link card");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations[index]
                                .as_ref()
                                .is_some_and(|location| location.iid == 1)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack_top().map(String::as_str) == Some("BT21-101")
                    && i.links().iter().any(|l| l == "T-A4")),
            "digivolved into Gaiamon and the [Appmon] linked for free"
        );
    }

    // [When Attacking]: link a Lv.4 [Appmon] from hand onto Gaiamon (self) for free.
    #[test]
    fn when_attacking_links_appmon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &APP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-101"], false)); // Gaiamon (the attacker + host)
        g.players[0].hand = vec!["T-A4".into()];
        g.players[1].security = vec!["T-A4".into()]; // a security card so the attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options,
                    groups,
                    locations,
                    ..
                } => {
                    let source = groups[0]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| options[index] == "T-A4")
                        .expect("link card");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations[index]
                                .as_ref()
                                .is_some_and(|location| location.iid == 1)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().iter().any(|l| l == "T-A4")),
            "the [Appmon] linked onto Gaiamon for free"
        );
    }

    // N7 [Your Turn][Once Per Turn]: while Gaiamon is suspended, one of your Digimon getting linked →
    // unsuspend Gaiamon + trash the opponent's top security card.
    #[test]
    fn n7_unsuspend_and_trash_opp_security_on_link() {
        let reg = Registry::new(vec![&CARD, &APP4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-101"], true)); // Gaiamon SUSPENDED (can pay the cost)
        g.players[0].battle.push(inst(2, &["T-HOST"], false)); // another [Appmon] host
        g.players[0].hand = vec!["T-A4".into()]; // the link card
        g.players[1].security = vec!["T-A4".into(), "T-A4".into()]; // 2 → trim to 1
        let mut e = Engine::new(g, &reg);
        // Link the [Appmon] onto the OTHER host → the board observer on Gaiamon fires.
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&N7_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&N7_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "N7 offered its unsuspend-cost gate on the link");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Gaiamon unsuspended (the cost)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed"
        );
    }

    // N7 is unpayable while Gaiamon is unsuspended → no offer.
    #[test]
    fn n7_not_offered_when_unsuspended() {
        let reg = Registry::new(vec![&CARD, &APP4, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-101"], false)); // Gaiamon UNSUSPENDED — can't pay
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        g.players[0].hand = vec!["T-A4".into()];
        g.players[1].security = vec!["T-A4".into(), "T-A4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut saw_n7 = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&N7_GATE)
            {
                saw_n7 = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_n7,
            "N7 not offered — Gaiamon isn't suspended to pay the cost"
        );
        assert_eq!(
            e.committed().players[1].security.len(),
            2,
            "security untouched"
        );
    }

    fn effect_link_game(owner: Pid, evolving: bool) -> Game {
        use crate::card_deadline_test_support as witness;
        let mut game = witness::game(owner);
        game.memory = if owner == 0 { 10 } else { -10 };
        game.players[owner].deck = vec!["ST5-02".into(); 12];
        game.players[owner].battle = vec![
            witness::instance(
                1,
                &["EX10-016", if evolving { "BT21-023" } else { "BT21-101" }],
            ),
            witness::instance(2, &["EX10-017", "BT21-101"]),
        ];
        if evolving {
            game.players[owner].hand = vec!["BT21-101".into()];
        }
        game.players[1 - owner].security = vec![SecCard::down("ST5-02".into()); 4];
        game
    }

    fn assert_effect_link_views(engine: &Engine<'_>, registry: &Registry) {
        let restored = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
            registry,
        );
        let cloned = engine.clone();
        for viewer in [0, 1] {
            let view = |engine: &Engine<'_>| {
                serde_json::to_value(crate::player_view(engine.game(), viewer, registry).unwrap())
                    .unwrap()
            };
            assert_eq!(view(engine), view(&restored));
            assert_eq!(view(engine), view(&cloned));
        }
    }

    fn finish_cross_host_link<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        destination: crate::Iid,
        from_hand: bool,
    ) {
        let mut selected_pair = false;
        for _ in 0..64 {
            assert_effect_link_views(engine, registry);
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                assert!(
                    selected_pair,
                    "the printed effect must actually offer its source and host"
                );
                return;
            }
            let decision = engine.decision().unwrap();
            let label = decision
                .prompt
                .processing_label
                .as_ref()
                .or(decision.prompt.label.as_ref());
            let answer = if label == Some(&N7_GATE) {
                Answer::Bool(false)
            } else {
                match decision.kind.selection_kind() {
                    DecisionKind::ChooseGrouped {
                        options,
                        groups,
                        locations,
                        combos,
                        zones,
                        ..
                    } => {
                        let source = groups[0]
                            .eligible
                            .iter()
                            .copied()
                            .find(|&index| {
                                options[index] == "EX10-016"
                                    && if from_hand {
                                        zones[index] == crate::CardZone::Hand
                                            && locations[index].is_none()
                                    } else {
                                        locations[index].as_ref().is_some_and(|location| {
                                            location.iid == 1 && location.position == Some(0)
                                        })
                                    }
                            })
                            .expect("the actual Mirrormon under the acting Gaiamon");
                        assert_eq!(
                            zones[source],
                            if from_hand {
                                crate::CardZone::Hand
                            } else {
                                crate::CardZone::Under
                            }
                        );
                        assert!(groups[0].eligible.iter().all(|&index| options[index]
                            != "BT21-101"
                            && options[index] != "ST5-02"));
                        assert!(groups[1].eligible.iter().all(|&index| {
                            locations[index]
                                .as_ref()
                                .is_some_and(|location| [1, 2].contains(&location.iid))
                        }));
                        let host = groups[1]
                            .eligible
                            .iter()
                            .copied()
                            .find(|&index| {
                                locations[index]
                                    .as_ref()
                                    .is_some_and(|location| location.iid == destination)
                            })
                            .expect("Gaiamon must offer the other legal Appmon host");
                        assert!(combos.iter().any(|pair| pair == &[source, host]));
                        selected_pair = true;
                        Answer::Indices(vec![source, host])
                    }
                    DecisionKind::ChooseCards {
                        options, min, max, ..
                    } => {
                        assert_eq!((*min, *max), (1, 1));
                        Answer::Indices(vec![
                            options
                                .iter()
                                .position(|card| card == "EX10-017")
                                .expect("replace the existing Mienumon link, not an under-card"),
                        ])
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(i32::try_from(options.len()).unwrap())
                    }
                    DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    other => panic!("name the actual link scenario selection: {other:?}"),
                }
            };
            step = crate::card_deadline_test_support::answer(engine, registry, answer);
        }
        panic!("the concrete cross-host link did not finish");
    }

    fn assert_mirror_left_acting_stack(
        engine: &Engine<'_>,
        registry: &Registry,
        owner: Pid,
        evolving: bool,
    ) {
        let game = engine.committed();
        let source = game.players[owner]
            .battle
            .iter()
            .find(|inst| inst.iid == 1)
            .unwrap();
        let target = game.players[owner]
            .battle
            .iter()
            .find(|inst| inst.iid == 2)
            .unwrap();
        let expected_source: Vec<String> = if evolving {
            vec!["BT21-023".into(), "BT21-101".into()]
        } else {
            vec!["BT21-101".into()]
        };
        assert_eq!(
            source.stack(),
            expected_source,
            "the selected card leaves its own source stack"
        );
        assert!(source.links().is_empty());
        assert_eq!(
            target.stack(),
            vec!["EX10-017".to_string(), "BT21-101".to_string()],
            "the destination's different under-card stays put"
        );
        assert_eq!(target.links(), &["EX10-016".to_string()]);
        assert_eq!(crate::effective_dp(game, registry, 1), 13000);
        assert_eq!(crate::effective_dp(game, registry, 2), 15000);
        let remaining = if evolving { 5 } else { 10 };
        assert_eq!(
            game.memory,
            if owner == 0 { remaining } else { -remaining },
            "the effect pays no additional Link cost"
        );
        assert_eq!(game.turn, owner);
        assert!(game.result.is_none());
        assert_eq!(engine.events().iter().filter(|event| matches!(event, ClientEvent::LinkAdded { host, card } if host.iid == Some(2) && card.card.as_deref() == Some("EX10-016"))).count(), 1);
    }

    #[test]
    fn real_digivolution_links_own_under_card_to_another_host() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut engine = Engine::new(effect_link_game(owner, true), &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish_cross_host_link(&mut engine, &registry, step, 2, false);
            assert_mirror_left_acting_stack(&engine, &registry, owner, true);
            assert_eq!(engine.committed().players[owner].deck.len(), 11);
        }
    }

    #[test]
    fn real_attack_links_own_under_card_to_another_host() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut engine = Engine::new(effect_link_game(owner, false), &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish_cross_host_link(&mut engine, &registry, step, 2, false);
            assert_mirror_left_acting_stack(&engine, &registry, owner, false);
            assert_eq!(engine.committed().players[1 - owner].security.len(), 3);
        }
    }

    #[test]
    fn the_existing_self_host_path_still_works() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut engine = Engine::new(effect_link_game(owner, true), &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish_cross_host_link(&mut engine, &registry, step, 1, false);
            let source = &engine.committed().players[owner].battle[0];
            assert_eq!(
                source.stack(),
                vec!["BT21-023".to_string(), "BT21-101".to_string()]
            );
            assert_eq!(source.links(), &["EX10-016".to_string()]);
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), 15000);
            assert!(
                engine.committed().players[owner].battle[1]
                    .links()
                    .is_empty()
            );
        }
    }

    #[test]
    fn hand_source_already_allows_another_host_without_paying() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = effect_link_game(owner, true);
            game.players[owner].battle[0] = witness::instance(1, &["BT21-023"]);
            game.players[owner].hand.push("EX10-016".into());
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish_cross_host_link(&mut engine, &registry, step, 2, true);
            assert_mirror_left_acting_stack(&engine, &registry, owner, true);
            assert_eq!(
                engine.committed().players[owner].hand,
                vec!["ST5-02".to_string()]
            );
        }
    }

    #[test]
    fn cross_host_link_preserves_source_and_destination_eligibility() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = effect_link_game(owner, true);
            game.players[owner].battle[0] =
                witness::instance(1, &["EX10-016", "BT21-101", "ST5-02", "BT21-023"]);
            game.players[owner]
                .battle
                .push(witness::instance(3, &["ST1-03"]));
            game.players[1 - owner]
                .battle
                .push(witness::instance(10, &["BT21-101"]));
            game.memory = if owner == 0 { 5 } else { -5 };
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish_cross_host_link(&mut engine, &registry, step, 2, false);
            let game = engine.committed();
            assert_eq!(
                game.memory, 0,
                "the free Link does not charge the printed memory cost"
            );
            assert_eq!(game.turn, owner);
            assert_eq!(
                game.players[owner].battle[0].stack(),
                vec![
                    "BT21-101".to_string(),
                    "ST5-02".to_string(),
                    "BT21-023".to_string(),
                    "BT21-101".to_string()
                ]
            );
            assert_eq!(
                game.players[owner].battle[1].links(),
                &["EX10-016".to_string()]
            );
            assert!(game.players[owner].battle[2].links().is_empty());
            assert!(game.players[1 - owner].battle[0].links().is_empty());
        }
    }

    fn finish_without_effect_link<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        decline: bool,
    ) {
        let mut saw_optional_link = false;
        for _ in 0..64 {
            assert_effect_link_views(engine, registry);
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                assert_eq!(saw_optional_link, decline);
                return;
            }
            let kind = &engine.decision().unwrap().kind;
            let answer = match kind.selection_kind() {
                DecisionKind::ChooseGrouped { .. } => {
                    assert!(decline, "a card without a printed Link must not be offered");
                    assert!(matches!(kind, DecisionKind::Optional { .. }));
                    saw_optional_link = true;
                    Answer::Bool(false)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(i32::try_from(options.len()).unwrap())
                }
                DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
                DecisionKind::ChooseMode { .. } => Answer::Number(0),
                other => panic!("name the concrete unlinked scenario choice: {other:?}"),
            };
            step = crate::card_deadline_test_support::answer(engine, registry, answer);
        }
        panic!("the unlinked public scenario did not finish");
    }

    #[test]
    fn q4591_does_not_link_an_appmon_without_link_declaration() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = effect_link_game(owner, false);
            game.players[owner].battle[0] =
                witness::instance(1, &["BT21-101", "ST5-02", "BT21-101"]);
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish_without_effect_link(&mut engine, &registry, step, false);
            assert_eq!(engine.committed().players[owner].battle[0].stack().len(), 3);
            assert!(
                engine.committed().players[owner]
                    .battle
                    .iter()
                    .all(|inst| inst.links().is_empty())
            );
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::LinkAdded { .. }))
            );
        }
    }

    #[test]
    fn declining_the_link_keeps_the_source_card_under_its_host() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut engine = Engine::new(effect_link_game(owner, false), &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish_without_effect_link(&mut engine, &registry, step, true);
            assert_eq!(
                engine.committed().players[owner].battle[0].stack(),
                vec!["EX10-016".to_string(), "BT21-101".to_string()]
            );
            assert!(
                engine.committed().players[owner]
                    .battle
                    .iter()
                    .all(|inst| inst.links().is_empty())
            );
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::LinkAdded { .. }))
            );
            assert_eq!(engine.committed().memory, if owner == 0 { 10 } else { -10 });
        }
    }

    #[test]
    fn a_full_other_host_replaces_an_existing_link() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = effect_link_game(owner, true);
            game.players[owner].battle[1] = witness::instance(2, &["EX10-017", "BT21-101"])
                .with_links(vec!["EX10-016".into(), "EX10-017".into()]);
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish_cross_host_link(&mut engine, &registry, step, 2, false);
            let game = engine.committed();
            assert_eq!(
                game.players[owner].battle[1].links(),
                &["EX10-016".to_string(), "EX10-016".to_string()]
            );
            assert_eq!(
                game.players[owner].battle[1].stack(),
                vec!["EX10-017".to_string(), "BT21-101".to_string()]
            );
            assert_eq!(game.players[owner].trash, vec!["EX10-017".to_string()]);
            assert_eq!(crate::effective_dp(game, &registry, 2), 17000);
            assert_eq!(game.memory, if owner == 0 { 5 } else { -5 });
        }
    }

    #[test]
    fn globemons_printed_self_only_link_is_not_broadened() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = effect_link_game(owner, true);
            game.players[owner].battle[0] = witness::instance(1, &["EX10-016", "EX10-017"]);
            game.players[owner].hand = vec!["BT21-023".into()];
            let mut engine = Engine::new(game, &registry);
            let mut step = witness::act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            let mut chose = false;
            for _ in 0..64 {
                assert_effect_link_views(&engine, &registry);
                if step != StepResult::AwaitDecision {
                    break;
                }
                let kind = &engine.decision().unwrap().kind;
                let answer = match kind.selection_kind() {
                    DecisionKind::ChooseCards {
                        options, locations, ..
                    } => {
                        let index = options
                            .iter()
                            .enumerate()
                            .find(|(index, card)| {
                                card.as_str() == "EX10-016"
                                    && locations.get(*index).and_then(Option::as_ref).is_some_and(
                                        |location| {
                                            location.iid == 1 && location.position == Some(0)
                                        },
                                    )
                            })
                            .map(|(index, _)| index)
                            .expect("the actual source under Globemon");
                        chose = true;
                        Answer::Indices(vec![index])
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(i32::try_from(options.len()).unwrap())
                    }
                    DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    other => panic!("Globemon only offers a source, not another host: {other:?}"),
                };
                step = witness::answer(&mut engine, &registry, answer);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(chose);
            let game = engine.committed();
            assert_eq!(
                game.players[owner].battle[0].stack(),
                vec!["EX10-017".to_string(), "BT21-023".to_string()]
            );
            assert_eq!(
                game.players[owner].battle[0].links(),
                &["EX10-016".to_string()]
            );
            assert!(game.players[owner].battle[1].links().is_empty());
            assert_eq!(crate::effective_dp(game, &registry, 1), 12000);
            assert_eq!(game.memory, if owner == 0 { 6 } else { -6 });
        }
    }
}
