//! BT19-062 Cyberdramon（サイバードラモン） — Digimon / Black / Lv.5 / DP 9000 / play 7 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: Black Lv.4: Cost 4. PLUS [Special Digivolution Condition] [Digivolve] [Strikedramon]:
//!   Cost 3.
//! [Effect]
//!   ＜Rush＞ ＜Collision＞
//!   [When Attacking] Trash 1 of your Option cards in the battle area.
//!   [End of Your Turn] If your opponent has an unsuspended Digimon, this Digimon attacks a player.
//! [Inherited] ＜Collision＞ (During this Digimon's attack, give all of your opponent's Digimon
//!   ＜Blocker＞, and the opponent blocks if able.)
//! [Security] (none)
//!
//! Q&A references: Q3120, Q3121, Q3122, Q3123.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_062::TRASH_OPTION_PICK;
// [When Attacking] (N3): trash 1 of your Option cards in the battle area (mandatory, Q3121).
fn when_attacking_trash_option(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // "this Digimon" — only the carrier's own attack
    }
    // "your Option cards in the battle area" — own battle instances whose top is an Option.
    let options: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| ctx.game.is_battle_option(ctx.registry, &i.iid()))
        .map(|i| i.iid())
        .collect();
    if options.is_empty() {
        return Ok(Outcome::Nothing); // none to trash → skip (Q3121: trash if you have one)
    }
    // Mandatory: a single own Option auto-resolves; several = a forced pick.
    let Some(target) = ctx
        .pick_from_iids_prompt(options, 1, 1, &TRASH_OPTION_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashOptionInBattle {
        iid: target,
    }]))
}

// [End of Your Turn]: if the opponent has an unsuspended Digimon, this Digimon attacks (Q3122 mandatory).
fn end_of_turn_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    let has_unsuspended = ctx.game.battle(opp).any(|i| {
        !i.suspended()
            && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
    });
    if !has_unsuspended {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Player,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-062",
    name: "サイバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Strikedramon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ストライクドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Rush, Property::Collision],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    effect_texts: &[
        EffectText {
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
                "[When Attacking] Trash 1 of your Option cards in the battle area.",
                "【アタック時】バトルエリアの自分のオプションカード1枚を破棄する。",
                "【攻擊時】廢除我方1張戰鬥區的行動卡。",
                "【攻击时】丢弃我方战斗区中的1张选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If your opponent has an unsuspended Digimon, this Digimon attacks a player.",
                "【自分のターン終了時】アクティブ状態の相手のデジモンがいるなら、このデジモンでプレイヤーにアタックする。",
                "【我方回合結束時】若場上存在對方活動狀態的數碼寶貝，使用此數碼寶貝攻擊玩家。",
                "【我方的回合结束时】若对方场上存在活跃状态的数码宝贝，则用此数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_trash_option(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A bare Option for the battle area (the [When Attacking] trash target).
    static OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_rush_collision_and_special_digivolve() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT19-062"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Rush, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "printed ＜Rush＞"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ストライクドラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
    }

    // Inherited ＜Collision＞: unconditional on the carrier.
    #[test]
    fn inherited_collision_unconditional() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-062", "T-OPP"])); // Cyberdramon buried, plain top
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "carrier gains inherited ＜Collision＞"
        );
    }

    // [When Attacking]: attacking forces the trash of the controller's own battle-area Option.
    #[test]
    fn when_attacking_trashes_own_option() {
        let reg = Registry::new(vec![&CARD, &OPTION, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-062"])); // attacker
        g.players[0]
            .battle
            .push(inst(2, &["T-OPT"]).with_effect_placement()); // own Option in battle (the forced trash)
        g.players[1].security = vec![SecCard::down("T-OPP".into())]; // 4000 < 9000 → attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the own Option was trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option reached the trash"
        );
    }

    // Q3122: mandatory player attack; Collision then forces the active opponent to block.
    #[test]
    fn end_of_turn_forces_attack_when_opp_unsuspended() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn] = p0's turn end
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-062"])); // attacker
        g.players[1].battle.push(inst(10, &["T-OPP"])); // unsuspended opponent Digimon
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[1].deck = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        // The pause is the §12 block decision: the forced declaration went at the PLAYER
        // (proving the unsuspended Digimon was no legal §11-2-7-1 target), and ＜Collision＞
        // makes the block mandatory for the lone opponent Digimon.
        assert_eq!(r, StepResult::AwaitDecision);
        let d = e.decision().expect("the forced block pick");
        assert_eq!(
            d.prompt.attack.as_ref().map(|a| a.target),
            Some(crate::AttackTargetData::Player),
            "the forced attack declared against the player"
        );
        match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, min, .. } => {
                assert_eq!(options, &vec![10], "the unsuspended Digimon must block");
                assert_eq!(*min, 1, "＜Collision＞ forces the block");
            }
            other => panic!("expected the block pick, got {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![10]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert_eq!(c.winner(), None, "blocked — no security check, no win");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000-DP blocker lost the battle to the 9000-DP attacker"
        );
    }

    // [End of Your Turn]: opponent has only a SUSPENDED Digimon → no forced attack.
    #[test]
    fn end_of_turn_no_attack_when_opp_all_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-062"]));
        let mut suspended = inst(10, &["T-OPP"]);
        suspended.suspended = true;
        g.players[1].battle.push(suspended);
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[1].deck = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no forced attack (opponent had no unsuspended Digimon)"
        );
        assert!(c.winner().is_none());
    }
    #[test]
    fn two_eot_triggers_declare_one_player_attack_and_must_trash_own_option() {
        let reg = Registry::new(vec![&CARD, &OPTION, &OPP]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["BT19-062"]),
            inst(2, &["BT19-062"]),
            inst(3, &["T-OPT"]).with_effect_placement(),
            inst(4, &["T-OPT"]).with_effect_placement(),
        ];
        g.players[1].battle = vec![
            inst(10, &["T-OPP"]),
            inst(11, &["T-OPP"]).with_suspended(true),
        ];
        g.players[1].security = vec!["T-OPP".into()];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Pass);
        let mut saw_trash = false;
        let mut saw_block = false;
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            result = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, min, .. }
                    if d.prompt.label.as_ref() == Some(&TRASH_OPTION_PICK) =>
                {
                    saw_trash = true;
                    assert_eq!(options, vec![3, 4]);
                    assert_eq!(min, 1, "Q3121: no refusal");
                    assert_eq!(
                        d.prompt.attack.as_ref().map(|a| a.target),
                        Some(crate::AttackTargetData::Player)
                    );
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    saw_block = true;
                    assert_eq!(options, vec![10], "only the active opponent can block");
                    assert_eq!(min, 1, "Collision forces the block");
                    assert_eq!(
                        d.prompt.attack.as_ref().map(|a| a.target),
                        Some(crate::AttackTargetData::Player)
                    );
                    assert!(
                        e.game().players[0]
                            .trash
                            .iter()
                            .any(|card| card.number() == "T-OPT")
                    );
                    assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 3));
                    assert_eq!(
                        e.events()
                            .iter()
                            .filter(|ev| matches!(
                                ev,
                                ClientEvent::AttackDeclared {
                                    switched: false,
                                    ..
                                }
                            ))
                            .count(),
                        1,
                        "Q3123: no second declaration before Counter/Block"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("no optional player-attack decision is allowed: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(saw_trash && saw_block);
        assert_eq!(e.committed().players[1].security.len(), 1);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .filter(|i| [1, 2].contains(&i.iid) && i.suspended)
                .count(),
            1
        );
    }
}
