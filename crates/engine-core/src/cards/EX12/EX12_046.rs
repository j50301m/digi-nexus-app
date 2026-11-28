//! EX12-046 Shishimamon.
//! digimon; yellow, red; play cost 7; level 5; DP 7000.
//! Traits: Holy Beast, Shambala, TB.
//! Form: Ultimate. Attribute: Vaccine.
//! Digivolve:
//! yellow/red Lv.4: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Shambala] trait: Cost 3
//! [On Play] [When Digivolving] Give 1 of your opponent's Digimon ＜Security A. -1＞ and -3000 DP until their turn ends.[Your Turn] When your opponent's security stack is removed from, this Digimon may digivolve into a [TB] trait Digimon card in the hand with the cost reduced by 2.
//! [Special Play Condition] Assembly -2: Lv.4 or lower [TB] trait card
//! Inherited:
//! [End of Attack] [Once Per Turn] You may play 1 [TB] trait Digimon card with 5000 DP or less from your hand without paying the cost.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_046::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_046::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex12_046::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex12_046::INH_PLAY_GATE;

/// The Assembly slot: a Lv.≤4 card with the [TB] trait.
fn tb_card_le4(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex12_046::TRAIT_EXACT_1.matches(&d)
}

/// The inherited free-play candidate: a [TB]-trait Digimon card with printed DP ≤5000.
fn tb_digimon_dp_le5000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex12_046::TRAIT_EXACT_1.matches(&d)
        && d.dp().matches(|dp| dp <= 5000)
}

/// box1 `[On Play]`/`[When Digivolving]`: ＜Security A. -1＞ + -3000 DP to 1 opponent Digimon,
/// until their turn ends.
fn debuff_sa_and_dp(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::SecurityAttack(-1),
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: target,
            delta: -3000,
            duration: dur,
        },
    ]))
}

