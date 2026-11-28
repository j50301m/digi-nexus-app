//! BT21-025 Lamiamon（ラミアモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Dragonkin]·[LIBERATOR].
//! Digivolve: Red Lv.4: Cost 3.
//! [Effect]
//!   ＜Progress＞ (While attacking, your opponent's effects don't affect this Digimon.)
//!   [Your Turn] [Once Per Turn] When any of your [Reptile] or [Dragonkin] trait Digimon's attack
//!     targets change, trash your opponent's top security card.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your opponent's security is removed from, you may play 1
//!     [Reptile] or [Dragonkin] trait Digimon card with 5000 DP or less from your hand without paying
//!     the cost.
//! [Security] (none)
//! Q&A: Q4535 — on a simultaneous security check, [Security] effects activate first; other triggered
//!   effects (here the inherited "when security removed") follow, turn player first.
//!
//! References: §11-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_025::PLAY_GATE;

/// "a [Reptile] or [Dragonkin] trait Digimon card with 5000 DP or less".
fn reptile_dragonkin_le5000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_dp_at_most(5000)
        && (crate::card_query::catalog::bt21_025::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_025::TRAIT_EXACT_2.matches(&d))
}

/// `[Your Turn][OPT]` `When::TargetSwitched`: when one of the controller's [Reptile]/[Dragonkin]
/// Digimon's attack target changes, trash the opponent's top security card.
fn on_target_switched(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::TargetSwitched { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "any of YOUR [Reptile]/[Dragonkin] Digimon" — the switched attacker is own-side and matches.
    let own = crate::find_instance(ctx.game, &attacker).is_some_and(|(p, _)| p == ctx.controller);
    let trait_ok = top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| {
        crate::card_query::catalog::bt21_025::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_025::TRAIT_EXACT_2.matches(&d)
    });
    if !own || !trait_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

/// inherited `[All Turns][OPT]` `When::WhenSecurityRemoved`: when the OPPONENT's security is removed
/// from, you may play 1 [Reptile]/[Dragonkin] Digimon ≤5000 from hand for free.
fn inherited_on_opp_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], reptile_dragonkin_le5000, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-025",
    name: "ラミアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::LIBERATOR],
    // N8: ＜Progress＞ — "while attacking, your opponent's effects don't affect this Digimon"
    // (engine-fixed at `Sim::immune_to_current_effect`, scoped to this card's own attack window).
    properties: &[Property::Progress],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your [Reptile] or [Dragonkin] trait Digimon's attack targets change, trash your opponent's top security card.",
                "【自分のターン】[ターンに1回]特徴に「爬虫類型」/「竜人型」を持つ自分のデジモンのアタックの対象が変更されたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］我方擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝的攻擊對象變更時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当我方拥有“爬虫类型”/“龙人型”特征的数码宝贝的攻击对象被变更时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your opponent's security is removed from, you may play 1 [Reptile] or [Dragonkin] trait Digimon card with 5000 DP or less from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]相手のセキュリティが減ったとき、自分の手札から、特徴に「爬虫類型」/「竜人型」を持つDP5000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］對方安全區卡片減少時，從我方手牌中，1張擁有「爬蟲類型」/「龍人型」特徵DP值5000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当对方的安防卡牌减少时，可以从我方的手牌中，不支付费用登场1张拥有“爬虫类型”/“龙人型”特征且DP不高于5000的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REPTILE_LE5: CardDef = CardDef {
        number: "T-REP",
        name: "Repmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };

    // A strong surviving attacker top, so a buried Lamiamon stays alive after the security battle.
    static STRONG: CardDef = CardDef {
        number: "T-STR",
        name: "Strongmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0] `[Your Turn][OPT]` `When::TargetSwitched`: when one of YOUR [Dragonkin] Digimon's attack
    // target switches (here via a test attacker's unconditional `Op::SwitchAttackTarget`), trash the
    // opponent's top security card. Lamiamon itself doesn't need to be the attacker — any own-side
    // [Reptile]/[Dragonkin] attacker qualifies.
    static SWITCHER: CardDef = CardDef {
        number: "T-SW25",
        name: "Switchmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DRAGONKIN],
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::Attacking {
                        target: crate::AttackTargetData::Digimon(cur),
                        ..
                    } = &ctx.event
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    let cur = cur.clone();
                    let others: Vec<crate::InstanceRef> =
                        ctx.all_digimons(crate::FilterData::opponent_digimon().exclude(Some(cur)));
                    match others.into_iter().next() {
                        Some(new_target) => Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::SwitchAttackTarget {
                                target: crate::AttackTargetData::Digimon(new_target),
                            },
                        ])),
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn target_switched_trashes_opp_top_security() {
        let reg = Registry::new(vec![&CARD, &SWITCHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SW25"], false)); // the attacker (own [Dragonkin])
        g.players[0].battle.push(inst(2, &["BT21-025"], false)); // Lamiamon (the reactor)
        g.players[1].battle.push(inst(10, &["T-SW25"], true)); // initial target (suspended)
        g.players[1].battle.push(inst(11, &["T-SW25"], false)); // switch destination
        g.players[1].security = vec!["T-SW25".into()]; // opponent's top security (to be trashed)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the opponent's top security was trashed on the target switch"
        );
    }

    #[test]
    fn static_data() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 3);
        assert!(reptile_dragonkin_le5000(LiveCard::loose(&REPTILE_LE5)));
    }

    // inherited [All Turns][OPT]: when the opponent's security is removed (here a strong attacker over a
    // buried Lamiamon attacks the player, beating the 5000 Security Digimon and surviving), play a
    // [Reptile] ≤5000 from hand for free.
    #[test]
    fn inherited_plays_reptile_on_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &REPTILE_LE5, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        // A 12000 attacker (iid 1) with Lamiamon buried under it (inherited box live). It beats the
        // 5000 Security Digimon and survives, so the buried Lamiamon fires its WhenSecurityRemoved box.
        let mut atk = inst(1, &["BT21-025", "T-STR"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-REP".into()];
        g.players[1].security = vec!["T-REP".into()]; // a 5000 Security Digimon (beaten by 12000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Two Repmon now on the field (the attacker's host stack top is T-REP; the freshly-played one).
        let repmon_tops = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("T-REP"))
            .count();
        assert!(
            repmon_tops >= 1,
            "a [Reptile] ≤5000 was played for free on opp-security-removed"
        );
    }
}
