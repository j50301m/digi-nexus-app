//! BT19-072 LordKnightmon（ロードナイトモン） — Digimon / Purple·Black / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Holy Warrior]/[Royal Knight].
//! Digivolve: Purple·Black Lv.5: Cost 3 (the two single-colour OR lines of the dual-colour cost-area
//!   requirement, §4-24 — NEVER one `&[Purple,Black]` AND line).
//! [Effect]
//!   [On Play] [When Digivolving] You may play 1 level 4 or lower Digimon card from your trash without
//!     paying the cost.
//!   [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may change the
//!     attack target to 1 of your Digimon with the [Royal Knight] trait.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3133 — the [Opponent's Turn] redirect may switch the target to a Digimon that is unaffected by
//!   effects (the new target is not a "target of the effect" — only the attack is redirected).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_072::REDIRECT_GATE;
use crate::decision::prompt::catalog::bt19_072::REDIRECT_PICK;
use crate::decision::prompt::catalog::bt19_072::TRASH_GATE;

/// "a level 4 or lower Digimon card" — the [On Play]/[When Digivolving] trash play filter.
fn digimon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
}

// effect[0]/[1] [On Play]/[When Digivolving]: you may play 1 Lv≤4 Digimon from your trash for free.
fn play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], digimon_le4, &TRASH_GATE)
}

// effect[2] [Opponent's Turn][OPT]: when an opponent's Digimon attacks, you may redirect the attack to
// 1 of your [Royal Knight] Digimon (no cost; Q3133 the new target may be effect-immune).
fn redirect_attack(ctx: &ActivationCtx) -> RunResult {
    // The broadcast sweep already scopes this to the defending side; honour `[Opponent's Turn]`.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 of your Digimon with the [Royal Knight] trait" — the redirect candidates (incl. self).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| crate::card_query::catalog::bt19_072::TRAIT_EXACT_1.matches(&d))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REDIRECT_GATE, |ctx| {
        let Some(new_target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &REDIRECT_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(new_target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-072",
    name: "ロードナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 level 4 or lower Digimon card from your trash without paying the cost.",
                "【登場時】【進化時】自分のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方廢卡區中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may change the attack target to 1 of your Digimon with the [Royal Knight] trait.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を特徴に「ロイヤルナイツ」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為我方1隻擁有「皇家騎士」特徵的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只拥有“皇家骑士”特征的数码宝贝。",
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
                run: |ctx| play_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| redirect_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A weak suspended would-be original target (DP 3000).
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "single-colour OR lines only"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
    }

    // [On Play]: play a Lv≤4 Digimon from the trash for free (a Lv.5 is NOT a candidate).
    #[test]
    fn on_play_plays_le4_from_trash() {
        let reg = Registry::new(vec![&CARD, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11; // hard-play LordKnightmon (cost 11) → 11-11=0
        g.next_iid = 40;
        g.players[0].hand = vec!["BT19-072".into()];
        g.players[0].trash = vec!["T-LV5".into(), "T-LV4".into()]; // only the Lv.4 is a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|c| c == "T-LV4")
                            && !options.iter().any(|c| c == "T-LV5"),
                        "only Lv≤4"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV4")),
            "the Lv.4 was played from the trash for free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-LV5"),
            "the Lv.5 is untouched"
        );
    }

    // effect[1] [When Digivolving]: same play-from-trash body, driven by a real digivolve action.
    #[test]
    fn when_digivolving_plays_le4_from_trash() {
        let reg = Registry::new(vec![&CARD, &LV5, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-LV5"])); // Lv.5 purple digivolve source
        g.players[0].hand = vec!["BT19-072".into()];
        g.players[0].deck = vec!["T-LV5".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-LV5".into(), "T-LV4".into()]; // only the Lv.4 is a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|c| c == "T-LV4")
                            && !options.iter().any(|c| c == "T-LV5"),
                        "only Lv≤4"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LV4".to_string()]),
            "the Lv.4 was played from the trash for free via [When Digivolving]"
        );
    }

    // [Opponent's Turn][OPT]: redirect an opponent's attack to LordKnightmon itself (a [Royal Knight]).
    #[test]
    fn redirects_attack_to_royal_knight() {
        let reg = Registry::new(vec![&CARD, &WEAK, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-072"])); // LordKnightmon (DP 11000, [Royal Knight])
        let mut suspended = inst(2, &["T-WEAK"]); // the suspended original target (DP 3000)
        suspended.suspended = true;
        g.players[0].battle.push(suspended);
        g.players[1].battle.push(inst(10, &["T-ATK"])); // p1 attacker (DP 5000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the redirect
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&1),
                        "LordKnightmon (a [Royal Knight]) is a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![1])) // redirect onto LordKnightmon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost to the 11000 redirect target"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "LordKnightmon (the redirect target) survived"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original target was spared"
        );
    }
}
