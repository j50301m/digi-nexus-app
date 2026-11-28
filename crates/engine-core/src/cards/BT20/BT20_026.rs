//! BT20-026 MegaSeadramon (X Antibody)（メガシードラモンX抗体） — Digimon / Blue / Lv.5 / DP 8000 / play cost 8 / Ultimate /
//!   Data / [Aquatic]/[X Antibody].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] [MegaSeadramon]: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the bottom of
//!     the deck. Then, if [MegaSeadramon] or [X Antibody] is in this Digimon's digivolution cards, 1 of
//!     your opponent's Digimon can't suspend until the end of their turn.
//! [Inherited]
//!   [Your Turn] This Digimon's attack target can't change.
//! [Security] (none)
//!
//! Rules: §2-3-1-2 exact-name matching; §11-2-7-2/3; Q2280/Q6081.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_026::RETURN_PICK;
use crate::decision::prompt::catalog::bt20_026::SUSPEND_LOCK_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Step 1 — "Return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck."
    if let Some(target) = ctx
        .pick_from_iids_prompt(
            ctx.all_digimons(Filter::opponent_digimon().max_level(4)),
            1,
            1,
            &RETURN_PICK,
        )?
        .first()
        .cloned()
    {
        ops.push(Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        });
    }
    if ops.is_empty() {
        lock_digimon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock_digimon(ctx)))
    }
}

fn lock_digimon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(ops_or_nothing(ops));
    };
    let qualifies =
        name_in_under_cards(
            ctx,
            me.clone(),
            &crate::card_query::catalog::bt20_026::NAME_EXACT_1,
        ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt20_026::NAME_EXACT_2);
    if !qualifies {
        return Ok(ops_or_nothing(ops));
    }
    // "1 of your opponent's Digimon can't suspend until the end of their turn." A mandatory pick.
    if let Some(iid) = ctx
        .pick_from_iids_prompt(
            ctx.all_digimons(Filter::opponent_digimon()),
            1,
            1,
            &SUSPEND_LOCK_PICK,
        )?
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
}

pub static CARD: CardDef = CardDef {
    number: "BT20-026",
    name: "メガシードラモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [MegaSeadramon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("メガシードラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck. Then, if [MegaSeadramon] or [X Antibody] is in this Digimon's digivolution cards, 1 of your opponent's Digimon can't suspend until the end of their turn.",
            "【登場時】【進化時】Lv.4以下の相手のデジモン1体をデッキの下に戻す。その後、このデジモンの進化元に「メガシードラモン」/「X抗体」があるなら、相手のターン終了まで、相手のデジモン1体はレストできない。",
            "【登場時】【進化時】將對方1隻Lv.4以下的數碼寶貝放回卡組下面。之後，若此數碼寶貝的進化元中有「超海龍獸」/「X抗體」，在對方回合結束前，對方1隻數碼寶貝無法休息。",
            "【登场时】【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。此后，若此数码宝贝的进化源中存在“百万海龙兽”/“X抗体”，则直到对方的回合结束为止，对方的1只数码宝贝无法转换为休息状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // a [MegaSeadramon] Lv.4 source (the special line + the under-card name gate).
    static MEGA4: CardDef = CardDef {
        number: "T-M4",
        name: "メガシードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // a plain blue Lv.4 (printed line) with NO qualifying name under it.
    // Carries the [X-Antibody] TRAIT on purpose while its NAME matches neither bracket:
    // that is what makes the "gate stays shut" assertions below discriminate a name read
    // from a trait read (Q1827) instead of merely proving "nothing qualifying is here".
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FOE_LV3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_LV5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] from a [MegaSeadramon]: return the ≤Lv4 opp to deck bottom, then lock 1 opp
    // from suspending (the qualifying under-card is present).
    #[test]
    fn returns_le4_then_suspend_lock_with_qualifying_undercard() {
        let reg = Registry::new(vec![&CARD, &MEGA4, &FOE_LV3, &FOE_LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-M4"])); // source → becomes the qualifying under-card
        g.players[0].hand = vec!["BT20-026".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-F3"])); // Lv.3 — returnable
        g.players[1].battle.push(inst(11, &["T-F5"])); // Lv.5 — the suspend-lock target
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_suspend_step = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == SUSPEND_LOCK_PICK.en);
            r = match d.kind.selection_kind().clone() {
                // The [MegaSeadramon] source matches BOTH the printed blue-Lv.4 line and the
                // special [MegaSeadramon] cost-0 line → the engine asks which line to use.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_suspend_step {
                        assert_eq!(options, vec![11]);
                        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                        assert_eq!(
                            e.game().players[1].deck.first().map(|card| card.as_str()),
                            Some("T-F3")
                        );
                    }
                    // step 1 (RETURN_PICK) → the only ≤Lv4 (iid 10); step 2 (SUSPEND_LOCK_PICK) →
                    // the remaining Lv.5 (iid 11), which survives step 1's return.
                    let pick = if is_suspend_step { 11 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 opp returned"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "returned to deck bottom"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the remaining opp can't suspend (qualifying under-card present)"
        );
    }

    // box0 [On Play] (same body as box1): return the ≤Lv4 opp. Played directly from hand (no
    // digivolution cards yet) → step 2's "if" fails.
    #[test]
    fn on_play_returns_le4_no_undercard() {
        let reg = Registry::new(vec![&CARD, &FOE_LV3, &FOE_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-026".into()];
        g.players[1].battle.push(inst(10, &["T-F3"])); // Lv.3 — returnable
        g.players[1].battle.push(inst(11, &["T-F5"])); // Lv.5 — not a target (>Lv4)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10) && !options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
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
            "Lv.3 opp returned"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "no digivolution cards ⇒ no suspend lock"
        );
    }

    // No qualifying under-card → step 1 returns, but step 2 (suspend lock) does NOT run.
    #[test]
    fn no_suspend_lock_without_qualifying_undercard() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &FOE_LV3, &FOE_LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"])); // plain blue Lv.4 → no qualifying name
        g.players[0].hand = vec!["BT20-026".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-F3"]));
        g.players[1].battle.push(inst(11, &["T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        // Q1827: a trait must not open the second pick.
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            digimon_picks, 1,
            "only step 1's return-pick may be asked — a second Digimon pick means the step-2 gate \
             opened on the [X-Antibody] TRAIT"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 opp still returned"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "no suspend lock without a qualifying under-card"
        );
    }

    // Inherited [Your Turn] attack-target lock, active only on the controller's turn.
    #[test]
    fn inherited_attack_target_lock_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-026", "T-TOP"]));
        g.turn = 0;
        crate::persistent_test_support::assert_block_prevented(&g, &reg, 1, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
        );
    }

    // X-Antibody trait + [MegaSeadramon] alias + special line.
    #[test]
    fn alias_trait_and_special_line() {
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        // The printed face carries no 〈ルール〉名称:「MegaSeadramon」としても扱う line, so the
        // "(X Antibody)" suffix does NOT make this card also named [MegaSeadramon] — §2-3-1-4 covers
        // only ACE. The two reads stay split, which is exactly why this card's own special
        // digivolution line has to exclude the X-Antibody form by TRAIT: a name-CONTAINS
        // read still catches it.
        assert!(!crate::test_name_is(&CARD, "メガシードラモン"));
        assert!(crate::test_name_contains(&CARD, "メガシードラモン"));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("メガシードラモン") && r.cost == 0)
        );
    }
}
