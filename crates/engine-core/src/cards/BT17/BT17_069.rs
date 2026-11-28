//! BT17-069 Fenriloogamon（フェンリルガモン） — digimon / purple·red / Lv.6 / DP 11000 / play 11 / Mega / Virus / [Dark Animal]·[X Antibody]·[SoC].
//! Digivolve: colors purple·red; cost 3; level 5.
//! Effect: [特殊進化] 〔進化〕特徴に「SoC」を持つLv.5:コスト3
//! 【進化時】このデジモンの進化元に「永住瑛士」があるなら、自分のトラッシュから、「フェンリルガモン」/「カヅチモン」1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。【お互いのターン】[ターンに1回]特徴に「SoC」を持つか「パルスモン」の記述がある自分のデジモン/テイマーが登場したとき、DP10000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】このデジモンが名称に「フェンリルガモン」を含む間、ターン終了条件が、メモリーが相手側の3以上に移動したときになる。
//! Security: (none)

use crate::card_query::catalog::bt17_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_069::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_069::PLAY_GATE;
use crate::decision::prompt::catalog::bt17_069::PLAY_PICK;

/// §2-3-1-2 "[Fenriloogamon]/[Kazuchimon]" — either card by its exact name. The `[Your Turn]`
/// box below is the §2-3-1-3 containment read.
fn fenriloogamon_or_kazuchimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d))
}

