//! BT13-108 Waltz's End（エンド・ワルツ） — Option / Black / play 6
//! [Effect]
//!   [Main] Until the end of your opponent's turn, 1 of your Digimon gains "[Opponent's Turn] When this
//!     Digimon becomes suspended, delete all of your opponent's Digimon with a play cost less than or
//!     equal to this Digimon's" and "[Opponent's Turn] This Digimon isn't affected by your opponent's
//!     Option cards."
//! [Inherited] (none)
//! [Security] [Security] Delete 1 of your opponent's Digimon with the lowest play cost.
//!
//! References: Q2361, Q2362.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_108::GRANT_PICK;

fn main_grant_waltz(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        // First half: the granted `[Opponent's Turn]` suspend-delete body (effect[1] below).
        Op::GrantEffect {
            targets: vec![iid.clone()],
            source: "BT13-108".to_string(),
            effect_idx: 1,
            expires: Duration::UntilNextTurn,
        },
        // Second half: "isn't affected by your opponent's Option cards" (Q2361 — also [Security]).
        Op::GrantImmunityDuring {
            targets: vec![iid],
            immunity: Immunity::OpponentOptionEffects,
            turn: TurnScope::OpponentTurn,
            duration: Duration::UntilNextTurn,
        },
    ]))
}

/// Granted `[Opponent's Turn]` body: when THIS Digimon becomes suspended, delete all of the
/// opponent's Digimon with a play cost ≤ this Digimon's play cost. Q2362: this is a DIGIMON effect.
fn granted_on_suspend_delete(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "when THIS Digimon becomes suspended" — self-scoped.
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    // Q843 / Ruling 56: a missing current play cost cannot bound this comparison.
    let cap =
        top_card_def(ctx.game, ctx.registry, me).map_or(CardNumber::ABSENT, |d| d.play_cost());
    if !cap.exists() {
        return Ok(Outcome::Nothing);
    }
    let targets: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(Filter::opponent_digimon().max_play_cost(cap)),
    }
    .into_ops();
    Ok(if targets.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(targets)
    })
}

