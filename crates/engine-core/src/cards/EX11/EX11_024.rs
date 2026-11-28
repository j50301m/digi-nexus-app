//! EX11-024 Cendrillmon（サンドリモン） — Digimon / Yellow / Lv.6 / DP 12000 / play cost 11 / Mega / Virus /
//!   [Puppet]/[LIBERATOR].
//! Digivolve: Yellow Lv.5: Cost 3.
//! [Effect]
//!   ＜Alliance＞ ＜Overclock ([Puppet] Trait)＞
//!   [On Play] [When Digivolving] You may play 1 level 4 or lower [Puppet] trait Digimon card from
//!     your hand without paying the cost. Then, you may play 1 [Familiar] Token for each of your
//!     opponent's Digimon. (Digimon/Yellow/3000 DP/[On Deletion] 1 of your opponent's Digimon gets
//!     -3000 DP for the turn.)
//!   [When Digivolving] [When Attacking] To 1 of your opponent's Digimon, give -3000 DP for the turn
//!     for each of your Digimon.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5811 — the several `[When Digivolving]` effects trigger SIMULTANEOUSLY on a digivolve, so the
//!     player chooses the activation order (engine-fixed simultaneous-trigger ordering).
//!
//! - ＜Alliance＞ = printed `Property::Alliance` (§16-24); ＜Overclock ([Puppet])＞ = printed
//!   `Property::Overclock { trait_: "パペット型" }` (§16-34, the end-of-turn attack-without-suspending
//!   window, engine-fixed). Only the printed icons here.
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (shared body): (1) an OPTIONAL "you may play 1
//!   level-≤4 [Puppet] Digimon from your hand for free" (labeled gate → card pick,
//!   `play_one_card_from_zones_gated(&[Hand])`); THEN (2) an OPTIONAL "you may play 1 [Familiar] Token
//!   for each of your opponent's Digimon" — a labeled yes/no gate, then `Op::CreateToken` count =
//!   opponent's field-Digimon count (a single op with `count = n`, the BT22-040 token idiom). Both
//!   halves are the SAME box, resolved sequentially.
//! - effect[2]/[3] `[When Digivolving]`/`[When Attacking]` (shared body): to 1 opponent Digimon, give
//!   -3000 DP for the turn PER your Digimon (`Op::ModifyDp { delta: -3000 × your-Digimon-count }`,
//!   snapshot at resolution). A mandatory single target (labeled pick when ≥1 candidate). Q5811: on a
//!   digivolve this and the effect[0]/[1] box trigger simultaneously (turn-player-ordered).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_024::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex11_024::PLAY_FAMILIAR_GATE;
use crate::decision::prompt::catalog::ex11_024::PLAY_PUPPET_GATE;

/// "level 4 or lower [Puppet] trait Digimon card" (the hand-play candidate).
fn level4_or_lower_puppet(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex11_024::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: play 1 level-≤4 [Puppet] from hand free; THEN play 1 [Familiar]
/// Token per opponent Digimon.
fn on_play_when_dig(ctx: &ActivationCtx) -> RunResult {
    let token = |ctx: &Ctx| -> RunResult {
        let opp_count = ctx.all_digimons(Filter::opponent_digimon()).len();
        if opp_count > 0 && ctx.pick_yesno_prompt(&PLAY_FAMILIAR_GATE)? {
            Ok(Outcome::Sequence(vec![Op::CreateToken {
                player: ctx.controller,
                token: "BT22-Familiar-Token".to_string(),
                count: opp_count as u8,
            }]))
        } else {
            Ok(Outcome::Nothing)
        }
    };
    match pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand],
        level4_or_lower_puppet,
        &PLAY_PUPPET_GATE,
    )? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], move |ctx, _| token(ctx))),
        None => token(ctx),
    }
}

