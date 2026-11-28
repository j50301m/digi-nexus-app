//! BT25-070 Logamon（ロガモン） — Digimon / Black·Purple / Lv.4 / DP 6000 / play 5 / Sup./Appmon / Social /
//!   [Logoff].
//! Digivolve: 黒紫 Lv.3から3; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Main] [Once Per Turn] You may link 1 [Social], [Tool] or [Game] trait Digimon card from
//!     your trash or this Digimon's digivolution cards to this Digimon with the cost reduced by 1.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, delete 1 of your opponent's
//!     Digimon with a play cost of 4 or less.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [When Linking] 1 of your opponent's Digimon or Tamers can't unsuspend until
//!   their turn ends.
//! Security: (none)
//!
//! References: Q4581, Q6367, §1-3-9, §15-8-4, §8-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_070::DELETE_PICK;
use crate::decision::prompt::catalog::bt25_070::MAIN_LINK_PICK;
use crate::decision::prompt::catalog::bt25_070::RESTRICT_PICK;

/// The `[Main]` link candidates: [Social]/[Tool]/[Game] trait Digimon cards in the trash or this
/// Digimon's own digivolution cards whose `[Link Condition]` accepts this Digimon (Q6367).
fn main_link_candidates(ctx: &Ctx) -> Vec<(LinkCandidate, CardId)> {
    let Some(me) = ctx.self_iid.clone() else {
        return Vec::new();
    };
    let p = ctx.controller;

    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && (crate::card_query::catalog::bt25_070::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt25_070::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt25_070::TRAIT_EXACT_3.matches(&d))
        }) && ctx.link_condition_ok(c, p, &me) // Q6367: must carry ＜Link＞ accepting this host
    };
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if accept(c) {
                cands.push((LinkCandidate::Trash(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if accept(c) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
            }
        }
    }
    cands
}

/// The `[Main]` box's legality condition — don't surface (or burn the OPT of) a no-op activation.
fn main_link_available(ctx: &Ctx) -> bool {
    !main_link_candidates(ctx).is_empty()
}

/// `[Main][OPT]`: link 1 [Social]/[Tool]/[Game] Digimon card (trash / own digivolution cards) to
/// this Digimon with the cost reduced by 1.
fn main_link(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = main_link_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
    let Some((_, source)) = ctx
        .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &MAIN_LINK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };

    Ok(Outcome::Sequence(vec![Op::LinkCard {
        host: me,
        source,
        discount: 1, // "with the cost reduced by 1" (§1-3-9 floor at 0)
    }]))
}

