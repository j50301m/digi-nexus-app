//! BT23-055 Cyberdramon（サイバードラモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Cyborg]/[Hudie]/[CS].
//! Digivolve: Black Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 5 or
//!     less.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 1 of
//!     your Option cards in the battle area, it doesn't leave.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with [Cyberdramon] or [Justimon] in its name or
//!     the [CS] trait would leave the battle area, by trashing 1 of your Option cards in the
//!     battle area, it doesn't leave.
//! [Security] (none)
//! Q&A: Q5320 — "an Option card in the battle area" = an Option placed there by a "place this card
//!   in the battle area" effect (＜Delay＞ §16-17 etc.); a battle Option instance.
//!
//! - `[On Play]`/`[When Digivolving]` (shared body): mandatory delete of 1 opponent Digimon with
//!   (effective) play cost ≤5 — skipped only with no candidate.
//!
//! References: §15-14-1, §15-7.

use crate::card_query::catalog::bt23_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_055::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_055::OPTION_PICK;
use crate::decision::prompt::catalog::bt23_055::PREVENT_GATE;

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with play cost ≤5 (mandatory).
fn delete_low_cost(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

/// Shared prevent core: your battle-area Options as the §15-7 cost pool (Q5320), the labeled
/// yes/no, then `Prevent { cost: [TrashOptionInBattle], PreventLeave }`.
static OPTION_TRASH_PREVENT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PREVENT_GATE),
    payment: CostPlan::One(CostPart::TrashBattleOptions {
        count: 1,
        candidates: |ctx| {
            ctx.game
                .battle(ctx.controller)
                .filter(|i| ctx.game.is_battle_option(ctx.registry, &i.iid()))
                .map(|i| i.iid())
                .collect()
        },
        prompt: &OPTION_PICK,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
});

/// Printed `[All Turns][OPT]`: when THIS Digimon would leave (any cause), trash an Option to stay.
static PRINTED_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // a SELF-replacement only (the M7 board sweep must not fire it)
        }
        true
    },
    then: &OPTION_TRASH_PREVENT,
};

/// Inherited `[All Turns][OPT]`: the same prevent while the host's top has [Cyberdramon]/[Justimon]
/// in its name or the [CS] trait.
static INHERITED_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false;
        }
        // "this Digimon with [Cyberdramon]/[Justimon] in its name or the [CS] trait" — the CURRENT top
        // (name-override aware name-contains; [CS] = exact trait).
        let qualifies = ctx.matches_name(&me, &query::NAME_CONTAINS_CYBERDRAMON)
            || ctx.matches_name(&me, &query::NAME_CONTAINS_2)
            || top_card_def(ctx.game, ctx.registry, me)
                .is_some_and(|d| crate::card_query::catalog::bt23_055::TRAIT_EXACT_1.matches(&d));
        if !qualifies {
            return false;
        }
        true
    },
    then: &OPTION_TRASH_PREVENT,
};

pub static CARD: CardDef = CardDef {
    number: "BT23-055",
    name: "サイバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【登場時】【進化時】登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只登场费用不高于5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 1 of your Option cards in the battle area, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、バトルエリアの自分のオプションカード1枚を破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，廢除我方1張戰鬥區的行動卡，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可丢弃我方战斗区中的1张选项卡牌，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Cyberdramon] or [Justimon] in its name or the [CS] trait would leave the battle area, by trashing 1 of your Option cards in the battle area, it doesn't leave.",
                "【お互いのターン】[ターンに1回]名称に「サイバードラモン」/「ジャスティモン」を含むか特徴に「CS」を持つこのデジモンがバトルエリアを離れるとき、バトルエリアの自分のオプションカード1枚を破棄することで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「電子龍獸」/「裁決獸」或擁有「CS」特徵的此數碼寶貝即將離開戰鬥區時，廢除我方1張戰鬥區的行動卡，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“电子龙兽”/“正义兽”或拥有“CS”特征的此数码宝贝将要离开战斗区时，可丢弃我方战斗区中的1张选项卡牌，并使此数码宝贝不会离开。",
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
                run: |ctx| delete_low_cost(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_low_cost(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PRINTED_LEAVE_PREVENT_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE_C5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_C6: CardDef = CardDef {
        number: "T-F6",
        name: "Foesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A battle-area Option instance (the Q5320 cost pool).
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon Cannon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An opponent Main driver that deletes the fixed iid 1 (an opponent-effect leave).
    static DEL1: CardDef = CardDef {
        number: "T-DEL1",
        name: "Del1mon",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A "Justimon"-named top / a plain top (the inherited name gate).
    static JUSTI_TOP: CardDef = CardDef {
        number: "T-JUS",
        name: "ジャスティモン: Test Arm",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PT",
        name: "Plainmon",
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

    fn base(turn: Pid) -> Game {
        let mut g = Game::new();
        g.turn = turn;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [On Play]: only play cost ≤5 opponent Digimon are candidates; the picked one is deleted.
    #[test]
    fn on_play_deletes_play_cost_5_or_less() {
        let reg = Registry::new(vec![&CARD, &FOE_C5, &FOE_C6]);
        let mut g = base(0);
        g.players[0].hand = vec!["BT23-055".into()];
        g.players[1].battle.push(inst(10, &["T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the cost-5 Digimon qualifies (cost 6 is out)"
                    );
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
            "the cost-5 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-6 Digimon survives"
        );
    }

    // [When Digivolving]: the identical low-cost delete, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_deletes_play_cost_5_or_less() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE_C5, &FOE_C6]);
        let mut g = base(0);
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT23-055".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-5 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-6 Digimon survives"
        );
    }

    // Printed [All Turns][OPT]: an opponent-effect delete is prevented by trashing your battle
    // Option (Q5320).
    #[test]
    fn printed_prevent_trashes_battle_option_to_stay() {
        let reg = Registry::new(vec![&CARD, &OPT, &DEL1]);
        let mut g = base(1);
        g.players[0].battle.push(inst(1, &["BT23-055"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-OPT"]).with_effect_placement()); // your battle-area Option
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Cyberdramon didn't leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Option left the battle area"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option was trashed as the cost"
        );
    }

    // Printed prevent payability: NO battle Option → never offered → deleted.
    #[test]
    fn printed_prevent_unpayable_without_battle_option() {
        let reg = Registry::new(vec![&CARD, &DEL1]);
        let mut g = base(1);
        g.players[0].battle.push(inst(1, &["BT23-055"]));
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 9 });
        assert_eq!(r, StepResult::Idle, "no Option in battle → no gate offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "deleted — nothing to trash"
        );
    }

    // Inherited [All Turns][OPT]: fires from the buried position while the top is [Justimon]-named;
    // a plain-named non-[CS] top opens no window.
    #[test]
    fn inherited_prevent_gated_on_host_name_or_cs() {
        let reg = Registry::new(vec![&CARD, &OPT, &DEL1, &JUSTI_TOP, &PLAIN_TOP]);
        // (a) [Justimon]-named top → the buried box prevents.
        let mut g = base(1);
        g.players[0].battle.push(inst(1, &["BT23-055", "T-JUS"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-OPT"]).with_effect_placement());
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the [Justimon] host didn't leave"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option cost was paid"
        );
        // (b) a plain top (no [Cyberdramon]/[Justimon] name, no [CS]) → no window, deleted.
        let mut g = base(1);
        g.players[0].battle.push(inst(1, &["BT23-055", "T-PT"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-OPT"]).with_effect_placement());
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 9 });
        assert_eq!(r, StepResult::Idle, "the inherited gate fails → no offer");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "deleted under a plain top"
        );
    }
}
