//! ST23-09 Atratusmon（アトラタスモン） — Green/Black Digimon (DUAL), Lv.6, DP 12000, Option use cost 5, Mega,
//! [Mutant]/[Glowing Dawn]/[BEATBREAK], Data, rarity SR.
//! Digivolve: Green Lv.5: Cost 4 / Black Lv.5: Cost 4
//!            [Special Digivolution Condition] [Digivolve] Lv.5 w/[Glowing Dawn] trait: Cost 3
//! Effect: ＜Security A. +1＞ ＜Reboot＞ ＜Blocker＞
//!         [When Digivolving] [When Attacking] [Once Per Turn] Your opponent's Digimon
//!         effects don't affect this Digimon until their turn ends. Then, delete 1 of your
//!         opponent's Digimon with the lowest DP.
//!         [DUAL Effect] ＜Use Req. ([BEATBREAK] trait)＞ (Specified cards let you ignore
//!         color requirements.) [Main] Suspend 1 of your opponent's Digimon. Then, return 1
//!         of your opponent's suspended Digimon with the highest DP to the bottom of the deck.
//!         [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may
//!         digivolve into this card without paying the cost.)
//! (ja) ≪Sアタック+1≫≪再起動≫≪ブロッカー≫
//!      【進化時】【アタック時】[ターン1回]相手のターン終了まで、このデジモンは相手のデジモンの
//!      効果を受けない。その後、最もDPの低い相手のデジモン1体を消滅させる。
//!      [デュアル効果] ≪使用条件《特徴「ビートブレイク」》≫【メイン】相手のデジモン1体をレスト
//!      させる。その後、最もDPの高いレスト状態の相手のデジモン1体をデッキの下に戻す。
//!      [デュアルルール] ≪アーツ進化≫
//! Inherited / Security: (none)
//!
//! DUAL cards have no play cost; the numeric cost belongs only to the Option side.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_09::BOUNCE_PICK;
use crate::decision::prompt::catalog::st23_09::DELETE_PICK;
use crate::decision::prompt::catalog::st23_09::SUSPEND_PICK;

// Digimon-side box — `[When Digivolving] [When Attacking] [Once Per Turn]`: self-immunity
// to the opponent's Digimon effects until their turn ends, then delete the opponent's
// lowest-DP Digimon. The grant is unconditional, so the OPT key burns on every fire.
fn immunity_then_delete_lowest(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantImmunity {
            targets: vec![self_iid],
            immunity: Immunity::OpponentDigimonEffects,
            duration: until_their_turn_end(ctx),
        }],
        |ctx, _| delete_after_immunity(ctx),
    ))
}

fn delete_after_immunity(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, delete 1 of your opponent's Digimon with the lowest DP." — mandatory; lowest =
    // current EFFECTIVE DP (§2-5), a tie is a real pick; no opponent Digimon → skipped.
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|i| ctx.dp(i)));
    if min_dp.exists() {
        let ties: Vec<Iid> = opps.into_iter().filter(|i| ctx.dp(i) == min_dp).collect();
        if let Some(target) = ctx
            .pick_from_iids_prompt(ties, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Delete { iid: target });
        }
    }
    Ok(Outcome::Sequence(ops))
}

// DUAL Option side `[Main]` — suspend 1 opponent Digimon, then return their highest-DP
// suspended Digimon to the deck bottom (read on the board the suspend produced).
fn suspend_then_bounce_highest(ctx: &Ctx) -> RunResult {
    // Step 1 — mandatory "Suspend 1 of your opponent's Digimon": §1-3-3 only an unsuspended
    // one can transition to suspended; none unsuspended → the step is skipped (an empty
    // candidate set auto-resolves to "nothing", no prompt).
    let unsuspended = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    let Some(target) = ctx
        .pick_from_iids_prompt(unsuspended, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return then_bounce_highest_suspended(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        |ctx, _applied| then_bounce_highest_suspended(ctx),
    ))
}

/// "Then, return 1 of their suspended Digimon with the highest DP to the bottom of the deck." — the
/// pool is read on the board AFTER the suspend (§15-8-3-7), so a Digimon this effect really
/// suspended is in it and one whose suspend was blocked is not. Highest = current EFFECTIVE DP
/// (§2-5); a tie is a real pick; an empty pool skips the step.
fn then_bounce_highest_suspended(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    let max_dp = CardNumber::highest(pool.iter().map(|i| ctx.dp(i)));
    if !max_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let ties: Vec<Iid> = pool.into_iter().filter(|i| ctx.dp(i) == max_dp).collect();
    Ok(
        match ctx.pick_from_iids_prompt(ties, 1, 1, &BOUNCE_PICK)?.first() {
            Some(target) => Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: target.clone(),
                top: false,
            }]),
            None => Outcome::Nothing,
        },
    )
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    beatbreak(card, &crate::card_query::catalog::st23_09::TRAIT_EXACT_1)
}

