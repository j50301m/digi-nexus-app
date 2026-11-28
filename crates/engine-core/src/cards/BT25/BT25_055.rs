//! BT25-055 Deramon（デラモン） — Digimon / Green / Lv.5 / DP 6000 / play 6 / Ultimate / Data /
//!   [Avian]/[Iliad]/[TS].
//! Digivolve: Green Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait:
//!   Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. Then, if there are 2 or more suspended
//!     Digimon, 1 of your Digimon may unsuspend.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, you may play 1 4000 DP or lower
//!     Digimon card with [Vegetation], [Plant], [Avian] or [Bird] in any of its traits or the [TS]
//!     trait from your hand without paying the cost.
//!   (Rule) Trait: Has [Vegetation] Type.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change
//!     the attack target to 1 of your suspended Digimon.
//! [Security] (none)
//! Q&A: Q6338 — the suspend may target EITHER player's Digimon. Q6339 — the playable set is a
//!   Digimon card at ≤4000 DP with [Vegetation]/[Plant]/[Avian]/[Bird] in ANY trait, OR one at
//!   ≤4000 DP with the [TS] trait.
//!
//! References: §4-23.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_055::SUSPEND_PICK;

use crate::decision::prompt::catalog::bt25_055::PLAY_GATE;
use crate::decision::prompt::catalog::bt25_055::PLAY_PICK;
use crate::decision::prompt::catalog::bt25_055::SWITCH_GATE;
use crate::decision::prompt::catalog::bt25_055::SWITCH_PICK;
use crate::decision::prompt::catalog::bt25_055::UNSUSPEND_PICK;

/// Q6339: 「DP4000以下の、特徴に「植物型」/「鳥」を含むか特徴「TS」を持つデジモンカード」.
fn playable_hand_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.dp().matches(|dp| dp <= 4000)
        && (crate::card_query::catalog::bt25_055::TRAIT_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt25_055::TRAIT_CONTAINS_2.matches(&d)
            || crate::card_query::catalog::bt25_055::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: optional suspend (either side, Q6338); then on ≥2 suspended
/// (post-suspend) 1 of your Digimon may unsuspend.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return then_may_unsuspend_at_two(ctx);
    }
    let Some(s) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return then_may_unsuspend_at_two(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: s }],
        |ctx, _applied| then_may_unsuspend_at_two(ctx),
    ))
}

/// "Then, if there are 2 or more suspended Digimon, 1 of your Digimon may unsuspend" — the count
/// is read on the board the suspend left (§15-8-3-7).
fn then_may_unsuspend_at_two(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::any_digimon().suspended(true))
        .len()
        < 2
    {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    let un = ctx.all_digimons(Filter::your_digimon());
    if un.is_empty() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(un, 0, 1, &UNSUSPEND_PICK)?
            .first()
            .map(|u| vec![Op::Unsuspend { iid: u.clone() }])
            .unwrap_or_default(),
    ))
}

