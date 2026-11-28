//! BT16-022 Mantaraymon（マンタレイモン） — Digimon / Blue,Yellow / Lv.4 / DP 5000 / play 5 /
//!   digivolve Blue,Yellow 3 from Lv.3 (cost 3) / Armor Form / Free / [Aquatic].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Patamon]: Cost 2
//!   ＜Armor Purge＞
//!   [When Attacking] Trash any 1 digivolution card of 1 of your opponent's Digimon. Then, 1 of their
//!     Digimon with no digivolution cards gains ＜Security A. -1＞ until the end of their turn.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_022::SECA_PICK;
use crate::decision::prompt::catalog::bt16_022::TARGET_PICK;

fn when_attacking(ctx: &Ctx) -> RunResult {
    // "Trash any 1 digivolution card of 1 of your opponent's Digimon" — Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    // (§1-3-2 do-what-you-can.)
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TARGET_PICK)?
        .into_iter()
        .next()
    else {
        // Nothing to trash: the "then" is judged on the board as it stands.
        return then_seca_minus_one(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashChosenDigivolution {
            iid: target,
            count: Declared::Fixed(1),
            digiburst: false,
            selected: None,
        }],
        // The "then" reads the POST-trash board: a Digimon whose last digivolution card just went
        // qualifies; one whose trash was blocked still has it and does not.
        |ctx, _applied| then_seca_minus_one(ctx),
    ))
}

/// "Then, 1 of their Digimon with no digivolution cards gains ＜Security A. -1＞ until the end of
/// their turn." — read on the current board (after the trash, a Digimon dropped to 0 digivolution
/// cards qualifies).
fn then_seca_minus_one(ctx: &Ctx) -> RunResult {
    let no_dv_cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(no_dv_cands, 1, 1, &SECA_PICK)?
            .into_iter()
            .next()
        {
            Some(target) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(-1),
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT16-022",
    name: "マンタレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Patamon]: Cost 2 (exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("パタモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trash any 1 digivolution card of 1 of your opponent's Digimon. Then, 1 of their Digimon with no digivolution cards gains ＜Security A. -1＞ until the end of their turn.",
            "【アタック時】相手のデジモン1体の進化元を選んで1枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン1体に≪Sアタック-1≫を与える。",
            "【攻擊時】選擇並廢除1張對方1隻數碼寶貝的進化元卡。之後，在對方回合結束前，造成對方1隻未持有進化元的數碼寶貝《S攻擊-1》。",
            "【攻击时】选择并丢弃对方1只数码宝贝的1张进化源。此后，直到对方的回合结束为止，给与对方1只没有进化源的数码宝贝《安防攻击-1》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BARE: CardDef = CardDef {
        number: "T-OBARE",
        name: "OppBare",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC_FILLER: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: trash a chosen digivolution card of an opponent, then a no-digivolution
    // opponent gains ＜Security A. -1＞.
    #[test]
    fn when_attacking_trashes_and_grants_seca_minus_1() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &OPP_BARE, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-022"], false)); // Mantaraymon attacker
        g.players[1]
            .battle
            .push(inst(20, &["T-OUND", "T-OTOP"], false)); // 1 digivolution card
        g.players[1].battle.push(inst(21, &["T-OBARE"], true)); // a no-digivolution opp (suspended)
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut trash_target_picked = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // 1) target Digimon for the trash (the bare 21 is offered too, Q2007; 20 holds
                //    the card).
                DecisionKind::ChooseDigimon { options, .. }
                    if !trash_target_picked && options.contains(&20) =>
                {
                    trash_target_picked = true;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // 2) which under-card of iid 20 to trash.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // 3) ＜Security A. -1＞ recipient (iid 21, and iid 20 now also qualifies).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![21])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let opp20 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp 20");
        assert!(
            !opp20.stack().iter().any(|x| x == "T-OUND"),
            "the chosen digivolution card was trashed"
        );
        assert!(
            crate::has_keyword(c, &reg, 21, Property::SecurityAttack(-1)),
            "the no-digivolution opponent gained ＜Security A. -1＞"
        );
    }

    // §B-3a: the target's ONLY digivolution card is trashed by step 1, so on the post-trash
    // board it has none — the continuation offers it for ＜Security A. -1＞ (it is the ONLY candidate
    // here) and it gains the keyword.
    #[test]
    fn the_just_stripped_target_gains_seca_minus_1() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-022"], false));
        g.players[1]
            .battle
            .push(inst(20, &["T-OUND", "T-OTOP"], false)); // exactly 1 digivolution card
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut seca_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(&SECA_PICK) =>
                {
                    seca_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(
            seca_options,
            Some(vec![20]),
            "the just-stripped target is offered (post-trash board)"
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-1)),
            "…and gained ＜Security A. -1＞"
        );
    }

    // The trash is BLOCKED (the target's stacked cards can't be trashed by the opponent's
    // effects — BT21-060 / Q4563), so it still has its digivolution card when the "then" resolves:
    // it is NOT offered; only the genuinely bare Digimon is.
    #[test]
    fn blocked_trash_leaves_the_target_out_of_the_seca_pool() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &OPP_BARE, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-022"], false));
        let mut shielded = inst(20, &["T-OUND", "T-OTOP"], false);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(21, &["T-OBARE"], true));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut seca_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(&SECA_PICK) =>
                {
                    seca_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let opp20 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp 20");
        assert_eq!(opp20.stack().len(), 2, "the trash was blocked");
        assert_eq!(
            seca_options,
            Some(vec![21]),
            "only the genuinely bare Digimon is offered — not the shielded one"
        );
        assert!(!crate::has_keyword(
            c,
            &reg,
            20,
            Property::SecurityAttack(-1)
        ));
        assert!(crate::has_keyword(
            c,
            &reg,
            21,
            Property::SecurityAttack(-1)
        ));
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("パタモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 2);
    }
}
