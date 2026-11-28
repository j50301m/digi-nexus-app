//! EX9-005 Negamon（ネガーモン） — Black Digi-Egg, In-Training, Unknown type.
//! Effect: {Breeding} [Main] [Once Per Turn] You may play 1 Digimon card with [Negamon] in its text
//!         from your hand with the play cost reduced by 2. For each [Negamon] in your trash or your
//!         Digimon's digivolution cards, further reduce it by 1. Then, place this Digimon as the
//!         played Digimon's bottom digivolution card.
//!         {Breeding} [All Turns] This Digimon can't digivolve and effects can't delete or trash it.
//! Inherited: [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may
//!            change the attack target to 1 of your Digimon with [Negamon] in its text.
//! Security: (none)
//!
//! Q&A references: Q4744, Q4745.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_005::PLAY_GATE;
use crate::decision::prompt::catalog::ex9_005::PLAY_PICK;
use crate::decision::prompt::catalog::ex9_005::REDIRECT_GATE;
use crate::decision::prompt::catalog::ex9_005::REDIRECT_PICK;

fn breeding_main(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Candidate hand cards: Digimon with [Negamon] in their text (Q4746 broad "in its text").
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex9_005::TEXT_NEGAMON.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        let discount = 2 + count_negamon_named(
            ctx.game,
            ctx.registry,
            p,
            &crate::card_query::catalog::ex9_005::NAME_EXACT_1,
        ) as i32;
        // "the played Digimon" is read off the post-op board (`applied.played`). Forecasting
        // `next_iid` before the play puts THIS Digimon under whichever card enters next when a §15-1-3
        // lock or BT14-017's DP threshold blocks the play.
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index,
                payment: Payment::PrintedCost { discount },
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            move |_ctx, applied| {
                let Some(played_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // blocked play — there is no "played Digimon" to go under
                };
                // "Then, place this Digimon as the played Digimon's bottom digivolution card."
                Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
                    source: me,
                    host: played_iid,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Whether `iid` (a battle Digimon) "has [Negamon] in its text" (Q4746).
fn digimon_has_negamon_text(ctx: &Ctx, iid: Iid) -> bool {
    // §4-23-2: the Digimon's text is its TOP card's own print — a digivolution card's text is
    // that card's. Q2080: a rename changes what the top has in its text.
    top_card_def(ctx.game, ctx.registry, iid)
        .is_some_and(|d| crate::card_query::catalog::ex9_005::TEXT_NEGAMON.matches(&d))
}

fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    // Only an attack against one of YOUR Digimon can be re-aimed to another of your Digimon.
    let Event::Attacking {
        target: AttackTarget::Digimon(_),
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| digimon_has_negamon_text(ctx, iid.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REDIRECT_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &REDIRECT_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-005",
    name: "ネガーモン",
    card_type: CardType::DigiEgg,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Breeding} [Main] [Once Per Turn]",
                "{育成}【メイン】[ターンに1回]",
                "｛育成｝【主要】［每回合1次］",
                "{养成}【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "{Breeding} [Main] [Once Per Turn] You may play 1 Digimon card with [Negamon] in its text from your hand with the play cost reduced by 2. For each [Negamon] in your trash or your Digimon's digivolution cards, further reduce it by 1. Then, place this Digimon as the played Digimon's bottom digivolution card.",
                "{育成}【メイン】[ターンに1回]自分の手札から、「ネガーモン」の記述があるデジモンカード1枚を支払う登場コスト-2で登場できる。自分のトラッシュかデジモンの進化元にある「ネガーモン」1枚ごとに、この効果のコスト軽減数値-1。その後、このデジモンを登場したデジモンの進化元の下に置く。",
                "｛育成｝【主要】［每回合1次］從我方手牌中，1張有記載「負面獸」的數碼寶貝卡耗費登場消耗值-2即可登場。我方廢卡區或數碼寶貝的進化元每有1張「負面獸」，此效果的消耗值減輕數值-1。之後，將此數碼寶貝放置在登場的數碼寶貝的進化元下面。",
                "{养成}【主要】[每回合1次]可以从我方的手牌中，以需支付的登场费用-2登场1张记述有“负面兽”的数码宝贝卡牌。我方废弃区中或我方数码宝贝的进化源中每有1张“负面兽”，此效果的费用减少数值再-1。此后，将此数码宝贝置于登场数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to 1 of your Digimon with [Negamon] in its text.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を「ネガーモン」の記述がある自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為我方1隻有記載「負面獸」的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只记述有“负面兽”的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| breeding_main(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    // {Breeding}[Main] is legal while Negamon is in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    // {Breeding}[All Turns]: can't digivolve + effects can't delete it (Q4745).
    persistent: &[Persistent {
        active_at: ActiveAt::BreedingTop,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Restrict(Restriction::Digivolve),
                Modifier::Immune(Immunity::DeletionByEffects),
                Modifier::Immune(Immunity::TrashByEffects),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A card with [Negamon] in its TEXT but not in its name. Buried, it must NOT lend the
    /// carrier that text (§4-23-2).
    static TEXT_CARD: CardDef = CardDef {
        number: "EX9-047",
        name: "Zzzmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    use super::*;

    // A [Negamon]-text hand Digimon to play (its text names Negamon via EX9-055 allowlist).
    static NEGA_HAND: CardDef = CardDef {
        number: "EX9-055",
        name: "アバドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Breeding}[Main]: play the [Negamon]-text hand Digimon at reduced cost + place Negamon under it.
    // With 1 [Negamon] card in trash → discount = 2 + 1 = 3.
    #[test]
    fn breeding_main_plays_reduced_and_places_self() {
        let reg = Registry::new(vec![&CARD, &NEGA_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(1, &["EX9-005"]));
        g.players[0].hand = vec!["EX9-055".into()];
        // 1 card NAMED [Negamon] (EX9-005 itself) in trash → +1 reduction (Q4744).
        g.players[0].trash = vec!["EX9-005".into()];
        // {Breeding}[Main] is legal in the breeding area.
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-005".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        // Step 1 is the play; the placement host comes from the play's own report.
        let crate::OutcomeData::ThenSequence { ops, then } = breeding_main(&ctx).expect("no pause")
        else {
            panic!("expected the two-step play-then-place shape");
        };
        assert!(ops.iter().any(|o| matches!(
            o,
            crate::OpData::PlayCardFromZone {
                zone: Zone::Hand,
                index: 0,
                payment: Payment::PrintedCost { discount: 3 },
                ..
            }
        )));
        match then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Played(
                ctx.game.test_reference(40),
            )]),
        )
        .expect("no pause in step 2")
        {
            crate::OutcomeData::Sequence(ops) => assert!(ops.iter().any(|o| matches!(&(o), crate::OpData::PlaceUnderAsDigivolution {
                    source: expected_instance_0,
                    host: expected_instance_1
                } if expected_instance_0.eq(&ctx.game.test_reference(1)) && expected_instance_1.eq(&ctx.game.test_reference(40))))),
            other => panic!("expected the placement, got {other:?}"),
        }
        // Had the play been blocked (a §15-1-3 lock, BT14-017's DP threshold) there is no
        // "played Digimon" — this Digimon must not bury itself under whichever card enters next. A
        // fresh Ctx: the first run consumed the answer cursor.
        let ctx2 = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-005".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::ThenSequence { then, .. } = breeding_main(&ctx2).expect("no pause")
        else {
            panic!("expected the two-step play-then-place shape");
        };
        assert!(
            matches!(
                then(
                    &ctx2,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a blocked play leaves nothing to place this Digimon under"
        );
    }

    /// Ruling ㊱ (round 5, §4-7-9/10): "for each [Negamon] in your trash or your
    /// Digimon's digivolution cards" counts the trash copy and the FACE-UP digivolution copy, but
    /// NOT a FACE-DOWN digivolution card named Negamon — a face-down card under another has no
    /// card information, so "[Negamon]" cannot be answered for it. Discount = 2 + 1 (trash) + 1
    /// (face-up dv) = 3 + 1 = 4, not 5.
    ///
    /// Revert proof: put the face-down term back into `common::count_negamon_named` (the
    /// pre-round-5 `+ i.facedown_digivolution_named_count(registry, "Negamon")`) → discount 5 → red.
    #[test]
    fn a_face_down_negamon_digivolution_card_does_not_reduce_the_cost() {
        let reg = Registry::new(vec![&CARD, &NEGA_HAND, &BODY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(1, &["EX9-005"]));
        g.players[0].hand = vec!["EX9-055".into()];
        g.players[0].trash = vec!["EX9-005".into()]; // +1: a trash [Negamon]
        // A battle Digimon with ONE face-up Negamon digivolution card (+1) and ONE face-down
        // Negamon digivolution card (+0: no card information, §4-7-9/10).
        g.players[0].battle.push(
            inst(2, &["EX9-005", "T-BODY"]).with_facedown_digivolution(vec!["EX9-005".to_string()]),
        );
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-005".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::ThenSequence { ops, .. } = breeding_main(&ctx).expect("no pause")
        else {
            panic!("expected the two-step play-then-place shape");
        };
        let discount = ops
            .iter()
            .find_map(|o| match o {
                crate::OpData::PlayCardFromZone {
                    payment: Payment::PrintedCost { discount },
                    ..
                } => Some(*discount),
                _ => None,
            })
            .expect("the play op");
        assert_eq!(
            discount, 4,
            "2 base + 1 trash [Negamon] + 1 FACE-UP digivolution [Negamon]; the face-down one has \
             no card information to be a [Negamon] (§4-7-9/10, ruling ㊱)"
        );
    }

    #[test]
    fn breeding_protection_is_live_only_in_breeding() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].breeding.push(inst(1, &["EX9-005"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(mods.contains(&Modifier::Restrict(Restriction::Digivolve)));
        assert!(mods.contains(&Modifier::Immune(Immunity::DeletionByEffects)));
        assert!(mods.contains(&Modifier::Immune(Immunity::TrashByEffects)));
        let egg = g.players[0].breeding.remove(0);
        g.players[0].battle.push(egg);
        assert!(crate::collect_modifiers(&g, &reg, 1).is_empty());
    }

    // A cheap [Negamon]-text Digimon (EX9-054 is on the has_negamon_in_text allowlist) to drive the
    // ENGINE-level breeding-source place-under (M2 `remove_breeding_instance`).
    static NEGA_CHEAP: CardDef = CardDef {
        number: "EX9-054",
        name: "レアレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // End-to-end: ActivateMain on the breeding Negamon plays the hand Digimon AND moves Negamon out of
    // breeding to become its bottom digivolution card (exercises `place_under_as_digivolution`'s new
    // breeding-source branch + `remove_breeding_instance`).
    #[test]
    fn breeding_main_end_to_end_places_self_under() {
        let reg = Registry::new(vec![&CARD, &NEGA_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(1, &["EX9-005"]));
        g.players[0].hand = vec!["EX9-054".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
            c.players[0].breeding.is_empty(),
            "Negamon left the breeding area"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-054"))
            .expect("the [Negamon]-text Digimon was played to battle");
        assert!(
            played.stack().iter().any(|c| c == "EX9-005"),
            "Negamon is now a digivolution card under the played Digimon"
        );
    }

    // A plain body for the carrier that holds the inherited box, and a big attacker.
    static BODY: CardDef = CardDef {
        number: "T-BODY",
        name: "Bodymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // effect[1] inherited `[Opponent's Turn][OPT]`, end-to-end: the opponent attacks the carrier, the
    // gate is accepted, and the attack is re-aimed onto the other [Negamon]-text Digimon — which then
    // loses the battle in the declared target's place.
    #[test]
    fn inherited_redirects_opponent_attack_end_to_end() {
        let reg = Registry::new(vec![&CARD, &NEGA_CHEAP, &BODY, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // [Opponent's Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        let mut declared = inst(1, &["EX9-005", "T-BODY"]); // Negamon buried ⇒ the inherited box
        declared.suspended = true; // …and so a legal attack target
        g.players[0].battle.push(declared);
        g.players[0].battle.push(inst(3, &["EX9-054"])); // the [Negamon]-text redirect destination
        g.players[1].battle.push(inst(10, &["T-ATK"])); // 11000 DP attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![3])))), // re-aim onto RareRaremon
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the declared target survived — the attack was re-aimed away from it"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the 7000 DP [Negamon]-text Digimon took the 11000 DP attack instead"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. Same board as
    /// [`inherited_redirects_opponent_attack_end_to_end`], except the only [Negamon] text on the
    /// re-aim destination is BURIED — so it is not a candidate, no gate is offered (an empty script
    /// would fail on any pause), and the declared target takes the attack.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        let reg = Registry::new(vec![&CARD, &TEXT_CARD, &BODY, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // [Opponent's Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        let mut declared = inst(1, &["EX9-005", "T-BODY"]); // Negamon buried ⇒ the inherited box
        declared.suspended = true;
        g.players[0].battle.push(declared);
        g.players[0].battle.push(inst(3, &["EX9-047", "T-BODY"])); // [Negamon] text buried only
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "no re-aim was offered, so the declared target took the 11000 DP attack"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 3),
            "the buried [Negamon] text is that card's — not a redirect candidate"
        );
    }
    #[test]
    fn breeding_persistent_refuses_digivolution() {
        static ROOKIE: CardDef = CardDef {
            number: "TEST-NEGA-ROOKIE",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(2),
                cost: 0,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ROOKIE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.players[0]
            .breeding
            .push(Instance::new(1, vec![CARD.number.into()]));
        g.players[0].hand = vec![ROOKIE.number.into()];
        g.players[0].deck = vec![ROOKIE.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 1);
        assert_eq!(
            e.committed().players[0].breeding[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert!(!e.refusals().is_empty());
    }
}
