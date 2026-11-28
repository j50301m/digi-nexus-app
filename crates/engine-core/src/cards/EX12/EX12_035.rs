//! EX12-035 MetalGarurumon.
//! digimon; blue, purple; play cost 12; level 6; DP 12000.
//! Traits: Cyborg, ME, VB.
//! Form: Mega. Attribute: Data.
//! Digivolve:
//! blue/purple Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name or w/[ME]/[VB] trait: Cost 3[DNA Digivolve] Blue/black Lv.5 + purple/yellow Lv.5: Cost 0
//! ＜Evade＞ ＜Decode (Lv.5 or lower w/[Gabumon]/[Garurumon] in name or w/[ME]/[VB] trait)＞[On Play] [When Digivolving] Trash any 4 digivolution cards from your opponent's Digimon. Then, return 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck.[All Turns] [Once Per Turn] When any Digimon are played or digivolve, 1 of your opponent's Digimon can't suspend until their turn ends.
//! [Special Play Condition] Assembly -6: Lv.5 × Lv.4 × Lv.3, all w/[Gabumon]/[Garurumon] in name or w/[ME]/[VB] trait
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::ex12_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_035::RESTRICT_PICK;
use crate::decision::prompt::catalog::ex12_035::RETURN_PICK;
use crate::decision::prompt::catalog::ex12_035::TRASH_PICK;

/// The shared name/trait spec: [Gabumon]/[Garurumon] in name or the [ME]/[VB] trait.
fn gabu_garu_me_vb(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
        || query::PRINTED_2.matches(&d)
        || (crate::card_query::catalog::ex12_035::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_035::TRAIT_EXACT_2.matches(&d))
}

static DEC: DecodeSpec = DecodeSpec {
    level: Some(5),
    level_or_lower: true,
    is: Some(gabu_garu_me_vb),
    ..DecodeSpec::EMPTY
};

// Assembly slots (Q6780: EACH placed card must satisfy the spec at its level).
fn assembly_lv5(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(5) && gabu_garu_me_vb(d)
}
fn assembly_lv4(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(4) && gabu_garu_me_vb(d)
}
fn assembly_lv3(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(3) && gabu_garu_me_vb(d)
}

/// box1 `[On Play]`/`[When Digivolving]`: trash any 4 opponent digivolution cards (step 1),
/// then — on the board as it stands after the trash — return 1 opponent Digimon with a
/// digivolution-card count ≤ this Digimon's to the deck bottom (mandatory; no qualifying
/// Digimon fizzles the return).
fn trash_four_then_bottom_return(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    let trash = trash_any_n_dv_under_opponent(ctx, 4, &TRASH_PICK)?;
    if trash.is_empty() {
        // Nothing to trash: the "Then" clause reads the board as it already is.
        return bottom_return_le_mine(ctx);
    }
    Ok(Outcome::then_sequence(trash, |ctx, _applied| {
        bottom_return_le_mine(ctx)
    }))
}

/// "Then, return 1 of your opponent's Digimon with as many or fewer digivolution cards as this
/// Digimon to the bottom of the deck." — both counts read live (§15-8-3-7), so a host whose
/// trash was blocked still counts every card it kept.
fn bottom_return_le_mine(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mine = digivolution_card_count(ctx.game, me);
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|i| digivolution_card_count(ctx.game, i) <= mine)
        .collect();
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: iid.clone(),
                top: false,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// box2 `[All Turns][OPT]`: when ANY Digimon are played or digivolve (either player, own play /
