//! ST22-06 Sakuyamon: Maid Mode（サクヤモン：巫女モード） — Yellow Digimon, Lv.6, DP 12000, play cost 11, Mega,
//! [Shaman], Data.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] [Sakuyamon]: Cost 1
//!         [On Play] [When Digivolving] You may use 1 Option card with the [Onmyōjutsu] or
//!           [Plug-In] trait from your hand or under your Tamers without paying the cost.
//!         [All Turns] [Once Per Turn] When you use Option cards or your security stack is
//!           removed from, by placing 1 of your opponent's Digimon with the lowest DP as the
//!           bottom security card, trash their top security card.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-14-1, §15-7, §2-3-1-2, §2-3-1-4, §2-5, §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_06::OPTION_GATE;
use crate::decision::prompt::catalog::st22_06::OPTION_PICK;
use crate::decision::prompt::catalog::st22_06::PLACE_GATE;
use crate::decision::prompt::catalog::st22_06::PLACE_PICK;

// [On Play] [When Digivolving]: the optional free Option use.
fn free_option_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_free_option_use(
        ctx,
        FreeOptionSources::HandOrUnderTamer,
        &mut ops,
        |d| {
            onmyojutsu_or_plug_in(
                &d,
                &crate::card_query::catalog::st22_06::TRAIT_EXACT_1,
                &crate::card_query::catalog::st22_06::TRAIT_EXACT_2,
            )
        },
        &OPTION_GATE,
        &OPTION_PICK,
    )?;
    if ops.is_empty() {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(ops))
    }
}

