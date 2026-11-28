//! BT12-016 WarGrowlmon（メガログラウモン） — digimon / red / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: 【進化時】DP4000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、このデジモンは手札の名称に「デュークモン」を含むLv.6のデジモンカードにコストを支払って進化できる。この効果で進化するとき、支払う進化コスト-1。
//! Inherited: 【アタック終了時】[ターンに1回]相手のデジモンがいないとき、このデジモンが名称に「グラウモン」か「デュークモン」を含むなら、メモリー+2。
//! Security: (none)

use crate::card_query::catalog::bt12_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_016::DELETE_PICK;
use crate::decision::prompt::catalog::bt12_016::DIGIVOLVE_PICK;

fn gallantmon_lv6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(6)
        && query::PRINTED_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.self_iid.clone();
    // "Delete 1 of your opponent's Digimon with 4000 DP or less" — mandatory when a target exists.
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?;
    // "If no opponent's Digimon was deleted by this effect" — read from the applied report; the
    // digivolve-into clause is offered on the post-op board.
    delete_or_else(ctx, target, move |ctx| digivolve_into_gallantmon(ctx, me))
}

/// The "you may digivolve this Digimon into a level 6 [Gallantmon] in your hand" clause: a yes/no
/// gate (only while a candidate is in hand), the card pick, then the −1 discount + §8-1 digivolve.
fn digivolve_into_gallantmon(ctx: &Ctx, me: Option<Iid>) -> RunResult {
    let Some(me) = me else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let hand_cands = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 1 },
        gallantmon_lv6,
    );
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(hand_index, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
        .first()
        .and_then(|&pos| hand_cands.get(pos))
    else {
        return Ok(Outcome::Nothing);
    };
    // "reduce the digivolution cost by 1" then the standard §8-1 digivolve (reqs enforced, Q2146).
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: p,
        target: me,
        hand_index,
        payment: Payment::PrintedCost { discount: 1 },
        requirements: crate::effect_evolution::catalog::bt12_016::RESPECT.mode(),
        lines: LineScope::StandardActionRoutes,
        line_cost_cap: None,
    }]))
}

fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If your opponent has no Digimon in play"
    if !ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "and this Digimon has [Growlmon] or [Gallantmon] in its name"
    let named = top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| {
        d.matches_name(&query::NAME_CONTAINS_GROWLMON) || d.matches_name(&query::PRINTED_1)
    });
    if !named {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-016",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less. If no opponent's Digimon was deleted by this effect, you may digivolve this Digimon into a level 6 Digimon card with [Gallantmon] in its name in your hand for the digivolution cost. When this Digimon would digivolve by this effect, reduce the digivolution cost by 1.",
                "【進化時】DP4000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、このデジモンは手札の名称に「デュークモン」を含むLv.6のデジモンカードにコストを支払って進化できる。この効果で進化するとき、支払う進化コスト-1。",
                "【進化時】消滅對方1隻DP值4000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，此數碼寶貝可以耗費消耗值進化成手牌中名稱包含「紅蓮騎士獸」Lv.6的數碼寶貝卡。以此效果進化時，耗費進化消耗值-1。",
                "【进化时】消灭对方1只DP不高于4000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，可以支付费用将此数码宝贝进化成手牌中的名称中包含“公爵兽”的Lv.6数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] If your opponent has no Digimon in play, and this Digimon has [Growlmon] or [Gallantmon] in its name, gain 2 memory.",
                "【アタック終了時】[ターンに1回]相手のデジモンがいないとき、このデジモンが名称に「グラウモン」か「デュークモン」を含むなら、メモリー+2。",
                "【攻擊結束時】［每回合1次］場上不存在對方的數碼寶貝時，若此數碼寶貝的名稱包含「古拉獸」或「紅蓮騎士獸」，記憶體+2。",
                "【攻击结束时】[每回合1次]当对方的场上不存在数码宝贝时，若此数码宝贝的名称中包含“古拉兽”或“公爵兽”，则内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "グラウモン", // a [Growlmon]-name Lv.4 source (also exercises the inherited name gate)
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP4000: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GALLANTMON6: CardDef = CardDef {
        number: "T-G6",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with a 4000 opponent → delete it (no digivolve-into branch).
    #[test]
    fn when_digivolving_deletes_in_range() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP4000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT12-016".into()];
        g.players[0].deck = vec!["T-S4".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle.len(),
            0,
            "deleted the 4000 opp"
        );
    }

    // [When Digivolving] with NO in-range opponent → digivolve into a Lv.6 [Gallantmon] reduced by 1.
    #[test]
    fn when_digivolving_no_delete_digivolves_into_gallantmon() {
        let reg = Registry::new(vec![&CARD, &SRC4, &GALLANTMON6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT12-016".into(), "T-G6".into()];
        g.players[0].deck = vec!["T-S4".into(), "T-S4".into()]; // §8-1-3 draws
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-G6"),
            "WarGrowlmon digivolved into the Lv.6 Gallantmon"
        );
        // play of WarGrowlmon was a digivolve (cost 3) + Gallantmon line cost 4 − 1 discount = 3.
        // before = 10; WarGrowlmon digivolve onto SRC4 cost 3 → 7; Gallantmon 4-1=3 → 4. Net -6.
        assert_eq!(
            crate::memory_from(c, 0),
            before - 6,
            "digivolve 3 + (4-1) discounted"
        );
    }

    // (Q1814's family): the only ≤4000 target can't be deleted by effects — the pick is
    // still mandatory, the deletion is prevented, and "no opponent's Digimon was deleted by this
    // effect" is read from the applied report ⇒ the digivolve-into-[Gallantmon] gate opens (on the
    // post-op board) and, answered yes, WarGrowlmon digivolves into the Lv.6 card for cost 4−1.
    #[test]
    fn digivolve_into_gallantmon_offered_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &GALLANTMON6, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT12-016".into(), "T-G6".into()];
        g.players[0].deck = vec!["T-S4".into(), "T-S4".into()]; // §8-1-3 draws
        g.players[1].battle.push(inst(10, &["T-IMM"])); // 3000 ≤ 4000 ⇒ forced target, immune
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picked = false;
        let mut gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune target is still offered");
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    gate_seen = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            picked,
            "the delete pick is mandatory even for an immune target"
        );
        assert!(
            gate_seen,
            "chosen but not deleted ⇒ the digivolve-into gate is offered"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-G6"),
            "WarGrowlmon digivolved into the Lv.6 Gallantmon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 6,
            "digivolve 3 + (4-1) discounted"
        );
    }

    // inherited [End of Attack]: opponent has no Digimon + [Growlmon] name → gain 2 memory.
    // An inert security Option: no [Security] effect, no battle — the check just trashes it,
    // so the attack no longer wins outright (§1-2 would end the game before [End of Attack]).
    static SEC_INERT_TSEC016: CardDef = CardDef {
        number: "T-SEC016",
        name: "T-SEC016",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn inherited_end_of_attack_gains_two() {
        let reg = Registry::new(vec![&CARD, &SRC4, &SEC_INERT_TSEC016]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        // WarGrowlmon buried under a [Growlmon] top; opponent has no Digimon; attack the player.
        g.players[0].battle.push(inst(1, &["BT12-016", "T-S4"]));
        let before = crate::memory_from(&g, 0);
        g.players[1].security = vec!["T-SEC016".into()]; // keep the game undecided
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before + 2,
            "gained 2 memory (opp empty + [Growlmon] name)"
        );
    }
}