/// Whether [Eiji Nagasumi] is among `self_iid`'s digivolution cards (whole stack below the top).
fn eiji_in_digivolution_cards(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .map(|(_, d)| d)
        .any(|d| query::NAME_EXACT_3.matches(&d))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If [Eiji Nagasumi] is in this Digimon's digivolution cards" — gate before the optional play.
    if !eiji_in_digivolution_cards(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(fenriloogamon_or_kazuchimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            move |ctx, applied| {
                let Some(played_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // the play was blocked — nothing entered, nothing returns
                };
                Ok(Outcome::Sequence(vec![Op::ScheduleFutureLeave {
                    repeat: false,
                    iid: played_iid,
                    when_turn_count: ctx.game.turn_count(),
                    kind: FutureLeaveKind::ReturnTopToHand,
                    at: FutureLeaveAt::OpponentTurnEnd,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// effect[1] body: a YOUR [SoC]-trait / [Pulsemon]-text Digimon or Tamer was played → delete 1
/// opponent Digimon with ≤10000 DP.
fn on_soc_pulsemon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.plays().iter().any(|play| {
        play.player == ctx.controller
            && top_card_def(ctx.game, ctx.registry, play.iid.clone()).is_some_and(|d| {
                d.matches_trait(&query::TRAIT_EXACT_SOC)
                    || crate::card_query::catalog::bt17_069::TEXT_PULSEMON.matches(&d)
            })
    })
}

fn on_soc_pulsemon_played(ctx: &Ctx) -> RunResult {
    let targets = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(10000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

/// Inherited `[Your Turn]` rule-lock condition: "while this Digimon has [Fenriloogamon] in its
/// name". `ActiveAt::Inherited` already restricts the scan to instances where THIS card is a
/// digivolution card, so all that is left is the carrier's effective name (override-aware).
fn carrier_is_fenriloogamon(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| query::NAME_CONTAINS_5.matches(&card))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-069",
    name: "フェンリルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[SoC] trait: Cost 3
        DigivolveReq {
            level: Some(5),
            traits: &["SoC"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] If [Eiji Nagasumi] is in this Digimon's digivolution cards, you may play 1 [Fenriloogamon] or [Kazuchimon] from your trash without paying the cost. At the next end of your opponent's turn, return that Digimon to the hand.",
                "【進化時】このデジモンの進化元に「永住瑛士」があるなら、自分のトラッシュから、「フェンリルガモン」/「カヅチモン」1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。",
                "【進化時】若此數碼寶貝的進化元中有「永住瑛士」，從我方廢卡區中，1張「芬里爾狼獸」/「建御雷獸」不需耗費消耗值即可登場。在下一個對方回合結束時，將該數碼寶貝放回手牌。",
                "【进化时】若此数码宝贝的进化源中存在“永住瑛士”，则可以从我方的废弃区中，不支付费用登场1张“芬里尔魔狼兽”/“建御雷兽”。当下个对方的回合结束时，将该数码宝贝放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your Digimon or Tamers that have the [SoC] trait or [Pulsemon] in their text is played, delete 1 of your opponent's Digimon with 10000 DP or less.",
                "【お互いのターン】[ターンに1回]特徴に「SoC」を持つか「パルスモン」の記述がある自分のデジモン/テイマーが登場したとき、DP10000以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方擁有「SoC」特徵或有記載「脈衝獸」的數碼寶貝/馴獸師登場時，消滅對方1隻DP值10000以下的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方拥有“SoC”特征或记述有“脉冲兽”的数码宝贝/驯兽师登场时，消灭对方1只DP不高于10000的数码宝贝。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_soc_pulsemon_played_trigger)),
            run: |ctx| on_soc_pulsemon_played(ctx),
        };
        &[
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| when_digivolving(ctx),
                },
            ),
            BOX_0.at(When::WhenPlayed),
            BOX_0.at(When::WhenTamerPlayed),
        ]
    },
    rules: &[RuleEffect {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        lock: RuleLock::TurnEndConditionOppMemory3,
        condition: Some(carrier_is_fenriloogamon),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x_antibody_trait_is_hyphenated() {
        // Canonical [X Antibody] trait string is hyphenated ("X-Antibody"); the space form is a
        // silent no-op against every `base_traits` X-Antibody filter (130-file convention).
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "ルガモン5",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static EIJI: CardDef = CardDef {
        number: "T-EIJI",
        name: "永住瑛士",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KAZUCHI: CardDef = CardDef {
        number: "T-KAZ",
        name: "カヅチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SOC3: CardDef = CardDef {
        number: "T-SOC3",
        name: "Soc3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    #[test]
    fn special_soc_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["SoC"] && r.level == Some(5) && r.cost == 3)
        );
    }

    // [When Digivolving] with Eiji under: play [Kazuchimon] from trash free + schedule its return.
    #[test]
    fn digivolving_with_eiji_plays_kazuchimon_from_trash() {
        let reg = Registry::new(vec![&CARD, &SRC5, &EIJI, &KAZUCHI]);
        let mut g = game();
        // Eiji under the source (iid 1) → the gate condition is met.
        g.players[0].battle.push(inst(1, &["T-EIJI", "T-SRC5"]));
        g.players[0].hand = vec!["BT17-069".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3];
        g.players[0].trash = vec!["T-KAZ".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KAZ")),
            "Kazuchimon was played from the trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-KAZ"),
            "it left the trash"
        );
        assert!(
            !c.pending_future_leaves.is_empty(),
            "a future return was scheduled (next end of opponent's turn)"
        );
    }

    // [When Digivolving] WITHOUT Eiji under: the optional play is gated off entirely.
    #[test]
    fn digivolving_without_eiji_no_play() {
        let reg = Registry::new(vec![&CARD, &SRC5, &KAZUCHI]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT17-069".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3];
        g.players[0].trash = vec!["T-KAZ".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-KAZ"),
            "no Eiji → the [When Digivolving] play never offered"
        );
    }

    // [All Turns][OPT]: playing a YOUR [SoC]-trait Digimon → delete 1 opp Digimon with ≤10000 DP.
    #[test]
    fn soc_played_deletes_opponent_le_10000() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SOC3, &OPP]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-069"]));
        g.players[0].hand = vec!["T-SOC3".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤10000-DP opponent Digimon was deleted on the [SoC] play"
        );
    }

    // box2 [All Turns][OPT] `When::WhenTamerPlayed`: playing a YOUR [SoC]-trait TAMER (not a
    // Digimon, which drives box1 instead) → delete 1 opp Digimon with ≤10000 DP.
    #[test]
    fn soc_tamer_played_deletes_opponent_le_10000() {
        static SOC_TAMER: CardDef = CardDef {
            number: "T-SOCT",
            name: "SocTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::SOC],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &SOC3, &OPP]);
        for hand in [
            [SOC_TAMER.number, SOC3.number],
            [SOC3.number, SOC_TAMER.number],
        ] {
            let mut g = game();
            g.players[0].battle.push(inst(1, &["BT17-069"]));
            g.players[0].hand = hand.iter().map(|n| (*n).into()).collect();
            g.players[1].battle.push(inst(10, &["T-OPP"]));
            g.players[1].battle.push(inst(11, &["T-OPP"]));
            let mut e = Engine::new(g, &reg);
            act_scripted(
                &mut e,
                Action::PlayFromHand { player: 0, idx: 0 },
                &[Answer::Iids(vec![10])],
            );
            assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle
            );
            assert!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 11),
                "Digimon and Tamer event routes share the printed once-per-turn box"
            );
        }
    }

    // A Digimon named [Fenriloogamon] with no printed turn-end box, to carry BT17-069 as a
    // digivolution card — the exact shape the inherited box describes.
    static FENRIR_TOP: CardDef = CardDef {
        number: "T-FENTOP",
        name: "フェンリルガモン ACE",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn]: while the carrier is named [Fenriloogamon], the turn end condition is
    // the opponent having 3+ memory (Q2831-2834).
    #[test]
    fn inherited_turn_end_override_holds_the_turn_open() {
        let reg = Registry::new(vec![&CARD, &FENRIR_TOP, &CHEAP]);
        let mut g = game();
        g.memory = 2; // playing the cost-3 Cheapmon leaves -1 = opponent's side, 1
        g.players[0].battle.push(inst(1, &["BT17-069", "T-FENTOP"]));
        g.players[0].hand = vec!["T-CHEAP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.memory, -1,
            "opponent's side, 1 - past the default threshold"
        );
        assert_eq!(
            c.turn, 0,
            "the inherited raise holds the turn open at opp-memory 1"
        );
    }

    // Negative: `ActiveAt::Inherited` means the box is live off a DIGIVOLUTION card. BT17-069 as the
    // TOP of its own stack prints no turn-end box, so the turn must hand over normally — the
    // boundary the old "am I buried?" condition used to (never) express.
    #[test]
    fn the_turn_end_override_is_off_while_this_card_is_the_top() {
        let reg = Registry::new(vec![&CARD, &CHEAP]);
        let mut g = game();
        g.memory = 2; // playing the cost-3 Cheapmon leaves -1 = opponent's side, 1
        g.players[0].battle.push(inst(1, &["BT17-069"]));
        g.players[0].hand = vec!["T-CHEAP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.memory, -1, "opponent's side, 1");
        assert_eq!(
            c.turn, 1,
            "no inherited raise applies — §6-1-4 hands the turn over"
        );
    }

    // The from-trash play is BLOCKED (BT23-014's from-trash lock), so Kazuchimon stays in
    // the trash and no return is scheduled. The forecast it replaces would have bound the return to
    // the number the blocked play left behind.
    #[test]
    fn a_blocked_from_trash_play_schedules_no_return() {
        let reg = Registry::new(vec![&CARD, &SRC5, &EIJI, &KAZUCHI]);
        let mut g = game();
        g.cant_play_from_trash_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["T-EIJI", "T-SRC5"]));
        g.players[0].hand = vec!["BT17-069".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3];
        g.players[0].trash = vec!["T-KAZ".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-KAZ"),
            "the from-trash lock blocked the play — Kazuchimon stayed in the trash"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played, so no return is scheduled: {:?}",
            c.pending_future_leaves
        );
    }
}