// [All Turns] [Once Per Turn], the N4 dual-event box: cost-then-benefit security swap.
// A scope-fail / declined gate returns Nothing, so the shared OPT key is not spent.
static PLACE_LOWEST_THEN_MILL_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| match &ctx.event {
        Event::OptionUsed { player, .. } => *player == ctx.controller,
        Event::SecurityRemoved { players, .. } => players.contains(&ctx.controller),
        _ => false,
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::FieldToSecurity {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    let opps = ctx.all_digimons(Filter::opponent_digimon());
                    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
                    if !min_dp.exists() {
                        return Vec::new();
                    }
                    opps.into_iter()
                        .filter(|iid| ctx.dp(iid) == min_dp)
                        .collect()
                },
                prompt: &PLACE_PICK,
                auto_single: false,
            },
            top: false,
            face_up: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let opp = 1 - ctx.controller;
            {
                Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                    player: opp,
                    n: 1,
                }]))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST22-06",
    name: "サクヤモン：巫女モード",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] — §2-3-1-2 bare [Sakuyamon] = EXACT name
        // (alias-aware: the ACE qualifies, another Maid Mode does NOT).
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("サクヤモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may use 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers without paying the cost.",
                "【登場時】【進化時】自分の手札かテイマーの下から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【登場時】【進化時】從我方手牌中或馴獸師下面，1張擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值即可使用。",
                "【登场时】【进化时】可以从我方手牌中或驯兽师的下方，不支付费用使用1张拥有“阴阳术”/“插件”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When you use Option cards or your security stack is removed from, by placing 1 of your opponent's Digimon with the lowest DP as the bottom security card, trash their top security card.",
                "【お互いのターン】[ターンに1回]自分がオプションカードを使用したときか、自分のセキュリティが減ったとき、最もDPの低い相手のデジモン1体をセキュリティの下に置くことで、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方使用行動卡時、或我方安全區卡片減少時，將對方1隻DP值最低的數碼寶貝放置在安全區下面，並從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方使用选项卡牌时，或当我方的安防卡牌减少时，可将对方1只DP最低的数码宝贝置于其安防区最下方，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_option_use(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_option_use(ctx),
            },
        ),
        Effect::staged(
            When::WhenOptionUsedOrSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PLACE_LOWEST_THEN_MILL_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow [Onmyōjutsu] Option — free-use candidate AND the [All Turns] trigger source;
    // [Main] draw 1.
    static OPT_ONMYO: CardDef = CardDef {
        number: "T-ONMYO",
        name: "Onmyo Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ONMY_JUTSU],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A green Option whose [Main] trashes the OPPONENT's top security card — lets p1 remove
    // from p0's security on p1's turn (the SecurityRemoved half, [All Turns]).
    static OPT_MILL: CardDef = CardDef {
        number: "T-MILL",
        name: "Mill Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static TAMER_Y: CardDef = CardDef {
        number: "T-TMY",
        name: "Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_3K: CardDef = CardDef {
        number: "T-OPP3K",
        name: "Opp3kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_5K: CardDef = CardDef {
        number: "T-OPP5K",
        name: "Opp5kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        let ace = crate::cards::card("ST22-05").expect("ST22-05 registered");
        Registry::new(vec![
            &CARD, ace, &OPT_ONMYO, &OPT_MILL, &TAMER_Y, &OPP_3K, &OPP_5K, &FILLER,
        ])
    }

    fn drive_to_idle(e: &mut Engine<'_>, mut r: StepResult) {
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
    }

    // N6 regression (the spec's acceptance item): the bare `[Sakuyamon]` cost-1 line is an
    // EXACT name — a Maid Mode top must NOT digivolve into ANOTHER Maid Mode (no line matches
    // a Lv.6 source whose name merely CONTAINS "Sakuyamon"), while a Sakuyamon ACE top IS
    // accepted for cost 1 (alias `also_named: ["サクヤモン"]`). Reverting `name_exact` to a
    // contains-match resurrects the Maid→Maid fake line and fails the first half.
    #[test]
    fn bare_sakuyamon_line_rejects_maid_to_maid_but_accepts_ace() {
        let reg = registry();
        // Maid → Maid: illegal, the action is a silent no-op.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST22-06"]));
        g.players[0].hand = vec!["ST22-06".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["ST22-06"],
            "Maid→Maid rejected: no fake [Sakuyamon] line"
        );
        assert_eq!(c.memory, 10, "nothing was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "ST22-06"),
            "still in hand"
        );
        // ACE → Maid: legal for cost 1 via the alias.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST22-05"]));
        g.players[0].hand = vec!["ST22-06".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        drive_to_idle(&mut e, r); // decline the [When Digivolving] free-option gate (if offered)
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["ST22-05", "ST22-06"],
            "ACE→Maid accepted"
        );
        assert_eq!(c.memory, 9, "the special line cost 1 was paid (10 → 9)");
    }

    // effect[1] [When Digivolving]: same free-Option-use body, driven by a real digivolve (ACE →
    // Maid, the only legal special line).
    #[test]
    fn when_digivolving_uses_free_option_from_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["ST22-05"])); // the ACE source (special line, cost 1)
        g.players[0].hand = vec!["ST22-06".into(), "T-ONMYO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ONMYO"),
            "the Option was used for free via [When Digivolving] (now in trash)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "its own [Main] drew 1"
        );
    }

    // [On Play] free use (both hand AND under-Tamer candidates offered), and the use itself
    // then fires the [All Turns] OptionUsed half: place the lowest-DP opponent Digimon as
    // their BOTTOM security card, then trash their TOP — net count unchanged, bottom = the
    // placed Digimon, the old top in the trash.
    #[test]
    fn on_play_free_option_then_all_turns_places_lowest_and_mills_top() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST22-06".into(), "T-ONMYO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].battle.push(stack_of(3, &["T-ONMYO", "T-TMY"])); // an under-Tamer copy too
        g.players[1].battle.push(stack_of(5, &["T-OPP3K"])); // the lowest (3000)
        g.players[1].battle.push(stack_of(6, &["T-OPP5K"]));
        g.players[1].security = vec!["T-FILL".into(), "T-OPP5K".into()]; // bottom, top
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("gate").prompt.processing_label.as_ref(),
            Some(OPTION_GATE.text())
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-ONMYO".to_string(), "T-ONMYO".to_string()],
                    "both the hand copy and the under-Tamer copy are candidates"
                );
            }
            other => panic!("unexpected decision {other:?}"),
        }
        // Take the HAND copy (position 0 — hand candidates precede under-Tamer ones).
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // The free use emitted OptionUsed{you} → the [All Turns] gate.
        assert_eq!(
            e.decision().expect("gate").prompt.processing_label.as_ref(),
            Some(PLACE_GATE.text())
        );
        let r = e.answer_choice(Answer::Iids(vec![5])); // the sole lowest still confirms
        drive_to_idle(&mut e, r);
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "only the play cost 11 was paid — the Option use was free"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-ONMYO".to_string(), "T-TMY".to_string()],
            "the under-Tamer copy stayed — the hand copy was used"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the 3000 left the field"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the 5000 stays"
        );
        assert_eq!(
            c.players[1].security,
            vec!["T-OPP3K".to_string(), "T-FILL".to_string()],
            "net ±0: the placed Digimon is the new BOTTOM, the old top was trashed"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OPP5K"),
            "the old top in the trash"
        );
    }

    // The dual-event box is [Once Per Turn] across BOTH halves: a second Option use the same
    // turn (which is both an OptionUsed AND — via nothing — just the one event) must not offer
    // the gate again.
    #[test]
    fn dual_event_opt_fires_once_per_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST22-06"]));
        g.players[0].hand = vec!["T-ONMYO".into(), "T-ONMYO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(stack_of(5, &["T-OPP3K"]));
        g.players[1].battle.push(stack_of(6, &["T-OPP5K"]));
        g.players[1].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // First (normal, paid) use → OptionUsed → gate yes → place the 3000.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![5])),
            };
        }
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 5));
        // Second use the same turn: the OPT is spent — no gate, the 5000 stays.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(PLACE_GATE.text()),
                "the spent OPT must not re-offer the gate"
            );
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 6),
            "no second placement this turn"
        );
    }

    // [All Turns], the SecurityRemoved half alone: on the OPPONENT's turn their mill Option
    // removes from YOUR security — the box fires for you (their OptionUsed{them} half is
    // scope-failed, so this also pins the "when YOU use" scoping). The opponent's sole Digimon
    // is placed onto their then-EMPTY security stack and immediately trashed as its top — the
    // §15-7 cost is still fully paid.
    #[test]
    fn security_removed_half_fires_on_opponents_turn_with_empty_security() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // on p1's side — it is their turn
        g.players[0].battle.push(stack_of(1, &["ST22-06"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(stack_of(5, &["T-OPP3K"])); // green for §4-22, and the target
        g.players[1].hand = vec!["T-MILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            saw_gate |= d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(PLACE_GATE.text());
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![5])),
            };
        }
        assert!(
            saw_gate,
            "YOUR security removal fires the box on the opponent's turn"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "their mill took one of yours"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "their Digimon was placed"
        );
        assert!(
            c.players[1].security.is_empty(),
            "placed onto the empty stack, then trashed as its own top"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPP3K"));
    }

    // "lowest DP" is a dynamic EFFECTIVE-DP minimum: a tie is a mandatory pick between the
    // tied Digimon only.
    #[test]
    fn lowest_dp_tie_is_a_real_pick() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST22-06"]));
        g.players[0].hand = vec!["T-ONMYO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        // A debuffed 5000 ties the printed 3000 at 3000 effective.
        let mut debuffed = stack_of(6, &["T-OPP5K"]);
        debuffed.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-2000),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(stack_of(5, &["T-OPP3K"]));
        g.players[1].battle.push(debuffed);
        g.players[1].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Gate yes, then expect the tie pick {5, 6} — choose the debuffed 6.
        let mut picked = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![5, 6],
                        "only the 3000-effective tie is offered"
                    );
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![6]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(picked, "the tie was a real pick");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 6),
            "the chosen tie was placed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 5),
            "the other tie stays"
        );
    }
}