/// being-digivolved-into included — Q6781), 1 opponent Digimon can't suspend until their turn
/// ends (mandatory pick).
fn any_played_or_digivolved(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let Some(iid) = ctx
        .pick_from_iids_prompt(opps, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-035",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::ME,
        crate::TypeTrait::VB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
        // [Special Digivolution Condition] Lv.5 w/[Garurumon] in name or w/[ME]/[VB]: Cost 3.
        DigivolveReq {
            name: Some("ガルルモン"),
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
        DigivolveReq {
            traits: &["VB"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue/black Lv.5 + purple/yellow Lv.5: Cost 0 — the colour-set pair
    // {B,Bk}×{P,Y} enumerated as 4 combos (the EX9-045 idiom).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            cost: 0,
        },
    ],
    // [Special Play Condition] Assembly -6: Lv.5 × Lv.4 × Lv.3, all specified (Q6780).
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: assembly_lv5,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: assembly_lv4,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: assembly_lv3,
                count: 1,
            },
        ]),
        distinct_names: false,
    }),
    properties: &[Property::Evade, Property::Decode { spec: &DEC }],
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
                "[On Play] [When Digivolving] Trash any 4 digivolution cards from your opponent's Digimon. Then, return 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck.",
                "【登場時】【進化時】相手のデジモンの進化元を選んで4枚破棄する。その後、このデジモンの進化元枚数以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】選擇並廢除4張對方數碼寶貝的進化元卡。之後，將對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】选择并丢弃对方数码宝贝的4张进化源。此后，将对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon are played or digivolve, 1 of your opponent's Digimon can't suspend until their turn ends.",
                "【お互いのターン】[ターン1回]デジモンが登場/進化したとき、相手のターン終了まで、相手のデジモン1体はレストできない。",
                "【雙方回合】［每回合1次］數碼寶貝登場/進化時，在對方回合結束前，對方1隻數碼寶貝無法休息。",
                "【双方的回合】[每回合1次]当数码宝贝登场/进化时，直到对方的回合结束为止，对方的1只数码宝贝无法转换为休息状态。",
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
                run: |ctx| trash_four_then_bottom_return(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_four_then_bottom_return(ctx),
            },
        ),
        Effect::new(
            When::AnyPlayedOrAnyDigivolved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| any_played_or_digivolved(ctx),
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

    static FILL: CardDef = CardDef {
        number: "T-FILL35",
        name: "T-FILL35",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL35",
        name: "T-SMALL35",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG7: CardDef = CardDef {
        number: "T-BIG7",
        name: "T-BIG7",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A "Garurumon"-named Lv.5 — the name-contains SDC source.
    static GARU5: CardDef = CardDef {
        number: "T-GARU5",
        name: "ガルルモン Test",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &SMALL, &BIG7, &GARU5])
    }

    // box1 on a hard play: only 3 opponent digivolution cards exist → all 3 trashed; the
    // stripped host (post 0 ≤ my 0) is a candidate and returns to the deck bottom.
    #[test]
    fn on_play_trashes_dv_cards_then_returns_stripped_host() {
        let reg = registry();
        let mut g = game();
        g.memory = 12;
        g.players[0].hand = vec!["EX12-035".into()];
        g.players[1].battle = vec![
            inst(10, &["T-FILL35", "T-FILL35", "T-FILL35", "T-BIG7"]), // 3 under-cards
            inst(11, &["T-SMALL35"]),                                  // 0 under-cards
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                _ if label == Some(RETURN_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                _ if label == Some(RESTRICT_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL35")
                .count(),
            3,
            "all 3 available digivolution cards were trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the stripped host (0 ≤ 0 digivolution cards) was returned"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-BIG7"),
            "…to the BOTTOM of its owner's deck"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play], with an
    // opponent host that has VISIBLE (non-facedown) digivolution cards so the trash-then-return
    // half actually produces ops (the existing `self_digivolve_triggers_box2` test only proves
    // Q6781's box2 fires; its opponent host was all-facedown so box1 itself stayed silent).
    #[test]
    fn when_digivolving_trashes_dv_cards_then_returns_stripped_host() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-GARU5"])); // Lv.5 "Garurumon" name — the SDC line
        g.players[0].hand = vec!["EX12-035".into()];
        g.players[0].deck = vec!["T-FILL35".into(); 2];
        g.players[1].battle = vec![
            inst(10, &["T-FILL35", "T-FILL35", "T-FILL35", "T-BIG7"]), // 3 under-cards
            inst(11, &["T-SMALL35"]),                                  // 0 under-cards
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                _ if label == Some(RETURN_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                _ if label == Some(RESTRICT_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3 - 3, "the [Garurumon]-name SDC line costs 3");
        assert_eq!(
            c.players[1]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL35")
                .count(),
            3,
            "all 3 available digivolution cards were trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the stripped host (0 ≤ 1 digivolution cards) was returned"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-BIG7"),
            "…to the BOTTOM of its owner's deck"
        );
    }

    // The step-1 trash is BLOCKED (the host's stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it still holds its 3 digivolution cards when
    // the "Then" resolves. The continuation reads the real board: the shielded host is NOT a
    // "≤ this Digimon's count" candidate; only the genuinely bare Digimon is offered.
    #[test]
    fn blocked_trash_leaves_the_host_out_of_the_return_pool() {
        let reg = registry();
        let mut g = game();
        g.memory = 12;
        g.players[0].hand = vec!["EX12-035".into()];
        let mut shielded = inst(10, &["T-FILL35", "T-FILL35", "T-FILL35", "T-BIG7"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle = vec![shielded, inst(11, &["T-SMALL35"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut return_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChooseDigimon { options, .. }
                    if label == Some(RETURN_PICK.text().clone()) =>
                {
                    return_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                // box2 (Q6781, fired by this card's own play): whichever opponent Digimon
                // remains.
                DecisionKind::ChooseDigimon { options, .. }
                    if label == Some(RESTRICT_PICK.text().clone()) =>
                {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            return_options,
            Some(vec![11]),
            "the shielded host (still 3 > 0) is not offered; only the bare one is"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(4),
            "the trash was blocked — every digivolution card is still there"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the genuinely bare Digimon was returned"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "nothing was trashed by the blocked step 1"
        );
    }

    // box2 fires on the OPPONENT's play too ([All Turns], any player).
    #[test]
    fn opponent_play_triggers_the_suspend_restriction() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10; // p0-axis: memory sits on the TURN PLAYER p1's side
        g.players[0].battle.push(inst(1, &["EX12-035"]));
        g.players[1].battle.push(inst(10, &["T-BIG7"]));
        g.players[1].hand = vec!["T-SMALL35".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let target = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            target
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "1 opponent Digimon can't suspend until their turn ends"
        );
    }

    // Q6781: digivolving INTO this card triggers its own box2. The opponent's Digimon carries
    // six FACE-DOWN digivolution cards: box1's pick shows them as card backs and takes 4, the
    // 2 left keep it above my 1, so the return fizzles and the restriction pick follows.
    #[test]
    fn self_digivolve_triggers_box2() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-GARU5"]));
        g.players[0].hand = vec!["EX12-035".into()];
        g.players[0].deck = vec!["T-FILL35".into(); 2];
        let mut hidden = inst(10, &["T-BIG7"]);
        hidden.set_facedown_digivolution(vec!["T-FILL35".into(); 6]);
        g.players[1].battle.push(hidden);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { hidden, .. } => {
                    assert_eq!(hidden, vec![true; 6], "the opponent sees six card backs");
                    e.answer_choice(Answer::Indices(vec![0, 1, 2, 3]))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3 - 3, "the [Garurumon]-name SDC line costs 3");
        assert_eq!(
            c.players[1].trash.len(),
            4,
            "four face-down cards were trashed"
        );
        let target = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            target
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "Q6781: the digivolve into this card fired its own [All Turns] box"
        );
    }

    #[test]
    fn static_shape_lines_dna_assembly_decode() {
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "two §4-24 colour lines + three SDC alternative lines"
        );
        assert_eq!(CARD.dna.len(), 4, "the {{B,Bk}}×{{P,Y}} colour-set combos");
        let asm = CARD.assembly.as_ref().expect("assembly");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 6);
        assert_eq!(slots.len(), 3, "Lv.5 × Lv.4 × Lv.3");
        // Q6780: each slot carries the full name/trait spec.
        static GABU3: CardDef = CardDef {
            number: "T-GB3",
            name: "ガブモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static PLAIN3: CardDef = CardDef {
            number: "T-PL3",
            name: "T-PL3",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        assert!(assembly_lv3(LiveCard::loose(&GABU3)));
        assert!(
            !assembly_lv3(LiveCard::loose(&PLAIN3)),
            "an unspecified Lv.3 fails its slot"
        );
        assert!(
            !assembly_lv5(LiveCard::loose(&GABU3)),
            "a Lv.3 can't fill the Lv.5 slot"
        );
        // The ＜Decode＞ spec: Lv.≤5 + the NEW-8 pred.
        assert!(DEC.matches(&GABU3));
        assert!(DEC.matches(&GARU5), "Lv.5 [Garurumon] name qualifies");
        assert!(
            !DEC.matches(&CARD),
            "MetalGarurumon itself is Lv.6 — over the cap"
        );
        assert!(CARD.properties.contains(&Property::Evade));
    }
}