/// `[All Turns][OPT]` `When::WhenSuspended` (this Digimon, any cause): you may play a qualifying
/// ≤4000 DP Digimon card from your hand for free.
fn when_this_suspends(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(playable_hand_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j).cloned())
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: ctx.controller,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[Opponent's Turn][OPT]`: when an opponent Digimon attacks, you may switch the
/// attack target to 1 of your suspended Digimon.
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.all_digimons(Filter::your_digimon().suspended(true));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SWITCH_GATE, |ctx| {
        let Some(t) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(t),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-055",
    name: "デラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AVIAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["植物型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to 1 of your suspended Digimon.",
                "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をレスト状態の自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為我方1隻休息狀態的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只休息状态的数码宝贝。",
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
                "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, if there are 2 or more suspended Digimon, 1 of your Digimon may unsuspend.",
                "【登場時】【進化時】デジモン1体をレストできる。その後、レスト状態のデジモンが2体以上いるなら、自分のデジモン1体をアクティブにできる。",
                "【登場時】【進化時】可使1隻數碼寶貝休息。之後，若場上存在休息狀態的數碼寶貝2隻以上，我方1隻數碼寶貝可置為活動狀態。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，若场上存在2只或更多休息状态的数码宝贝，则可以将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, you may play 1 4000 DP or lower Digimon card with [Vegetation], [Plant], [Avian] or [Bird] in any of its traits or the [TS] trait from your hand without paying the cost.",
                "【お互いのターン】[ターン1回]このデジモンがレストしたとき、自分の手札から、DP4000以下の、特徴に「植物型」/「鳥」を含むか特徴「TS」を持つデジモンカード1枚をコストを支払わず登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方手牌中，1張DP值4000以下、含有「植物型」/「鳥」特徵或擁有「TS」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可以从我方的手牌中，不支付费用登场1张DP不高于4000的，特征中包含“植物型”/“鸟”或拥有“TS”特征的数码宝贝卡牌。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_this_suspends(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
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
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ≤4000 DP [Vegetation] hand card (playable by the [All Turns] box).
    static VEG: CardDef = CardDef {
        number: "T-VEG",
        name: "Vegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    // A [Vegetation] card OVER the DP line — never playable.
    static VEG5K: CardDef = CardDef {
        number: "T-VEG5",
        name: "Vegfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    static FRIEND: CardDef = CardDef {
        number: "T-FR",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 3)
        );
        assert!(CARD.rule_traits.contains(&"植物型"));
        assert!(playable_hand_digimon(LiveCard::loose(&VEG)));
        assert!(
            !playable_hand_digimon(LiveCard::loose(&VEG5K)),
            "5000 DP is over the line"
        );
        assert!(
            !playable_hand_digimon(LiveCard::loose(&FRIEND)),
            "no qualifying trait"
        );
    }

    // [On Play]: suspend the opponent's Digimon (Q6338 either side); with one of yours already
    // suspended the count reaches 2 → your suspended Digimon may unsuspend.
    #[test]
    fn on_play_suspend_then_unsuspend_yours() {
        let reg = Registry::new(vec![&CARD, &OPP, &FRIEND]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-055".into()];
        g.players[0].battle.push(inst(2, &["T-FR"], true)); // yours, pre-suspended
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&SUSPEND_PICK) {
                        // Q6338: both sides offered.
                        assert!(options.contains(&10) && options.contains(&40));
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert_eq!(label.as_ref(), Some(UNSUSPEND_PICK.text()));
                        assert!(options.contains(&2));
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "your pre-suspended Digimon unsuspended"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Deramon also suspends, then
    // unsuspends yours (≥2 suspended).
    #[test]
    fn when_digivolving_suspend_then_unsuspend_yours() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP, &FRIEND]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].battle.push(inst(2, &["T-FR"], true)); // yours, pre-suspended
        g.players[0].hand = vec!["BT25-055".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    if label.as_ref() == Some(&SUSPEND_PICK) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert_eq!(label.as_ref(), Some(UNSUSPEND_PICK.text()));
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "your pre-suspended Digimon unsuspended"
        );
    }

    // [All Turns][OPT]: Deramon's own attack declaration suspends it → the box fires and plays
    // the ≤4000 [Vegetation] hand card for free (the 5000 DP one is not offered).
    #[test]
    fn attack_suspend_fires_free_play() {
        let reg = Registry::new(vec![&CARD, &VEG, &VEG5K, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-055"], false));
        g.players[0].hand = vec!["T-VEG5".into(), "T-VEG".into()];
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-VEG".to_string()], "only the ≤4000 DP card");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-VEG")),
            "the ≤4000 DP [Vegetation] card was played for free"
        );
        assert_eq!(
            c.memory, 10,
            "the play cost nothing (the attack itself is free)"
        );
    }

    // Inherited [Opponent's Turn][OPT] (as an UNDER-card): the opponent attacks the player → the
    // attack target switches to your suspended Digimon, which then takes the battle.
    #[test]
    fn inherited_redirects_attack_to_suspended_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &TOP, &FRIEND, &FILL]);
        let mut g = base();
        g.turn = 1; // opponent's turn (P1 acts) — memory on the P0-view axis goes negative
        g.memory = -3;
        g.players[0]
            .battle
            .push(inst(1, &["BT25-055", "T-TOP"], false)); // buried carrier
        g.players[0].battle.push(inst(2, &["T-FR"], true)); // your suspended Digimon (DP 4000)
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // 5000 DP attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2], "only your suspended Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "the player was never hit");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the redirected battle deleted your suspended 4000 DP Digimon"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker survived"
        );
    }

    // The count and the unsuspend candidates read the board the suspend really left: a barred
    // suspend on an immune opponent neither counts nor unlocks the unsuspend.
    #[test]
    fn a_barred_suspend_neither_counts_nor_unlocks_the_unsuspend() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(12),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &FRIEND, &IMMUNE]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-055".into()];
        g.players[0].battle.push(inst(2, &["T-FR"], true)); // yours, the only real suspended one
        g.players[1].battle.push(inst(10, &["T-IMM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&UNSUSPEND_PICK) => {
                    panic!("only one Digimon is really suspended — no unsuspend may follow");
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && !i.suspended)
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "nothing unsuspended"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_both_choices_keep_same_state_targets_and_real_count() {
        let plain = &crate::cards::card_st1_03::CARD;
        let registry = Registry::new(vec![&CARD, plain]);
        for (suspend, unsuspend) in [(Some(10), Some(2)), (Some(11), Some(3)), (None, None)] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let (mut saw_suspend, mut saw_unsuspend) = (false, false);
            selection_b_drive(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        saw_suspend = true;
                        selection_b_options(d, &[2, 3, 100, 10, 11]);
                        selection_b_pick(suspend)
                    } else if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw_unsuspend = true;
                        selection_b_options(d, &[2, 3, 100]);
                        selection_b_pick(unsuspend)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw_suspend && saw_unsuspend);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (unsuspend != Some(3)))
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10 && i.suspended)
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (suspend == Some(11)))
            );
        }
        let mut game = selection_b_game();
        game.players[0].hand = vec![CARD.number.into()];
        game.players[1].battle = vec![selection_b_instance(10, &[plain.number], true)];
        let mut engine = Engine::new(game, &registry);
        let mut unsuspend = false;
        selection_b_drive(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
            |d, _| {
                if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                    selection_b_pick(Some(10))
                } else {
                    unsuspend |= d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text());
                    selection_b_default(d)
                }
            },
        );
        assert!(
            !unsuspend,
            "choosing an already-rested card does not inflate the two-rested count"
        );
    }
}