/// box2 `[Your Turn]`: the OPPONENT's security stack was removed from → this Digimon may
/// digivolve into a [TB]-trait Digimon hand card at cost −2. No printed OPT — every removal
/// (e.g. each check of your attack) re-offers.
fn on_opponent_security_removed(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your opponent's security stack" — yours doesn't count
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::ex12_046::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex12_046::TRAIT_EXACT_1.matches(&d)
            },
        )
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).cloned().map(|c| (i, c)))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(hand_index) = cands.get(pick).map(|(i, _)| *i) else {
            return Ok(Outcome::Nothing);
        };
        // §2-3-5-2: the −2 belongs to THIS digivolution's cost; it rides the operation and cannot
        // leak to a later digivolution when this one is barred.
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex12_046::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[End of Attack][OPT]`: may play 1 [TB]-trait Digimon (DP ≤5000) from hand free.
fn inherited_end_of_attack_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], tb_digimon_dp_le5000, &INH_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-046",
    name: "シシマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: tb_card_le4,
            count: 1,
        }]),
        distinct_names: false,
    }),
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
                "[On Play] [When Digivolving] Give 1 of your opponent's Digimon ＜Security A. -1＞ and -3000 DP until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、DP-3000。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》、DP值-3000。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果，且其DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターン1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may play 1 [TB] trait Digimon card with 5000 DP or less from your hand without paying the cost.",
                "【アタック終了時】[ターン1回]自分の手札から、特徴「TB」を持つDP5000以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【攻擊結束時】［每回合1次］從我方手牌中，1張擁有「TB」特徵DP值5000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“TB”特征且DP不高于5000的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your opponent's security stack is removed from, this Digimon may digivolve into a [TB] trait Digimon card in the hand with the cost reduced by 2.",
                "【自分のターン】相手のセキュリティが減ったとき、このデジモンを手札の特徴「TB」を持つデジモンカードに支払うコスト-2で進化できる。",
                "【我方回合】對方安全區卡片減少時，此數碼寶貝可以耗費消耗值-2進化成手牌中擁有「TB」特徵的數碼寶貝卡。",
                "【我方的回合】当对方的安防卡牌减少时，可以将此数码宝贝以需支付的费用-2进化成手牌中拥有“TB”特征的数码宝贝卡牌。",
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
                run: |ctx| debuff_sa_and_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_sa_and_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opponent_security_removed(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack_play(ctx),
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
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    static FOE: CardDef = CardDef {
        number: "T-FOE46",
        name: "T-FOE46",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // The Lv.6 [TB] digivolve target with a Red Lv.5 printed line (cost 4 → −2 = 2).
    static TB6: CardDef = CardDef {
        number: "T-TB646",
        name: "T-TB646",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::TB],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The DP-4000 [TB] Digimon the inherited box plays for free (no digivolve line → never a
    // box2 candidate).
    static TB4: CardDef = CardDef {
        number: "T-TB446",
        name: "T-TB446",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    // A weak security Digimon (loses the §13-1-8-3 security battle).
    static SEC: CardDef = CardDef {
        number: "T-SEC46",
        name: "T-SEC46",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE46",
        name: "T-BASE46",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL46",
        name: "T-FILL46",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes p0's OWN top security — the negative trigger side.
    static OWN_SEC_TRASH: CardDef = CardDef {
        number: "T-OWNSEC46",
        name: "T-OWNSEC46",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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
                        crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &FOE,
            &TB6,
            &TB4,
            &SEC,
            &FILL,
            &OWN_SEC_TRASH,
            &BASE4,
        ])
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "two §4-24 colour lines + the Shambala SDC"
        );
        let asm = CARD.assembly.as_ref().expect("Assembly -2");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 2);
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].count, 1);
        assert!(!asm.distinct_names);
        assert!(
            tb_card_le4(LiveCard::loose(&TB4)),
            "Lv.4 [TB] fits the slot"
        );
        assert!(
            !tb_card_le4(LiveCard::loose(&TB6)),
            "Lv.6 fails the Lv.≤4 cap"
        );
    }

    // [On Play]: ＜Security A. -1＞ + -3000 DP until their turn ends, on one pick.
    #[test]
    fn on_play_grants_sa_minus_one_and_dp_debuff() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-046".into()];
        g.players[1].battle.push(inst(10, &["T-FOE46"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 5000, "8000 - 3000");
        let hit = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            hit.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-1))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "＜Security A. -1＞ survives into their turn"
        );
        assert!(
            hit.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-3000))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)),
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card grants ＜Security A. -1＞ + -3000 DP.
    #[test]
    fn when_digivolving_grants_sa_minus_one_and_dp_debuff() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE46"])); // Yellow Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-046".into()];
        g.players[1].battle.push(inst(10, &["T-FOE46"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 5000, "8000 - 3000");
        let hit = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            hit.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-1))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "＜Security A. -1＞ survives into their turn"
        );
    }

    // Q6814 chain: my attack checks their security (box2 → mid-attack digivolve into [TB]), and
    // at the end of the attack this card — now an INHERITED box under the new top — still fires
    // the free ≤5000-DP [TB] play.
    #[test]
    fn attack_digivolves_via_box2_then_inherited_end_of_attack_fires() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX12-046"]));
        g.players[0].hand = vec!["T-TB646".into(), "T-TB446".into()];
        g.players[0].deck = vec!["T-FILL46".into(); 2]; // the §8-1-3 digivolve draw
        g.players[1].security = vec![SecCard::down("T-SEC46".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // box2 digivolve gate, then the inherited end-of-attack play gate.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // box2's pick (only T-TB646 has an accepting line), then the free-play pick
                // (only T-TB446 fits DP ≤5000).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-TB646"),
            "box2 digivolved mid-attack off the opponent's security removal"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TB446")),
            "Q6814: the [End of Attack] inherited box fired under the new top"
        );
        assert_eq!(
            c.memory, 3,
            "digivolve 4 − 2 = 2 paid; the inherited play was free"
        );
        assert!(c.players[1].security.is_empty());
    }

    // Removing from YOUR OWN security stack does not open box2.
    #[test]
    fn own_security_removal_does_not_trigger_box2() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-046"]));
        g.players[0].battle.push(inst(2, &["T-OWNSEC46"]));
        g.players[0].hand = vec!["T-TB646".into()];
        g.players[0].security = vec![SecCard::down("T-SEC46".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::Idle,
            "your own removal — box2 stays silent"
        );
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(me.stack_top().map(String::as_str), Some("EX12-046"));
    }
}