// [Security]: delete 1 of your opponent's Digimon with the LOWEST play cost (auto-resolved minimum;
// ties → the player picks among the tied minimum).
fn security_delete_lowest(ctx: &Ctx) -> RunResult {
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    if opp.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let costs: Vec<(Iid, CardNumber<i32>)> = opp
        .into_iter()
        // Ruling 56 / Q843: only a Digimon that HAS a play cost is in the comparison. The
        // `i32::MAX` sentinel was right only while a priced rival existed — with none, every
        // cost-less Digimon tied at the "minimum".
        .filter_map(|iid| {
            let c = top_card_def(ctx.game, ctx.registry, &iid)
                .map_or(CardNumber::ABSENT, |d| d.play_cost());
            c.exists().then_some((iid, c))
        })
        .collect();
    let min_cost = CardNumber::lowest(costs.iter().map(|(_, c)| *c));
    if !min_cost.exists() {
        return Ok(Outcome::Nothing);
    };
    let lowest: Vec<Iid> = costs
        .iter()
        .filter(|(_, c)| *c == min_cost)
        .map(|(i, _)| i.clone())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &SEC_DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

use crate::decision::prompt::catalog::bt13_108::SEC_DELETE_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT13-108",
    name: "エンド・ワルツ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with the lowest play cost.",
                "【セキュリティ】登場コストが最も低い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【安防】消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Until the end of your opponent's turn, 1 of your Digimon gains \"[Opponent's Turn] When this Digimon becomes suspended, delete all of your opponent's Digimon with a play cost less than or equal to this Digimon's\" and \"[Opponent's Turn] This Digimon isn't affected by your opponent's Option cards.\"",
                "【メイン】次の相手のターン終了まで、自分のデジモン1体は「【相手のターン】このデジモンがレストしたとき、このデジモンの登場コスト以下の相手のデジモン全てを消滅させる。」の効果と「【相手のターン】このデジモンは相手のオプションカードの効果を受けない。」の効果を得る。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝獲得「【對方回合】此數碼寶貝休息時，消滅對方全數登場消耗值小於等於此數碼寶貝的數碼寶貝。」的效果和「【對方回合】此數碼寶貝不受對方行動卡的效果影響。」的效果。",
                "【主要】直到下个对方的回合结束为止，我方的1只数码宝贝获得“【对方的回合】当此数码宝贝转换为休息状态时，消灭对方所有登场费用不高于此数码宝贝的数码宝贝。”效果和“【对方的回合】此数码宝贝不受到对方选项卡牌效果的影响。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When this Digimon becomes suspended, delete all of your opponent's Digimon with a play cost less than or equal to this Digimon's",
                "【相手のターン】このデジモンがレストしたとき、このデジモンの登場コスト以下の相手のデジモン全てを消滅させる。",
                "【對方回合】此數碼寶貝休息時，消滅對方全數登場消耗值小於等於此數碼寶貝的數碼寶貝。",
                "【对方的回合】当此数码宝贝转换为休息状态时，消灭对方所有登场费用不高于此数码宝贝的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant_waltz(ctx),
        }),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_suspend_delete(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] suspends the granted Digimon at a fixed iid (on the opponent's turn).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: grant the suspend-delete + option-immunity to your Digimon.
    #[test]
    fn main_grants_both_halves() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-MINE"]));
        g.players[0].hand = vec!["BT13-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        let dig = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            dig.installed()
                .iter()
                .any(|i| i.source == "BT13-108" && i.effect_idx == 1),
            "the suspend-delete body is installed"
        );
        assert!(
            dig.buffs().iter().any(|buff| matches!(
                buff.kind,
                BuffKind::ImmuneDuring {
                    immunity: Immunity::OpponentOptionEffects,
                    turn: TurnScope::OpponentTurn
                }
            )),
            "the turn-scoped immunity is retained until its deadline"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            !mods.contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
            "the granted Option-immunity is inactive on its holder's own turn"
        );
    }

    // The granted body: on the opponent's turn, suspending the granted Digimon deletes all opp Digimon
    // with play cost ≤ this Digimon's (8).
    #[test]
    fn granted_suspend_deletes_le_play_cost() {
        let reg = Registry::new(vec![&CARD, &MINE, &CHEAP, &PRICEY, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        // p0's granted Digimon (play cost 8) carries the granted body.
        let mut mine = inst(1, &["T-MINE"]);
        mine.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT13-108".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[0].battle.push(mine);
        g.players[0].battle.push(inst(2, &["T-SUS"])); // wrong side; put suspender on p1 instead
        g.players[1].battle.push(inst(10, &["T-CHEAP"])); // cost 3 ≤ 8 → deleted
        g.players[1].battle.push(inst(11, &["T-PRICEY"])); // cost 13 > 8 → survives
        // p1's helper suspends p0's granted Digimon (iid 1).
        g.players[1].battle.push(inst(20, &["T-SUS"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-3 opp Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-13 opp Digimon survives"
        );
    }

    // "a play cost less than or equal to this Digimon's" uses the granted
    // Digimon's CURRENT play cost (N2, Q2647 — a `Modifier::PlayCost` on the instance folds in).
    // Printed 8 under a +5 buff ⇒ cap 13 ⇒ the cost-13 foe is deleted too. (The printed read
    // capped at 8 and spared it.)
    #[test]
    fn granted_suspend_cap_is_the_current_play_cost() {
        let reg = Registry::new(vec![&CARD, &MINE, &CHEAP, &PRICEY, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        let mut mine = inst(1, &["T-MINE"]); // printed 8
        mine.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT13-108".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
        });
        mine.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(5),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(mine);
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        g.players[1].battle.push(inst(11, &["T-PRICEY"])); // cost 13 ≤ 8 + 5
        g.players[1].battle.push(inst(20, &["T-SUS"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-3 opp Digimon deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cap is 8 + 5 = 13 NOW ⇒ the cost-13 opp Digimon is deleted too"
        );
    }

    // "the lowest play cost" compares CURRENT play costs. The printed-13
    // attacker under a −11 buff costs 2 NOW, below the printed-3 — it alone is the candidate.
    // (The printed read offered the 3.)
    #[test]
    fn security_delete_candidate_is_the_lowest_current_cost() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        let mut atk = inst(1, &["T-PRICEY"]); // printed 13
        atk.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-11),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(atk);
        g.players[1].battle.push(inst(2, &["T-CHEAP"])); // printed 3
        g.players[0].security = vec!["BT13-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut asked = false;
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![1])],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    asked = true;
                    assert_eq!(options, &vec![1], "cost 13 − 11 = 2 NOW is the sole lowest");
                }
            },
        );
        assert!(asked, "the delete pick was offered");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the current-lowest was deleted"
        );
    }

    // [Security]: delete the opponent's lowest-play-cost Digimon.
    #[test]
    fn security_deletes_lowest_play_cost() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-PRICEY"])); // p1 attacker (cost 13)
        g.players[1].battle.push(inst(2, &["T-CHEAP"])); // cost 3 (the lowest)
        g.players[0].security = vec!["BT13-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the lowest-cost (3) Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 1),
            "the cost-13 Digimon survived"
        );
    }

    fn finish_immunity_case<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                let restored = Engine::restore(
                    serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap())
                        .unwrap(),
                    registry,
                );
                for viewer in [0, 1] {
                    assert_eq!(
                        serde_json::to_value(
                            crate::player_view(engine.game(), viewer, registry).unwrap()
                        )
                        .unwrap(),
                        serde_json::to_value(
                            crate::player_view(restored.game(), viewer, registry).unwrap()
                        )
                        .unwrap(),
                    );
                }
                return;
            }
            let decision = engine.decision().unwrap();
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(i32::try_from(options.len()).unwrap())
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    Answer::Iids(vec![1])
                }
                _ => crate::card_test_choices::first_complete_selection(&decision.kind),
            };
            step = crate::card_deadline_test_support::answer(engine, registry, answer);
        }
        panic!("public immunity scenario did not finish");
    }

    #[test]
    fn waltz_does_not_protect_own_turn_security_attack() {
        use crate::card_deadline_test_support as witness;
        let registry = crate::card_registry();
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].battle = vec![witness::instance(1, &["ST5-02"])];
            game.players[owner].hand = vec!["BT13-108".into()];
            game.players[1 - owner].security = vec![SecCard::down("ST1-16".into())];
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: owner,
                    hand_idx: 0,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            assert_eq!(engine.game().turn, owner);
            assert!(
                engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|card| card == "BT13-108")
            );
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            assert!(
                engine.game().players[owner].battle.is_empty(),
                "OpponentTurn protection must not stop Gaia Force security on its holder's own turn"
            );
            assert!(
                engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|card| card == "ST5-02")
            );
        }
    }

    #[test]
    fn waltz_protects_opponent_option_main_then_expires() {
        use crate::card_deadline_test_support as witness;
        let registry = crate::card_registry();
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].battle = vec![witness::instance(1, &["ST5-02"])];
            game.players[owner].hand = vec!["BT13-108".into()];
            game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
            game.players[1 - owner].hand = vec!["ST1-16".into()];
            game.players[1 - owner].security = vec![SecCard::down("ST1-16".into())];
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: owner,
                    hand_idx: 0,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            let step = witness::act(&mut engine, &registry, Action::Pass);
            finish_immunity_case(&mut engine, &registry, step);
            assert_eq!(engine.game().turn, 1 - owner);
            assert!(
                crate::collect_modifiers(engine.game(), &registry, 1)
                    .contains(&Modifier::Immune(Immunity::OpponentOptionEffects))
            );
            assert!(
                engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|card| card == "BT13-108")
            );
            let step = witness::act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 1 - owner,
                    hand_idx: 0,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 1),
                "opponent Option main is blocked before its turn ends"
            );
            assert_eq!(engine.game().turn, owner);
            assert!(
                !crate::collect_modifiers(engine.game(), &registry, 1)
                    .contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
                "the grant expired at the opponent turn end"
            );
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            assert!(
                engine.game().players[owner].battle.is_empty(),
                "the expired grant cannot block a later security Option"
            );
        }
    }

    #[test]
    fn red_card_keeps_its_unmarked_own_turn_protection() {
        use crate::card_deadline_test_support as witness;
        let registry = crate::card_registry();
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].battle = vec![witness::instance(1, &["ST1-03"])];
            game.players[owner].hand = vec!["BT19-089".into()];
            game.players[1 - owner].security = vec![SecCard::down("ST1-16".into())];
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: owner,
                    hand_idx: 0,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish_immunity_case(&mut engine, &registry, step);
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 1)
            );
            assert!(
                !engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|card| card == "ST1-03")
            );
        }
    }
}
