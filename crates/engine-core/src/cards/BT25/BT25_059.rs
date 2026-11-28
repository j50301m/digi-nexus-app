//! BT25-059 Ceresmon（ケレスモン） — Digimon / Green·Yellow / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS] (+ rule trait [Vegetation]).
//! Digivolve: Green·Yellow Lv.5: Cost 4 (§4-24 dual colour = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Vegetation]/[TS] trait: Cost 3
//!   (a trait OR = TWO alternative lines, the ST24-07 idiom).
//! [Effect]
//!   When this card would be played, if there are 2 or more suspended Digimon, reduce the cost
//!     by 5.
//!   [On Play] [When Digivolving] You may suspend up to 2 Digimon. Then, none of your suspended
//!     [Vegetation] or [TS] trait Digimon are affected by your opponent's Digimon effects until
//!     their turn ends.
//!   [All Turns] [Once Per Turn] When any Digimon suspend, to 1 of your opponent's Digimon, give
//!     -3000 DP until their turn ends for each suspended Digimon.
//!   (Rule) Trait: Has [Vegetation] Type.
//! (ja) このカードが登場するとき、レスト状態のデジモンが2体以上いるなら、支払うコスト-5。
//!   【登場時】【進化時】デジモン2体までをレストできる。その後、相手のターン終了まで、特徴
//!   「植物型」/「TS」を持つレスト状態の自分のデジモン全ては相手のデジモンの効果を受けない。
//!   【お互いのターン】[ターン1回]デジモンがレストしたとき、相手のターン終了まで、相手の
//!   デジモン1体をレスト状態のデジモン1体ごとに、DP-3000。〈ルール〉特徴:タイプ「植物型」を持つ。
//! Inherited / Security: (none)
//! Q&A: Q6350 — the "suspend up to 2" may take YOUR OWN or the opponent's Digimon (any side).
//!   Q6351-Q6356 — the "effects don't affect" family semantics (engine-native:
//!   `Immunity::OpponentDigimonEffects` via `Sim::immune_to_current_effect`; targeting stays
//!   legal, the application is what's blocked).
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_059::DRAIN_PICK;
use crate::decision::prompt::catalog::bt25_059::SUSPEND_PICK;

/// effect[0] `When::WouldBePlayed`: −5 while there are 2+ suspended Digimon (either side).
fn would_be_played_discount(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    if ctx
        .all_digimons(Filter::any_digimon().suspended(true))
        .len()
        < 2
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// effect[1]/[2] shared body: suspend up to 2 Digimon (any side), then shield your suspended
/// [Vegetation]/[TS] Digimon from the opponent's Digimon effects.
fn suspend_then_shield(ctx: &Ctx) -> RunResult {
    // "You may suspend up to 2 Digimon." — an up-to-N mass pick (label only, no gate).
    let picked =
        ctx.pick_digimons_prompt(Filter::any_digimon().suspended(false), 0, 2, &SUSPEND_PICK)?;
    let ops: Vec<Op> = Simultaneous::Suspend {
        targets: picked.clone(),
    }
    .into_ops();
    if ops.is_empty() {
        // Nothing suspended: the shield is judged on the board as it stands.
        return then_shield_suspended(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_shield_suspended(ctx)
    }))
}

/// "Then, none of your suspended [Vegetation] or [TS] trait Digimon are affected by your opponent's
/// Digimon's effects until the end of their turn." — unconditional, over the board AFTER the
/// suspends (§15-8-3-7): a Digimon step 1 really suspended is shielded, one whose suspend was
/// blocked (immunity, `Restriction::Suspend`) is not.
fn then_shield_suspended(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: Some(true),
        recipient: Some(AuraRecipient::AnyTrait(vec!["植物型".into(), "TS".into()])),
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: Some(Immunity::OpponentDigimonEffects),
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: until_their_turn_end(ctx),
    }]))
}

