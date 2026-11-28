//! BT10-105 Defense Plug-In C（防御プラグインC） — Black Option, play cost 5.
//! Effect: While you have a Tamer in play, you may use this card without meeting its color
//!         requirements.
//!         [Main] Until the end of your opponent's turn, 1 of your Digimon gains ＜Blocker＞, ＜Reboot＞,
//!         and can't be deleted by your opponent's effects.
//! Inherited: (none)
//! Security: [Security] Reveal the top 3 cards of your deck. You may play 1 Digimon card with a play
//!           cost of 4 or less among them without paying its play cost. Place the rest at the bottom
//!           of your deck in any order. Then, add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_105::REVEALED_PLAY_PICK;

use crate::decision::prompt::catalog::bt10_105::GRANT_PICK;

/// `color_waiver`: while the controller has any battle-area Tamer, the colour requirement is waived.
fn tamer_in_play(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| d.is_tamer())
}

fn main_defense(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Blocker,
            duration: Duration::UntilNextTurn,
        },
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Reboot,
            duration: Duration::UntilNextTurn,
        },
        Op::GrantImmunity {
            targets: vec![iid],
            // "can't be deleted by your OPPONENT's effects" — opponent-source-scoped.
            immunity: Immunity::DeletionByOpponentEffects,
            duration: Duration::UntilNextTurn,
        },
    ]))
}