pub static CARD: CardDef = CardDef {
    number: "ST23-09",
    name: "アトラタスモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        DigivolveReq {
            colors: &[Color::Black],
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
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::MUTANT,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    properties: &[
        Property::SecurityAttack(1),
        Property::Reboot,
        Property::Blocker,
        Property::ArtsDigivolve,
    ],
    dual: Some(DualSide {
        name: "エクリプスインパクト",
        colors: &[Color::Green],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend_then_bounce_highest(ctx),
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Your opponent's Digimon effects don't affect this Digimon until their turn ends. Then, delete 1 of your opponent's Digimon with the lowest DP.",
                "【進化時】【アタック時】[ターン1回]相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。その後、最もDPの低い相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。之後，消滅對方1隻DP值最低的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。此后，消灭对方1只DP最低的数码宝贝。\n选项：月蚀冲击\n\n《使用条件《特征“觉醒节拍”》》（我方存在指定的卡牌也可以无视颜色条件）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Suspend 1 of your opponent's Digimon. Then, return 1 of your opponent's suspended Digimon with the highest DP to the bottom of the deck.",
                "【メイン】相手のデジモン1体をレストさせる。その後、最もDPの高いレスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【主要】使對方1隻數碼寶貝休息。之後，將對方1隻DP值最高休息狀態的數碼寶貝放回卡組下面。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除）",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，将对方1只DP最高的休息状态数码宝贝放回到其卡组下方。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDigivolvingOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| immunity_then_delete_lowest(ctx),
        },
    )],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.5 with [Glowing Dawn] + [BEATBREAK]: matches ONLY the trait line (neither
    // green nor black), doubles as the ＜Use Req.＞ waiver source and the arts target.
    static GD5: CardDef = CardDef {
        number: "T-GD5",
        name: "GDFivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::GLOWING_DAWN, crate::TypeTrait::BEATBREAK],
        ..CardDef::EMPTY
    };
    // A red [BEATBREAK] Tamer — the ＜Use Req.＞ waiver source that is NOT a digivolve source.
    static BB_TAMER: CardDef = CardDef {
        number: "T-BB",
        name: "Beattamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::BEATBREAK],
        ..CardDef::EMPTY
    };
    static GREEN_D: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static BLACK_D: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-FE3",
        name: "Foemon 3000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-FE6",
        name: "Foemon 6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE8: CardDef = CardDef {
        number: "T-FE8",
        name: "Foemon 8000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // An opponent Digimon whose [Main] deletes iid 1 (Atratusmon) — the immunity probe.
    static DELETER: CardDef = CardDef {
        number: "T-DELR",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A Tamer security filler: a checked/trashed one neither battles nor fires [Security].
    static TFILL: CardDef = CardDef {
        number: "T-TFL",
        name: "Tamerfill",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &GD5, &BB_TAMER, &GREEN_D, &BLACK_D, &FOE3, &FOE6, &FOE8, &DELETER, &TFILL,
            &FILL,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    fn immune(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::collect_modifiers(g, reg, iid)
            .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
    }

    // The trait line: a YELLOW Lv.5 w/[Glowing Dawn] digivolves for 3 (neither standard
    // colour line matches). The A7 box fires: immunity granted + the lowest deleted; the
    // SAME-turn attack must NOT fire it again (one OPT key across both halves).
    #[test]
    fn trait_line_digivolve_costs_3_and_box_fires_once_across_attack() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GD5"], false));
        g.players[0].hand = vec!["ST23-09".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle = vec![inst(5, &["T-FE3"], false), inst(6, &["T-FE6"], false)];
        g.players[1].security = vec![SecCard::down("T-TFL".into()), SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert!(immune(e.game(), &reg, 1));
        // The mandatory lowest-DP delete: the lone 3000 is a forced-confirm pick.
        match e.decision().expect("delete pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![5]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [Glowing Dawn] trait line costs 3");
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![6],
            "the lowest-DP Digimon was deleted"
        );
        assert!(immune(c, &reg, 1), "the self-immunity was granted");
        // The attack half the same turn: the OPT is spent → no second delete pick pauses.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no decision — the box's OPT key burned at the digivolve"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the remaining Digimon was NOT deleted by a second fire"
        );
        assert!(
            c.players[1].security.is_empty(),
            "＜Security A. +1＞ checked 2 security cards"
        );
    }

    // The immunity scope + duration: an opponent DIGIMON's effect can't delete Atratusmon
    // during their next turn ("until their turn ends"); one full turn cycle later the grant
    // has expired and the same effect deletes it.
    #[test]
    fn immunity_blocks_opponent_digimon_effect_until_their_turn_end() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GD5"], false));
        g.players[0].hand = vec!["ST23-09".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6];
        // The fodder (3000) soaks the mandatory lowest-delete; the deleter (6000) survives.
        g.players[1].battle = vec![inst(5, &["T-FE3"], false), inst(6, &["T-DELR"], false)];
        g.players[1].deck = vec!["T-FILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        // p1's turn: the opponent Digimon's [Main] deletion is a no-op against the immunity.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().turn, 1);
        assert_eq!(e.act(Action::ActivateMain { iid: 6 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "immune: the opponent Digimon's effect doesn't affect this Digimon"
        );
        // Their turn ended → the grant expired; the SAME effect now deletes it.
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p1 → p0
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p0 → p1
        assert_eq!(e.act(Action::ActivateMain { iid: 6 }), StepResult::Idle);
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the immunity lapsed at the end of their turn"
        );
    }

    // The DUAL Option side (use cost 5) + C-2: the highest-DP "suspended" pool includes the
    // Digimon step 1 actually suspended — the just-suspended 8000 outranks the
    // already-suspended 6000 and is bounced to the deck bottom.
    #[test]
    fn dual_use_pays_5_and_bounces_highest_including_just_suspended() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BB"], false)); // ＜Use Req.＞ waiver source
        g.players[0].hand = vec!["ST23-09".into()];
        g.players[1].battle = vec![
            inst(5, &["T-FE8"], false), // unsuspended 8000 → suspended by step 1
            inst(6, &["T-FE6"], true),  // already suspended 6000
            inst(7, &["T-FE3"], false), // unsuspended 3000 — in NEITHER pick after step 1
        ];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut bounce_options = None;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&SUSPEND_PICK) =>
                {
                    assert_eq!(options, vec![5, 7], "only the unsuspended are suspendable");
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&BOUNCE_PICK) =>
                {
                    bounce_options = Some(options);
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(
            bounce_options,
            Some(vec![5]),
            "C-2: the just-suspended 8000 IS the (unique) highest of the post-suspend pool"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "the Option side pays use_cost 5");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the just-suspended Digimon was returned"
        );
        assert_eq!(
            c.players[1].deck,
            vec!["T-FE8".to_string(), "T-FILL".to_string()],
            "to the BOTTOM of its owner's deck"
        );
        assert_eq!(c.players[0].trash, vec!["ST23-09".to_string()], "§9-1-5");
        // The DUAL card's trip to the trash is a logged fact (its face is a Digimon — a
        // silent vanish reads as "my Digimon died"). Revert the Moved emit → this fails.
        assert!(
            e.events().iter().any(|x| matches!(
                x,
                ClientEvent::Moved { player: 0, to: Zone::Trash, cards, .. }
                    if cards == &vec![Some("ST23-09".to_string())]
            )),
            "expected a Moved(→Trash) line for the used DUAL card"
        );
    }

    // ＜Arts Digivolve＞ (§4-20): after the use, instead of the trash, a Lv.5 [Glowing Dawn]
    // field card digivolves into this card for free — and its [When Digivolving] (the A7
    // box) fires off the arts digivolve.
    #[test]
    fn arts_digivolve_overwrites_the_trash_onto_a_gd_lv5() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GD5"], false)); // waiver source AND arts target
        g.players[0].hand = vec!["ST23-09".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // No opponent Digimon → both [Main] steps skip silently; the only pause is the
        // optional §18-2-2 arts-source pick.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        // The pick must explain itself: keyword-titled, labeled, and naming the DUAL card
        // as its source (a bare "choose a target" shipped here once — never again).
        let prompt = e
            .decision()
            .expect("arts-source pick pending")
            .prompt
            .clone();
        assert_eq!(prompt.intent, PickIntent::ArtsDigivolve);
        assert!(prompt.label.is_some(), "arts pick carries its label");
        assert_eq!(prompt.source.as_deref(), Some("ST23-09"));
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-GD5".to_string(), "ST23-09".to_string()],
            "the arts digivolve stacked the used card on top for free"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "§4-20 overwrote the §9-1-5 trash"
        );
        assert_eq!(c.memory, 10 - 5, "the use cost 5 was still paid");
        assert!(
            immune(c, &reg, 1),
            "[When Digivolving] fired off the arts digivolve (the A7 box granted immunity)"
        );
    }

    // §4-22 checks only the Option face color unless its use requirement waives it.
    #[test]
    fn use_requires_beatbreak_waiver_or_option_face_colour() {
        let reg = registry();
        let usable = |field: &[&str]| {
            let mut g = base_game();
            for (k, &c) in field.iter().enumerate() {
                g.players[0]
                    .battle
                    .push(inst(10 + k as crate::Iid, &[c], false));
            }
            g.players[0].hand = vec!["ST23-09".into()];
            legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| {
                    matches!(
                        a,
                        Action::UseOption {
                            player: 0,
                            hand_idx: 0,
                        }
                    )
                })
        };
        assert!(
            usable(&["T-GRN"]),
            "green alone meets the Option face requirement (§4-6-6)"
        );
        assert!(usable(&["T-GRN", "T-BLK"]), "both colours present → usable");
        assert!(
            usable(&["T-BB"]),
            "＜Use Req. ([BEATBREAK] trait)＞ waives the colour requirement (red Tamer only)"
        );
    }
}