/// `[Your Turn][OPT]` "when this Digimon gets linked, delete 1 opponent Digimon with a play cost
/// of 4 or less" (mandatory once linked).
fn when_linked_delete(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    // Mandatory — an empty pool auto-resolves. `max_play_cost` reads the EFFECTIVE play cost.
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(4),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[Link Effect][When Linking]`: 1 opponent Digimon or Tamer can't unsuspend until their turn
/// ends (mandatory).
fn when_linking_no_unsuspend(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // "Digimon or Tamers" — the card-type OR the AND-only `Filter` can't express (ST17-08 idiom).
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Unsuspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-070",
    name: "ロガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24 dual printed line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LOGOFF],
    attribute: Attribute::Social,
    form: Form::AppSuper,
    // §8-4: "[Offmon] & [Hackmon]: Cost 0" — the 2 ordered link-card/source pairs.
    app_fusion: &[
        AppFusionReq {
            link_card: "オフモン",
            from_name: "ハックモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ハックモン",
            from_name: "オフモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【自分のターン】[ターン1回]このデジモンがリンクしたとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] You may link 1 [Social], [Tool] or [Game] trait Digimon card from your trash or this Digimon's digivolution cards to this Digimon with the cost reduced by 1.",
                "【メイン】[ターン1回]自分のトラッシュかこのデジモンの進化元から、特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカード1枚をこのデジモンに支払うコスト-1でリンクできる。",
                "【主要】［每回合1次］從我方廢卡區中或從此數碼寶貝的進化元中，1張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡耗費消耗值-1即可與此數碼寶貝連線。",
                "【主要】[每回合1次]可以从我方废弃区中或此数码宝贝的进化源中，将1张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌以需支付的费用-1与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.",
                "【リンク時】相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【連線時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【链接时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        // [0] `[Main][Once Per Turn]` discounted link to self.
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(main_link_available)),
                run: |ctx| main_link(ctx),
            },
        ),
        // [1] `[Your Turn][Once Per Turn]` host-gets-linked → delete (N7 observer).
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_delete(ctx),
            },
        ),
        // [2] `[Link Effect][When Linking]` — fired for the just-attached Logamon link card.
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_no_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Social] Digimon link card whose ＜Link＞ hosts onto an [Appmon] (cost 2).
    static SOC: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::Social,
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // A [Social] Digimon card WITHOUT a ＜Link＞ box — Q6367: never offerable.
    static SOCNOLINK: CardDef = CardDef {
        number: "T-SOCNOLINK",
        name: "SocPlainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Social,
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An [Appmon] host for the link-effect test.
    static APP: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A [Main] helper Option that links the hand card at index 0 onto iid 1 for free.
    static LINKER: CardDef = CardDef {
        number: "T-LINKER",
        name: "Linkermon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::LinkCardWithPayment {
                        host: ctx.game.test_reference(1),
                        source: crate::LinkCardSourceData::Hand(0),
                        payment: Payment::WithoutPaying, // 「コストを支払わずに」
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // [Main] link (cost 2 − 1 = 1) → the AnyLinked box deletes an opp Digimon of play cost ≤4.
    #[test]
    fn main_link_then_delete_low_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &SOC, &SMALL, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-070"]));
        g.players[0].trash = vec!["T-SOC".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"]));
        g.players[1].battle.push(inst(11, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the play-cost ≤4 Digimon is legal");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            me.is_some_and(|i| i.links().iter().any(|l| l == "T-SOC")),
            "the trash card is linked to Logamon"
        );
        assert_eq!(crate::memory_from(c, 0), 5, "paid link cost 2 reduced by 1");
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the ≤4 play cost Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 one survives"
        );
    }

    // [Once Per Turn] on the [Main] box: a second activation the same turn is a no-op.
    #[test]
    fn main_link_is_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &SOC, &SMALL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-070"]));
        g.players[0].trash = vec!["T-SOC".into(), "T-SOC".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        for _ in 0..2 {
            let mut r = e.act(Action::ActivateMain { iid: 1 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            me.map(|i| i.links().len()),
            Some(1),
            "[Once Per Turn] — the second activation linked nothing"
        );
        assert_eq!(crate::memory_from(c, 0), 5, "only one link cost was paid");
    }

    // Q6367: a [Social] Digimon card without ＜Link＞ is not a candidate — no legal activation.
    #[test]
    fn main_link_requires_a_link_box() {
        let reg = Registry::new(vec![&CARD, &SOCNOLINK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-070"]));
        g.players[0].trash = vec!["T-SOCNOLINK".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(
            r,
            StepResult::Idle,
            "Q6367 — no candidate, the activation no-ops"
        );
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(me.is_some_and(|i| i.links().is_empty()), "nothing linked");
        assert_eq!(crate::memory_from(c, 0), 6, "nothing paid");
    }

    // [Link Effect][When Linking]: linking Logamon onto an [Appmon] restricts 1 opp Digimon/Tamer.
    #[test]
    fn when_linking_restricts_unsuspend() {
        let reg = Registry::new(vec![&CARD, &APP, &SMALL, &TAMER, &LINKER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-APP"]));
        g.players[0].hand = vec!["T-LINKER".into(), "BT25-070".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"]));
        g.players[1].battle.push(inst(11, &["T-TAMER"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut offered: Vec<crate::Iid> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = options;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            offered,
            vec![10, 11],
            "both the opp Digimon AND the Tamer are offerable"
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            host.is_some_and(|i| i.links().iter().any(|l| l == "BT25-070")),
            "Logamon linked onto the [Appmon] host"
        );
        let mods = crate::collect_modifiers(c, &reg, 11);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the chosen Tamer can't unsuspend until their turn ends"
        );
    }
}