/// `[Security]`: reveal top 3, optionally play a ≤4-cost Digimon free, rest to deck bottom, then add
/// this card to the owner's hand.
fn security_reveal_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let offset = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        |d| d.is_digimon_card() && d.is_play_cost_at_most(4),
                        0,
                        1,
                        &REVEALED_PLAY_PICK,
                    ),
                )?
                .first()
                .copied();
            let mut ops = Vec::new();
            if let Some(offset) = offset {
                ops.push(Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            ops.push(Op::ReturnThisSecurityCard);
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-105",
    name: "防御プラグインC",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(5),
    color_waiver: Some(tamer_in_play),
    effect_texts: &[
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
                "[Main] Until the end of your opponent's turn, 1 of your Digimon gains ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead), and ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase), and can't be deleted by your opponent's effects.",
                "【メイン】次の相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンをレストさせることでアタックの対象をこのデジモンにする）と≪再起動≫（相手のアクティブフェイズに、このデジモンをアクティブにする）を得て、相手の効果で消滅しない。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，使此數碼寶貝休息，並將攻擊對象變為此數碼寶貝）和《再起動》（在對方的活動階段，此數碼寶貝置為活動狀態），不會因對方的效果而消滅。",
                "【主要】直到下个对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）和《重启》（在对方的激活阶段中，将此数码宝贝转换为活跃状态）效果，不会因对方的效果而消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Reveal the top 3 cards of your deck. You may play 1 Digimon card with a play cost of 4 or less among them without paying its play cost. Place the rest at the bottom of your deck in any order. Then, add this card to its owner's hand.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中の登場コスト4以下のデジモンカード1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。その後、このカードを手札に加える。",
                "【安全區】從我方卡組最上面翻開3張卡片。其中1張登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。之後，將這張卡片加入手牌。",
                "【安防】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于4的数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_defense(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_reveal_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static DGM: CardDef = CardDef {
        number: "T-DGM",
        name: "Digi",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // color_waiver: a Tamer in play lets the Black option be used with no black card.
    #[test]
    fn color_waiver_with_tamer() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-105".into()];
        g.players[0].battle.push(inst(1, "T-TAM")); // a Tamer (red — no black anywhere)
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a Tamer waives the black colour requirement"
        );
    }

    // [Main]: a Digimon gains ＜Blocker＞ + ＜Reboot＞ + DeletionByEffects immunity.
    #[test]
    fn main_grants_blocker_reboot_immunity() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-105".into()];
        g.players[0].battle.push(inst(1, "T-TAM")); // Tamer → colour waiver + a Tamer in play
        g.players[0].battle.push(inst(2, "T-DGM"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Reboot),
            "gained ＜Reboot＞"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "gained the opponent-scoped deletion immunity"
        );
    }

    // Scope, both directions inside the window:
    // (a) YOUR OWN effect still deletes the protected Digimon (revert the grant to the unscoped
    //     `DeletionByEffects` → (a) fails);
    // (b) the OPPONENT's effect deletion stays blocked.
    #[test]
    fn deletion_immunity_scoped_to_opponent_effects_only() {
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // (a) grant via the card, then delete with your own effect — goes through.
        let reg = Registry::new(vec![&CARD, &TAMER, &DGM, &OWN_DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-105".into()];
        g.players[0].battle.push(inst(1, "T-TAM"));
        g.players[0].battle.push(inst(2, "T-DGM"));
        g.players[0].battle.push(inst(3, "T-ODEL"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the window is live before the own-side deletion attempt"
        );
        act_scripted(&mut e, Action::ActivateMain { iid: 3 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "(a) YOUR OWN effect still deletes the protected Digimon inside the window"
        );
        // (b) the opponent's effect deletion is blocked (enforcement pinned with a seeded buff —
        // the grant type itself is pinned by (a) and the modifier assertion above).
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg2 = Registry::new(vec![&CARD, &DGM, &OPP_DELETER]);
        let mut g2 = Game::new();
        g2.turn = 1; // the opponent acts (the "until the end of your opponent's turn" window)
        g2.phase = Phase::Main;
        g2.turn_count = 4;
        g2.memory = -3;
        g2.next_iid = 100;
        let mut protected = inst(2, "T-DGM");
        protected.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(protected);
        g2.players[1].battle.push(inst(10, "T-XDEL"));
        let mut e2 = Engine::new(g2, &reg2);
        act_scripted(&mut e2, Action::ActivateMain { iid: 10 }, &[]);
        assert!(
            e2.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "(b) the OPPONENT's effect deletion is blocked by the scoped immunity"
        );
    }

    // [Security]: reveal 3, play a ≤4-cost Digimon free (the Lv.6 is not offered), rest to deck
    // bottom, then add this card to the owner's hand.
    #[test]
    fn security_reveals_plays_small_adds_self() {
        for (accept, blocked) in [(true, false), (false, false), (true, true)] {
            let reg = Registry::new(vec![&CARD, &TAMER, &SMALL, &BIG]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.next_iid = 100;
            g.players[1].battle.push(inst(1, "T-BIG")); // p1 attacker — must be a Digimon (Tamers can't attack)
            g.players[0].security = vec!["BT10-105".into()];
            // p0's deck top (tail) reveals: offset0 = SMALL (cost 3), offset1 = BIG (cost 11), offset2 = SMALL.
            g.players[0].deck = vec!["T-SML".into(), "T-BIG".into(), "T-SML".into()];
            g.cant_play_digimon_by_effect = blocked.then_some(0);
            let mut e = Engine::new(g, &reg);
            let mut r = act_with_reveal_order(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                r = match kind {
                    DecisionKind::ChooseCards { options, .. } => {
                        // only the ≤4-cost SMALL cards are offered (BIG excluded).
                        assert!(options.iter().all(|c| c == "T-SML"), "only ≤4-cost offered");
                        resume_with_reveal_order(
                            &mut e,
                            Answer::Indices(if accept { vec![0] } else { Vec::new() }),
                        )
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                    }
                    _ => resume_with_reveal_order(&mut e, Answer::Indices(vec![])),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some("T-SML"))
                    .count(),
                usize::from(accept && !blocked),
                "only an actual successful play enters the field"
            );
            assert_eq!(
                c.players[0].deck.len(),
                if accept && !blocked { 2 } else { 3 }
            );
            assert!(
                c.players[0].hand.iter().any(|x| x == "BT10-105"),
                "the Option was added to the owner's hand"
            );
        }
    }
}