/// effect[3] `[All Turns][OPT]`: any Digimon suspended → -3000 DP × every suspended field
/// Digimon (both sides, counted at resolution) to 1 opponent Digimon.
fn on_any_suspend_drain(ctx: &Ctx) -> RunResult {
    let count = ctx
        .all_digimons(Filter::any_digimon().suspended(true))
        .len() as i32;
    if count == 0 {
        return Ok(Outcome::Nothing); // defensive: the trigger implies at least 1
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DRAIN_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon — the OPT key survives
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: (-3000i32).saturating_mul(count),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-059",
    name: "ケレスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["植物型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["植物型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend up to 2 Digimon. Then, none of your suspended [Vegetation] or [TS] trait Digimon are affected by your opponent's Digimon effects until their turn ends.",
                "【登場時】【進化時】デジモン2体までをレストできる。その後、相手のターン終了まで、特徴「植物型」/「TS」を持つレスト状態の自分のデジモン全ては相手のデジモンの効果を受けない。",
                "【登場時】【進化時】可使至多2隻數碼寶貝休息。之後，在對方回合結束前，我方全數擁有「植物型」/「TS」特徵休息狀態的數碼寶貝不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】可以将最多2只数码宝贝转换为休息状态。此后，直到对方的回合为止，我方所有拥有“植物型”/“TS”特征的休息状态数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon suspend, to 1 of your opponent's Digimon, give -3000 DP until their turn ends for each suspended Digimon.",
                "【お互いのターン】[ターン1回]デジモンがレストしたとき、相手のターン終了まで、相手のデジモン1体をレスト状態のデジモン1体ごとに、DP-3000。",
                "【雙方回合】［每回合1次］數碼寶貝休息時，在對方回合結束前，每有1隻休息狀態的數碼寶貝，對方1隻數碼寶貝的DP值-3000。",
                "【双方的回合】[每回合1次]当数码宝贝转换为休息状态时，选择对方的1只数码宝贝，直到对方的回合结束为止，场上每存在1只休息状态的数码宝贝，被选中的数码宝贝DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there are 2 or more suspended Digimon, reduce the cost by 5.",
                "このカードが登場するとき、レスト状態のデジモンが2体以上いるなら、支払うコスト-5。",
                "這張卡片登場時，若場上存在休息狀態的數碼寶貝2隻以上，耗費的消耗值-5。",
                "当此卡牌将要登场时，若场上存在2只或更多休息状态的数码宝贝，则需支付的费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_shield(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_shield(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_suspend_drain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A friendly [TS] Digimon — the shield recipient.
    static TS3: CardDef = CardDef {
        number: "T-TS3",
        name: "Ts3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A friendly plain Digimon — suspended, NOT a shield recipient.
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plain3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TS3, &PLAIN3, &OPP8, &FILL])
    }

    fn immune(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::collect_modifiers(g, reg, iid)
            .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
    }

    // The would-be-played discount: with 2 suspended Digimon (one per side) the play costs 7.
    #[test]
    fn would_be_played_reduces_cost_by_5_with_two_suspended() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TS3"], true));
        g.players[1].battle.push(inst(10, &["T-OPP8"], true));
        g.players[0].hand = vec!["BT25-059".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                // decline the OP suspends; the drain pick (if the OP suspended) won't come
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 12 - 7, "12 − 5 = 7 paid");
    }

    // [On Play]: suspend 2 (one yours-TS, one opponent's) → the just-suspended TS Digimon is
    // shielded; the two simultaneous suspends fire the [All Turns] box ONCE (one OPT key) and
    // the drain counts BOTH just-suspended Digimon.
    #[test]
    fn on_play_suspends_shields_and_fires_the_drain_once() {
        let reg = registry();
        let mut g = base();
        g.memory = 20;
        g.players[0].battle.push(inst(1, &["T-TS3"], false));
        g.players[0].battle.push(inst(2, &["T-PLN3"], false));
        g.players[0].hand = vec!["BT25-059".into()];
        g.players[1].battle.push(inst(10, &["T-OPP8"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut drain_count = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = if label.as_ref() == Some(&SUSPEND_PICK) {
                e.answer_choice(Answer::Iids(vec![1, 10]))
            } else {
                assert_eq!(label.as_ref(), Some(DRAIN_PICK.text()));
                drain_count += 1;
                e.answer_choice(Answer::Iids(vec![10]))
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            drain_count, 1,
            "two simultaneous suspends → ONE [Once Per Turn] fire"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "your TS Digimon was suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended (Q6350: any side)"
        );
        assert!(
            immune(c, &reg, 1),
            "the just-suspended [TS] Digimon is shielded"
        );
        assert!(!immune(c, &reg, 2), "the unsuspended plain Digimon is not");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            8000 - 6000,
            "the drain is -3000 × 2 suspended Digimon"
        );
    }

    // [When Digivolving] (effect index 2): digivolving into Ceresmon also suspends, shields, and
    // fires the drain.
    #[test]
    fn when_digivolving_suspends_shields_and_fires_the_drain() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &TS3, &PLAIN3, &OPP8, &FILL]);
        let mut g = base();
        g.memory = 20;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].battle.push(inst(2, &["T-TS3"], false));
        g.players[0].hand = vec!["BT25-059".into()];
        g.players[1].battle.push(inst(10, &["T-OPP8"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = if label.as_ref() == Some(&SUSPEND_PICK) {
                e.answer_choice(Answer::Iids(vec![2, 10]))
            } else {
                assert_eq!(label.as_ref(), Some(DRAIN_PICK.text()));
                e.answer_choice(Answer::Iids(vec![10]))
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "your TS Digimon was suspended"
        );
        assert!(
            immune(c, &reg, 2),
            "the just-suspended [TS] Digimon is shielded"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            8000 - 6000,
            "the drain is -3000 × 2 suspended Digimon"
        );
    }

    // Declining the whole up-to-2 pick still shields an ALREADY-suspended [TS] Digimon (the
    // "Then" half is unconditional).
    #[test]
    fn declining_the_suspends_still_shields_already_suspended() {
        let reg = registry();
        let mut g = base();
        g.memory = 20;
        g.players[0].battle.push(inst(1, &["T-TS3"], true)); // already suspended
        g.players[0].hand = vec!["BT25-059".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            let d = e.decision().expect("decision");
            assert_eq!(d.prompt.label.as_ref(), Some(SUSPEND_PICK.text()));
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            immune(c, &reg, 1),
            "the already-suspended [TS] Digimon is shielded even with 0 picks"
        );
    }
}
