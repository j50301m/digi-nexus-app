//! BT20-071 Soloogarmon（ソルガルモン） — digimon / purple·red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Dark Animal]·[X Antibody]·[SoC]·[SEEKERS].
//! Digivolve: colors red·yellow; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕「ルガルモン」か特徴に「シーカーズ」を持つLv.4:コスト3
//! 【登場時】【進化時】自分の手札1枚を破棄することで、ターン終了まで、自分のデジモン1体は≪突進≫を得て、DP+3000。【お互いのターン】このデジモンの進化元にテイマーカードが置かれたとき、DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】特徴に「SoC」/「シーカーズ」を持つこのデジモンがチェックしたオプションカードの【セキュリティ】効果は発揮しない。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_071::BUFF_GATE;
use crate::decision::prompt::catalog::bt20_071::BUFF_TARGET_PICK;
use crate::decision::prompt::catalog::bt20_071::BUFF_TRASH_PICK;
use crate::decision::prompt::catalog::bt20_071::DELETE_PICK;

/// `[On Play]`/`[When Digivolving]`: by trashing 1 hand card, grant 1 Digimon ＜Raid＞+3000 for the turn.
static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand: Vec<CardId> = ctx.game.own_hand().to_vec();

        if hand.is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&BUFF_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &BUFF_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Some(target) =
                ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_TARGET_PICK)?
            {
                ops.push(Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Raid,
                    duration: Duration::ThisTurn,
                });
                ops.push(Op::ModifyDp {
                    iid: target,
                    delta: 3000,
                    duration: Duration::ThisTurn,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// `[All Turns]`: when a Tamer is placed in THIS Digimon's dvc → delete 1 opponent Digimon ≤6000 DP.
fn on_tamer_under_placed(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // host-keyed self-trigger: only when a TAMER is placed under THIS Digimon. [All Turns] → no turn
    // / "by your effect" gate.
    if ctx.self_iid.clone() != Some(host) || !tamer {
        return Ok(Outcome::Nothing);
    }
    let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no eligible target
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

/// Inherited `[Your Turn]`: while this carrier has [SoC]/[SEEKERS], it doesn't activate [Security]
/// effects on Option cards it checks.
fn inherited_suppress_checked_option_security_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::bt20_071::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt20_071::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT20-071",
    name: "ソルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Dual-colour digivolve req = two single-colour OR lines (§4-24), NOT a Red+Yellow AND source.
        DigivolveReq {
            colors: &[Color::Red],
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
        // [Special Digivolution Condition] [Loogarmon]: Cost 3 (bare-bracket = exact name).
        DigivolveReq {
            name_exact: Some("ルガルモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[SEEKERS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            traits: &["シーカーズ"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
        crate::TypeTrait::SEEKERS,
    ],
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
                "[On Play] [When Digivolving] By trashing 1 card in your hand, for the turn, 1 of your Digimon gains ＜Raid＞ and gets +3000 DP.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、ターン終了まで、自分のデジモン1体は≪突進≫を得て、DP+3000。",
                "【登場時】【進化時】廢除我方手牌1張，在回合結束前，我方1隻數碼寶貝獲得《突進》、DP值+3000。",
                "【登场时】【进化时】可丢弃我方的1张手牌，直到回合结束为止，我方的1只数码宝贝获得《突进》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When Tamer cards are placed in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【お互いのターン】このデジモンの進化元にテイマーカードが置かれたとき、DP6000以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】馴獸師卡放置在此數碼寶貝的進化元時，消滅對方1隻DP值6000以下的數碼寶貝。",
                "【双方的回合】当此数码宝贝的进化源中放置驯兽师卡牌时，消灭对方1只DP不高于6000的数码宝贝。",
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
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_tamer_under_placed(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_suppress_checked_option_security_condition,
            grants: &[Modifier::SuppressCheckedOptionSecurity],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPBIG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::SOC], // so the buried Soloogarmon's inherited gate (carrier has [SoC]) holds
        ..CardDef::EMPTY
    };
    // A [Main] driver that places a Tamer (iid 4) under THIS Digimon (iid 1) via Mind Link.
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MindLink {
                            tamer: ctx.game.test_reference(4),
                            host: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    #[test]
    fn dual_colour_and_xantibody_hyphen() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour digivolve line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ルガルモン") && r.cost == 3)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [On Play]: opt in → trash a hand card, grant a chosen Digimon ＜Raid＞ + +3000 DP for the turn.
    #[test]
    fn on_play_trashes_then_grants_raid_and_dp() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the recipient
        g.players[0].hand = vec!["BT20-071".into(), "T-SRC4".into()];
        g.players[0].deck = vec!["T-SRC4".into()];
        let before = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "＜Raid＞ granted"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            before + 3000,
            "+3000 DP granted"
        );
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "trashed 1 hand card as the cost"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): opt in → trash a hand card, grant a
    // chosen Digimon ＜Raid＞ + +3000 DP for the turn, via a real digivolve.
    #[test]
    fn when_digivolving_trashes_then_grants_raid_and_dp() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the digivolve source and recipient
        g.players[0].hand = vec!["BT20-071".into(), "T-SRC4".into()];
        g.players[0].deck = vec!["T-SRC4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "＜Raid＞ granted"
        );
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "trashed 1 hand card as the cost"
        );
    }

    // [All Turns]: a Tamer placed under Soloogarmon → delete an opponent Digimon ≤6000 DP (the big one
    // is NOT a legal target).
    #[test]
    fn tamer_placed_under_deletes_opponent_le6000() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DRIVER, &OPP, &OPP_BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-071"])); // Soloogarmon (the host)
        g.players[0].battle.push(inst(2, &["T-DRV"])); // the driver placing the Tamer
        g.players[0].battle.push(inst(4, &["T-TMR"])); // the Tamer to be Mind-Linked under iid 1
        g.players[1].battle.push(inst(5, &["T-OPP"])); // 6000 DP → legal
        g.players[1].battle.push(inst(6, &["T-OPPBIG"])); // 12000 DP → not legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&6),
                        "the 12000-DP Digimon is not a legal target"
                    );
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the ≤6000-DP opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the 12000-DP opponent Digimon survives"
        );
    }

    // Inherited [Your Turn]: a buried Soloogarmon under a [SoC] carrier grants the suppression.
    #[test]
    fn inherited_suppress_checked_option_security() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-071", "T-HOST"])); // carrier HOST has [SoC]
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, true);
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter()
                .any(|m| matches!(m, Modifier::SuppressCheckedOptionSecurity)),
            "inherited [Your Turn] suppresses checked Option [Security] effects (carrier has [SoC])"
        );
    }

    // Inherited gate: a carrier WITHOUT [SoC]/[SEEKERS] does NOT get the suppression.
    #[test]
    fn inherited_no_suppress_when_carrier_lacks_soc_seekers() {
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-071", "T-PLAIN"]));
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, false);
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods
                .iter()
                .any(|m| matches!(m, Modifier::SuppressCheckedOptionSecurity)),
            "carrier lacks [SoC]/[SEEKERS] → no suppression"
        );
    }
}
