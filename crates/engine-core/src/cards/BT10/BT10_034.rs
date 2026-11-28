//! BT10-034 Dorulumon（ドルルモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, [Beast]/[Xros Heart],
//! Virus.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Xros Heart] in traits
//!         [On Play] If you have another Digimon or Tamer with [Xros Heart] in its traits in play,
//!           1 of your opponent's Digimon gets -3000 DP until the end of your opponent's turn.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [Your Turn] While this Digimon has [Shoutmon] in its name, all of your opponent's
//!            Security Digimon get -2000 DP.
//! Security: (none)
//!
//! Q1958: the Security Digimon reduction also applies when another Digimon checks security.

use crate::card_query::catalog::bt10_034 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_034::DEBUFF_TARGET;

fn has_xros_heart_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt10_034::TRAIT_EXACT_1.matches(&d)
}

// "another Digimon or Tamer with [Xros Heart] in its traits in play" — any battle-area instance
// (Digimon or Tamer) other than self whose top card has the trait.
fn another_xros_heart(ctx: &Ctx, me: Option<Iid>) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        Some(inst.iid()) != me
            && top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| has_xros_heart_trait(&d))
    })
}

fn on_play(ctx: &Ctx) -> RunResult {
    if !another_xros_heart(ctx, ctx.self_iid.clone()) {
        return Ok(Outcome::Nothing); // condition unmet
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

// inherited W4: -2000 to opp Security Digimon, ONLY while this Digimon's name contains [Shoutmon].
fn shoutmon_security_debuff(pctx: &PersistentCtx) -> i32 {
    if pctx
        .this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
    {
        -2000
    } else {
        0
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT10-034",
    prints_save: true,
    name: "ドルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Xros Heart] in traits.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If you have another Digimon or Tamer with [Xros Heart] in its traits in play, 1 of your opponent's Digimon gets -3000 DP until the end of your opponent's turn.",
                "【登場時】特徴に「クロスハート」を持つ他の自分のデジモンかテイマーがいるとき、次の相手のターン終了まで、相手のデジモン1体をDP-3000。",
                "【登場時】場上存在我方其他擁有「Xros Heart」特徵的數碼寶貝或馴獸師時，在下一個對方回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【登场时】当我方场上存在其它拥有“Xros Heart”特征的数码宝贝或驯兽师时，直到下个对方的回合结束为止，对方1只数码宝贝的DP-3000。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: shoutmon_security_debuff,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH_TAMER: CardDef = CardDef {
        number: "T-XHT",
        name: "Xros Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 6000-DP Security Digimon — without the W4 debuff it beats a 4000 attacker.
    static SEC6000: CardDef = CardDef {
        number: "T-S6",
        name: "Sec6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A 4000-DP [Shoutmon]-named host that sits on top of Dorulumon (so the inherited W4 is live).
    static SHOUTMON: CardDef = CardDef {
        number: "T-SHOUT",
        name: "シャウトモンX4",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] with another [Xros Heart] Tamer in play → a 1-target -3000 DP debuff.
    #[test]
    fn on_play_debuffs_with_another_xros_heart() {
        let reg = Registry::new(vec![&CARD, &XH_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(2, &["T-XHT"])]; // another [Xros Heart] (a Tamer)
        g.players[0].hand = vec!["BT10-034".into()];
        g.players[0].deck = vec!["T-FOE".into(); 2];
        g.players[1].battle = vec![inst(20, &["T-FOE"])]; // 5000 → debuff to 2000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            2000,
            "5000 - 3000 from the [On Play]"
        );
    }

    // [On Play] without any other [Xros Heart] in play → no debuff (condition unmet).
    #[test]
    fn on_play_skips_without_xros_heart() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(2, &["T-PT"])]; // a non-[Xros Heart] Tamer
        g.players[0].hand = vec!["BT10-034".into()];
        g.players[0].deck = vec!["T-FOE".into(); 2];
        g.players[1].battle = vec![inst(20, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(digimon_picks, 0, "no other [Xros Heart] → no debuff prompt");
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            5000,
            "unchanged"
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T-TM34",
        name: "Tamermon34",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL34",
        name: "Deletermon34",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [On Deletion] <Save>: may place this card under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-034"]));
        g.players[0].battle.push(inst(2, &["T-TM34"]));
        g.players[0].battle.push(inst(3, &["T-DEL34"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(tamer.stack().iter().any(|x| x == "BT10-034"));
    }

    // inherited W4: while a [Shoutmon] sits on top of Dorulumon, the opponent's Security Digimon get
    // -2000 DP — a 4000 attacker survives the §13-1-8-3 battle vs a (debuffed-to-4000) 6000 Security.
    #[test]
    fn inherited_shoutmon_debuffs_opponent_security() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &SEC6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // [Shoutmon X4] (4000 attacker) over a buried Dorulumon (inherited W4 live).
        g.players[0].battle = vec![inst(1, &["BT10-034", "T-SHOUT"])];
        g.players[1].security = vec!["T-S6".into()]; // 6000 → debuffed to 4000 (a tie deletes both)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // §13-1-8-3: 4000 attacker vs 4000 (debuffed) Security → both deleted. WITHOUT the W4 the
        // 6000 Security would win and the attacker would survive — so the attacker being GONE proves
        // the debuff applied.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the -2000 debuff brought the Security Digimon to a 4000 tie → mutual deletion"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked"
        );
    }

    // inherited W4 is name-gated: a non-[Shoutmon] host does NOT debuff the opponent's Security.
    #[test]
    fn inherited_inactive_without_shoutmon_name() {
        let reg = Registry::new(vec![&CARD, &FOE, &SEC6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // A non-[Shoutmon] 5000 host over Dorulumon attacks the 6000 Security → loses (no debuff).
        g.players[0].battle = vec![inst(1, &["BT10-034", "T-FOE"])];
        g.players[1].security = vec!["T-S6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "5000 attacker loses to the undebuffed 6000 Security (name gate inactive)"
        );
    }
}