/// `[When Digivolving]`/`[When Attacking]`: to 1 opponent Digimon, give -3000 DP for the turn per your
/// Digimon.
fn debuff_per_your_digimon(ctx: &Ctx) -> RunResult {
    let your_count = ctx.all_digimons(Filter::your_digimon()).len() as i32;
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000 * your_count,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-024",
    name: "サンドリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[
        Property::Alliance,
        Property::Overclock {
            trait_: "パペット型",
        },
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
                "[On Play] [When Digivolving] You may play 1 level 4 or lower [Puppet] trait Digimon card from your hand without paying the cost. Then, you may play 1 [Familiar] Token for each of your opponent's Digimon. (Digimon/Yellow/3000 DP/[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.)",
                "【登場時】【進化時】自分の手札から、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、相手のデジモン1体ごとに、「使い魔」（デジモン・黄・DP3000・【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。）トークン1体を登場できる。",
                "【登場時】【進化時】從我方手牌中，1張擁有「玩偶型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，對方每有1隻數碼寶貝，1隻「使役魔」（數碼寶貝・黃・DP3000・【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。）的指示物可以登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌。此后，对方的场上每存在1只数码宝贝，可以登场1只“使魔”（数码宝贝·黄色·DP3000·【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] To 1 of your opponent's Digimon, give -3000 DP for the turn for each of your Digimon.",
                "【進化時】【アタック時】ターン終了まで、相手のデジモン1体を自分のデジモン1体ごとに、DP-3000。",
                "【進化時】【攻擊時】在回合結束前，我方每有1隻數碼寶貝，對方1隻數碼寶貝的DP值-3000。",
                "【进化时】【攻击时】选择对方的1只数码宝贝，直到回合结束为止，我方的场上每存在1只数码宝贝，被选中的数码宝贝DP-3000。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_per_your_digimon(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_per_your_digimon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_familiar_token::CARD as FAMILIAR;

    // A [Puppet] Lv.3 hand card (the level-≤4 [Puppet] free-play target).
    static PUPPET3: CardDef = CardDef {
        number: "T-PUP3",
        name: "Puppet3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A Lv.5 base to digivolve Cendrillmon from.
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Opponent Digimon.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(CARD.properties.contains(&Property::Overclock {
            trait_: "パペット型"
        }));
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play] half 2: play 1 [Familiar] Token PER opponent Digimon (2 opponents → 2 tokens).
    #[test]
    fn on_play_makes_one_familiar_per_opponent_digimon() {
        // Hand is empty, so half 1 (the [Puppet] play) offers no gate at all and consumes no answer;
        // the single Bool(true) answers half 2's [Familiar]-token gate.
        let answers = [
            Answer::Bool(true), // opt into half 2 (the [Familiar] tokens)
        ];
        let reg = Registry::new(vec![&CARD, &OPP, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-024"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-024".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::CreateToken { count: 2, .. })),
                "plays 1 [Familiar] token per opponent Digimon (2), got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Play] (effect index 0) end-to-end: paying the printed play cost runs BOTH halves — the
    // free level-≤4 [Puppet] play, then 1 [Familiar] Token per opponent Digimon.
    #[test]
    fn on_play_end_to_end_plays_puppet_then_tokens() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &OPP, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-024".into(), "T-PUP3".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // half 1 gate
                Answer::Indices(vec![0]), // the [Puppet] Lv.3
                Answer::Bool(true),       // half 2 gate ([Familiar] Tokens)
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP3")),
            "the [Puppet] was played for free"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("BT22-Familiar-Token"))
                .count(),
            2,
            "1 [Familiar] Token per opponent Digimon"
        );
        assert_eq!(
            c.memory,
            12 - 11,
            "only Cendrillmon's own play cost was paid"
        );
    }

    // [When Digivolving] (effect index 1): the SAME body off the digivolve registration. Effect[2]
    // is simultaneously pending (Q5811) and resolves after it, so its -3000-per-your-Digimon count
    // already includes the Token this box just made.
    #[test]
    fn when_digivolving_makes_token_then_debuff_counts_it() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &LV5, &OPP, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["EX11-024".into()];
        g.players[0].deck = vec!["T-L5".into(); 3]; // §8-1-3 draw — never a [Puppet] candidate
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),      // pending picker: default order (Q5811)
                Answer::Bool(true),     // half 2 gate — half 1 has no candidate, so it never asks
                Answer::Iids(vec![10]), // effect[2]'s mandatory debuff target
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("BT22-Familiar-Token"))
                .count(),
            1,
            "1 [Familiar] Token for the single opponent Digimon"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            8000 - 6000,
            "-3000 × 2 of your Digimon (Cendrillmon + the Token it just made)"
        );
        assert_eq!(c.memory, 10 - 3, "the Yellow Lv.5 line cost 3");
    }

    // [When Attacking] (effect index 3) end-to-end: declaring the attack debuffs 1 opponent Digimon
    // by -3000 per your Digimon.
    #[test]
    fn when_attacking_debuff_end_to_end() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &OPP, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-024"]));
        g.players[0].battle.push(inst(2, &["T-PUP3"]));
        g.players[1].battle.push(inst(10, &["T-OPP"])); // the debuff target, not the attack target
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        g.players[1].deck = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Number(0),      // resolve the debuff before Alliance
                Answer::Iids(vec![10]), // the debuff target
                Answer::Iids(vec![]),   // decline ＜Alliance＞ (printed on Cendrillmon)
            ],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            8000 - 6000,
            "-3000 × 2 of your Digimon"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the attack went on to check security"
        );
    }

    // [When Attacking]: to 1 opponent Digimon, -3000 DP for the turn PER your Digimon.
    #[test]
    fn when_attacking_debuffs_per_your_digimon() {
        // 3 of your Digimon in play → -3000 × 3 = -9000.
        let answers = [Answer::Iids(vec![10])];
        let reg = Registry::new(vec![&CARD, &PUPPET3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-024"]));
        g.players[0].battle.push(inst(2, &["T-PUP3"]));
        g.players[0].battle.push(inst(3, &["T-PUP3"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-024".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Digimon(10),

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        );
        match debuff_per_your_digimon(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::ModifyDp {
                        iid: expected_instance_0,
                        delta: -9000,
                        duration: crate::DurationData::ThisTurn,
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                "-3000 × (3 of your Digimon) = -9000 to the opponent, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // End-to-end [When Digivolving]: digivolving into Cendrillmon debuffs an opponent Digimon by
    // -3000 × your-Digimon-count for the turn.
    #[test]
    fn when_digivolving_debuff_end_to_end() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["EX11-024".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the play halves
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // 1 of your Digimon (Cendrillmon itself) → -3000 × 1 = -3000 (8000 → 5000).
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            8000 - 3000,
            "the opponent Digimon got -3000 DP × your-Digimon-count for the turn"
        );
    }
}
