//! ST17-07 Rapidmon（ラピッドモン） — Green/Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Cyborg], Vaccine.
//! Digivolve: Green Lv.4: Cost 4 / Black Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gargomon]/[Rapidmon] in name: Cost 3
//!         [On Play][When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if you
//!           have a green Tamer, until the end of your opponent's turn, your opponent's effects can't
//!           delete this Digimon or return it to the hand or deck.
//! Inherited: [All Turns][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!           trash the top card of their security stack.
//! Security: (none)
//!
//! - digivolve: printed Green-Lv.4 + Black-Lv.4 (cost 4), plus the cheaper special name-lines
//!   (Gargomon / Rapidmon, level 4, cost 3, colour-agnostic).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_07::DEDIGIV_PROMPT;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PROMPT)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::DeDigivolve { iid, max: 1 }],
            |ctx, _| immunity_after_dedigivolve(ctx),
        ));
    }
    immunity_after_dedigivolve(ctx)
}

fn immunity_after_dedigivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if you have a green Tamer, … your opponent's effects can't delete this Digimon or
    // return it to the hand or deck" until the opponent's turn ends.
    if controls_green_tamer(ctx.game, ctx.registry, ctx.controller)
        && let Some(me) = ctx.self_iid.clone()
    {
        let dur = until_their_turn_end(ctx);
        // "your OPPONENT's effects can't delete … or return …" — opponent-source-scoped
        // an own-side delete/return inside the window still works.
        ops.push(Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::DeletionByOpponentEffects,
            duration: dur.clone(),
        });
        ops.push(Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::ReturnByOpponentEffects,
            duration: dur,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn inherited_won_battle_trash_security(ctx: &Ctx) -> RunResult {
    // M-B self-trigger: trash the top card of the OPPONENT's security stack.
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-07",
    name: "ラピッドモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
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
            level: Some(4),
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
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("ガルゴモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("ラピッドモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, trash the top card of their security stack.",
                "【お互いのターン】［ターンに1回］このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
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
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if you have a green Tamer, until the end of your opponent's turn, your opponent's effects can't delete this Digimon or return it to the hand or deck.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。その後、緑の自分のテイマーがいるなら、相手のターン終了まで、このデジモンは相手の効果で消滅せず、手札、デッキに戻らない。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。之後，若場上存在我方綠色馴獸師，在對方回合結束前，此數碼寶貝不會因對方的效果而消滅或放回手牌、卡組。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。此后，若我方的场上存在绿色驯兽师，则直到对方的回合结束为止，此数码宝贝不会因对方的效果而被消灭，不会放回到手牌、卡组。",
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
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_won_battle_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARGO: CardDef = CardDef {
        number: "ST17-05",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static HENRY: CardDef = CardDef {
        number: "ST17-10",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 over a Lv.3 (so ＜De-Digivolve 1＞ has something to strip).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolving_dedigivolves_and_grants_immunity_with_green_tamer() {
        // Digivolve Gargomon (Lv.4) into Rapidmon for cost 3 ([Gargomon] special line). With a green
        // Tamer in play, [When Digivolving] de-digivolves the opponent's Lv.4 and grants Rapidmon
        // deletion/return immunity.
        let reg = Registry::new(vec![&CARD, &GARGO, &HENRY, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].battle.push(stack_of(1, &["ST17-05"])); // Gargomon source
        g.players[0].battle.push(stack_of(3, &["ST17-10"])); // a green Tamer (Henry)
        g.players[0].hand = vec!["ST17-07".into()];
        g.players[0].deck = vec!["T-O3".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(2, &["T-O3", "T-O4"])); // opp Lv.4 over a Lv.3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // cost-3 line
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Opponent's Lv.4 de-digivolved to the Lv.3 (top is now T-O3).
        let opp = e.committed().players[1].battle.iter().find(|i| i.iid == 2);
        assert_eq!(
            opp.and_then(|i| i.stack_top()).map(String::as_str),
            Some("T-O3"),
            "opponent ＜De-Digivolve 1＞d"
        );
        // Rapidmon carries deletion + return immunity.
        let mods = crate::collect_modifiers(e.committed(), &reg, 1);
        assert!(mods.contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)));
        assert!(mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)));
    }

    // box #0 [On Play] (real drive): playing Rapidmon from hand runs the same body.
    #[test]
    fn on_play_dedigivolves_and_grants_immunity_with_green_tamer() {
        let reg = Registry::new(vec![&CARD, &GARGO, &HENRY, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 7; // play cost 7
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(3, &["ST17-10"])); // a green Tamer (Henry)
        g.players[0].hand = vec!["ST17-07".into()];
        g.players[1].battle.push(stack_of(2, &["T-O3", "T-O4"])); // opp Lv.4 over a Lv.3
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-O3"),
            "[On Play] ＜De-Digivolve 1＞d the opponent"
        );
        let mods = crate::collect_modifiers(c, &reg, 50);
        assert!(mods.contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)));
        assert!(mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)));
    }

    // Scope (revert-proof direction): inside the window, YOUR OWN effects still delete /
    // return Rapidmon — the printed text bars only the OPPONENT's effects. Revert the grants to
    // the unscoped `DeletionByEffects`/`ReturnByEffects` → wrongly blocked → this fails.
    #[test]
    fn own_effects_still_delete_and_return_inside_window() {
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(50),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static OWN_RETURNER: CardDef = CardDef {
            number: "T-ORET",
            name: "OwnReturnermon",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(50),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // (a) own DELETE goes through inside the window.
        let reg = Registry::new(vec![
            &CARD,
            &HENRY,
            &OPP4,
            &OPP3,
            &OWN_DELETER,
            &OWN_RETURNER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(3, &["ST17-10"])); // green Tamer → the grant fires
        g.players[0].battle.push(stack_of(4, &["T-ODEL"]));
        g.players[0].hand = vec!["ST17-07".into()];
        g.players[1].battle.push(stack_of(2, &["T-O3", "T-O4"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 50)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the window is live before the own-side deletion attempt"
        );
        act_scripted(&mut e, Action::ActivateMain { iid: 4 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 50),
            "(a) YOUR OWN effect still deletes Rapidmon inside the window"
        );
        // (b) own RETURN goes through inside the window.
        let reg2 = Registry::new(vec![
            &CARD,
            &HENRY,
            &OPP4,
            &OPP3,
            &OWN_DELETER,
            &OWN_RETURNER,
        ]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 2;
        g2.memory = 9;
        g2.next_iid = 50;
        g2.players[0].battle.push(stack_of(3, &["ST17-10"]));
        g2.players[0].battle.push(stack_of(5, &["T-ORET"]));
        g2.players[0].hand = vec!["ST17-07".into()];
        g2.players[1].battle.push(stack_of(2, &["T-O3", "T-O4"]));
        let mut e2 = Engine::new(g2, &reg2);
        act_scripted(
            &mut e2,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        act_scripted(&mut e2, Action::ActivateMain { iid: 5 }, &[]);
        let c2 = e2.committed();
        assert!(
            c2.players[0].battle.iter().all(|i| i.iid != 50),
            "(b) Rapidmon left the field"
        );
        assert!(
            c2.players[0].hand.iter().any(|x| x == "ST17-07"),
            "(b) YOUR OWN effect still returns Rapidmon to hand inside the window"
        );
    }

    // box #2 inherited [All Turns][OPT] (real drive): with Rapidmon as a DIGIVOLUTION card, the host
    // wins a battle against an opponent Digimon → trash the top card of their security stack.
    #[test]
    fn inherited_battle_win_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &GARGO, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Rapidmon is the DIGIVOLUTION card; T-O4 (4000 DP) is the active top.
        let mut host = stack_of(1, &["ST17-07", "T-O4"]);
        host.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(host);
        let mut defender = stack_of(2, &["T-O3"]); // 2000 DP — loses the battle
        defender.suspended = true; // a suspended Digimon is a legal attack target
        g.players[1].battle.push(defender);
        g.players[1].security = vec!["T-O3".into(), "T-O4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the defender lost the battle"
        );
        assert_eq!(
            (c.players[1].security)
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>(),
            ([SecCard::down(("T-O3".to_string()).into())])
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>(),
            "the inherited box trashed the opponent's TOP security card"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-O4"));
    }

    // The opponent-blocked direction (review, Lens 3): with the scoped window live, the
    // OPPONENT's delete and return effects are both blocked. Seeded-buffs (the grant type itself
    // is pinned by the grant tests above); disable the scoped arm in `protected_from_deletion` /
    // `immune_to_return` → the matching half of this fails.
    #[test]
    fn opponent_effects_delete_and_return_blocked() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-XDEL",
            name: "OppDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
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
        static OPP_RETURNER: CardDef = CardDef {
            number: "T-XRET",
            name: "OppReturnermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_DELETER, &OPP_RETURNER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (the "until the end of your opponent's turn" window)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 60;
        let mut rapid = stack_of(1, &["ST17-07"]);
        rapid.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        rapid.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(rapid);
        g.players[1].battle.push(stack_of(60, &["T-XDEL"]));
        g.players[1].battle.push(stack_of(61, &["T-XRET"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 60 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's delete effect is blocked by the scoped immunity"
        );
        act_scripted(&mut e, Action::ActivateMain { iid: 61 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's return effect is blocked (still on the field)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "ST17-07"),
            "not returned to hand"
        );
    }
}
