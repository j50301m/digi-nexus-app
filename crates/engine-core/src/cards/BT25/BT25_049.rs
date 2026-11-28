//! BT25-049 Armalizamon（アルマリザモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / Champion / Data /
//!   [Reptile]/[Glowing Dawn]/[BEATBREAK].
//! Digivolve: Green Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon.
//!   [Your Turn] [Once Per Turn] When you would use an Option card with the [Glowing Dawn] trait,
//!     by trashing the bottom face-down card under any of your Tamers, reduce the cost by 3.
//! [Inherited] ＜Piercing＞ (When this Digimon deletes your opponent's Digimon in battle while
//!   attacking, it checks security before the attack ends.)
//! [Security] (none)
//! JA: 【登場時】【進化時】相手のデジモン1体をレストできる。【自分のターン】[ターン1回]自分が
//!     特徴「グローイングドーン」を持つオプションカードを使用するとき、自分のテイマーの下にある
//!     裏向きのカードを下から1枚破棄することで、支払うコスト-3。
//!     ≪貫通≫
//! Q&A: none (official dump 2026-05: "no official Q&A for this card").

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_049::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt25_049::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt25_049::USE_COST_GATE;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 of the opponent's Digimon.
fn optional_suspend(ctx: &ActivationCtx) -> RunResult {
    // §1-3-3: only an unsuspended Digimon can transition to suspended.
    let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][OPT]` WouldBeUsed window: your [Glowing Dawn] Option use — by the under-Tamer
/// face-down trash, reduce the use cost by 3.
static WOULD_USE_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::WouldBeUsed { player, card } = &ctx.event else {
            return false;
        };
        if *player != ctx.controller {
            return false; // "when YOU would use"
        }

        if !ctx.registry.get(card).is_some_and(|d| {
            d.is_option_card()
                && glowing_dawn(&d, &crate::card_query::catalog::bt25_049::TRAIT_EXACT_1)
        }) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&USE_COST_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceUseCost(3)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-049",
    name: "アルマリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Glowing Dawn] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["グローイングドーン"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::REPTILE,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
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
                "[On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体をレストできる。",
                "【登場時】【進化時】可使對方1隻數碼寶貝休息。",
                "【登场时】【进化时】可以将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you would use an Option card with the [Glowing Dawn] trait, by trashing the bottom face-down card under any of your Tamers, reduce the cost by 3.",
                "【自分のターン】[ターン1回]自分が特徴「グローイングドーン」を持つオプションカードを使用するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-3。",
                "【我方回合】［每回合1次］使用我方擁有「灼熱黎明」特徵的行動卡時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-3。",
                "【我方的回合】[每回合1次]当我方将要使用拥有“光辉黎明”特征的选项卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-3。",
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
                run: |ctx| optional_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| optional_suspend(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeUsed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_USE_DISCOUNT_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green [Glowing Dawn] Option, use cost 5, no-op [Main].
    static GD_OPT: CardDef = CardDef {
        number: "T-GDOPT",
        name: "Dawnoption",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    // A green Option WITHOUT the trait — the window must not open.
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Plainoption",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(5),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Storemon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn tamer_with_store(iid: crate::Iid, stored: usize) -> Instance {
        let mut i = inst(iid, &["T-TAMER"], false);
        i.set_stored_facedown(vec!["T-FILL".into(); stored]);
        i
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // [On Play]: gate yes → the unsuspended opponent Digimon is suspended (an already-suspended
    // one is not offered).
    #[test]
    fn on_play_optionally_suspends() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-049".into()];
        g.players[1].battle.push(inst(5, &["T-FOE"], false));
        g.players[1].battle.push(inst(6, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    assert_eq!(options, vec![5], "only the unsuspended Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the picked opponent Digimon was suspended"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Armalizamon also offers the
    // optional suspend.
    #[test]
    fn when_digivolving_optionally_suspends() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].hand = vec!["BT25-049".into()];
        g.players[1].battle.push(inst(5, &["T-FOE"], false));
        g.players[1].battle.push(inst(6, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![5]))))],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the picked opponent Digimon was suspended"
        );
    }

    // The WouldBeUsed board window: pay the under-Tamer trash → the [Glowing Dawn] Option costs
    // 5 − 3 = 2; the OPT is spent, so a second use the same turn pays the full 5.
    #[test]
    fn gd_option_use_discount_with_opt() {
        let reg = Registry::new(vec![&CARD, &GD_OPT, &PLAIN_OPT, &TAMER, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-049"], false));
        g.players[0].battle.push(tamer_with_store(2, 2));
        g.players[0].hand = vec!["T-GDOPT".into(), "T-GDOPT".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the §15-7 cost gate pauses");
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid 5 − 3 = 2");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stored_facedown().len(),
            1,
            "one stored card paid the cost"
        );
        // Second use the same turn: the OPT key is spent — no window, full cost.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle,
            "OPT spent — no second window"
        );
        assert_eq!(
            e.committed().memory,
            10 - 2 - 5,
            "the 2nd use pays the full 5"
        );
    }

    // Fail-closed / scope: no Tamer store ⇒ no offer; a non-[Glowing Dawn] Option never opens
    // the window even with a payable cost.
    #[test]
    fn window_gates_on_store_and_trait() {
        let reg = Registry::new(vec![&CARD, &GD_OPT, &PLAIN_OPT, &TAMER, &FILL]);
        // No stored face-down card: the cost is unpayable — no prompt, full cost.
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-049"], false));
        g.players[0].battle.push(tamer_with_store(2, 0));
        g.players[0].hand = vec!["T-GDOPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle,
            "an unpayable cost is never offered"
        );
        assert_eq!(e.committed().memory, 10 - 5);

        // Wrong trait: no window at all.
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-049"], false));
        g.players[0].battle.push(tamer_with_store(2, 1));
        g.players[0].hand = vec!["T-POPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle,
            "a non-[Glowing Dawn] Option never opens the window"
        );
        assert_eq!(e.committed().memory, 10 - 5);
    }

    // Inherited ＜Piercing＞: live while Armalizamon is a digivolution card.
    #[test]
    fn inherited_piercing_grant() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-049", "T-FILL"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the buried Armalizamon grants ＜Piercing＞ to its host"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
