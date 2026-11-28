//! EX12-057 Takutoumon（タクトウモン） — Digimon / Black·Yellow / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Shaman]/[Saneiketsu]/[Tentei Hachibushu]/[Shambala]/[SW].
//! Digivolve (standard): Black·Yellow Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Shambala] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] [Counter] [Once Per Turn] You may play 1 [Paishu] Token.
//!     (Digimon/Yellow/6000 DP/＜Blocker＞ ＜Guard＞ (When any of your other Digimon would leave
//!     the battle area by your opponent's effects, by deleting this Digimon, they don't leave.))
//!   [All Turns] [Once Per Turn] When any of your Digimon are played, ＜De-Digivolve 2＞ 1 of
//!     your opponent's Digimon. Then, 1 of their Digimon gets -6000 DP until their turn ends.
//! [Inherited] (none) / [Security] (none)
//!
//! References: Q6854, Q6855, Q6856, Q6857, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_057::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_057::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex12_057::TOKEN_GATE;

/// box1 (all three timings): "You may play 1 [Paishu] Token."
fn may_play_paishu(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "EX12-Paishu".into(),
        count: 1,
    }]))
}

/// box2 `[All Turns][OPT]`: when any of YOUR Digimon are played → ＜De-Digivolve 2＞ + -6000 DP.
fn on_your_digimon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        // The `AnyPlayed` broadcast reaches both boards — "any of YOUR Digimon" gates the subject.
        let CardPlayFacts { iid, .. } = play.receipt();
        if crate::find_instance(ctx.game, iid).is_none_or(|(owner, _)| owner != ctx.controller) {
            return false;
        }
        true
    })
}

fn on_your_digimon_played(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 2,
        });
    }
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration: until_their_turn_end(ctx),
        }]))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-057",
    name: "タクトウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::SANEIKETSU,
        crate::TypeTrait::TENTEI_HACHIBUSHU,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
            traits: &["シャンバラ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [Counter] [Once Per Turn]",
                "【登場時】【進化時】【カウンター】[ターン1回]",
                "【登場時】【進化時】【反擊】［每回合1次］",
                "【登场时】【进化时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [Counter] [Once Per Turn] You may play 1 [Paishu] Token. (Digimon/Yellow/6000 DP/＜Blocker＞ ＜Guard＞ (When any of your other Digimon would leave the battle area by your opponent's effects, by deleting this Digimon, they don't leave.))",
                "【登場時】【進化時】【カウンター】[ターン1回]「パイシュー」（デジモン・黄・DP6000・≪ブロッカー≫≪守護≫（他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンを消滅させることで、離れない））トークン1体を登場できる。",
                "【登場時】【進化時】【反擊】［每回合1次］1隻「白鼠」（數碼寶貝・黃・DP6000・《格擋》《守護》（我方其他數碼寶貝因對方的效果即將離開戰鬥區時，消滅此數碼寶貝，即不會離開。））的指示物可以登場。",
                "【登场时】【进化时】【反击】[每回合1次]可以登场1只“白鼠”（数码宝贝·黄色·DP6000·《阻挡者》《守护》（当我方其它数码宝贝因对方的效果将要离开战斗区时，可消灭此数码宝贝，并使其不会离开））的替代卡。",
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
                "[All Turns] [Once Per Turn] When any of your Digimon are played, ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, 1 of their Digimon gets -6000 DP until their turn ends.",
                "【お互いのターン】[ターン1回]自分のデジモンが登場したとき、相手のデジモン1体を≪退化2≫。その後、相手のターン終了まで、相手のデジモン1体をDP-6000。",
                "【雙方回合】［每回合1次］我方數碼寶貝登場時，將對方1隻數碼寶貝《退化2》。之後，在對方回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【双方的回合】[每回合1次]当我方的数码宝贝登场时，将对方的1只数码宝贝《退化2》。此后，直到对方的回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| may_play_paishu(ctx),
        };
        &[
            BOX_0.at(When::OnPlay),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::Counter),
            Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: Some(EffectCondition::AtTrigger(on_your_digimon_played_trigger)),
                    run: |ctx| on_your_digimon_played(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 15;
        g.next_iid = 100;
        g
    }

    static BIG_OPP: CardDef = CardDef {
        number: "T-BIG57",
        name: "T-BIG57",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER57",
        name: "T-UNDER57",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID4: CardDef = CardDef {
        number: "T-MID457",
        name: "T-MID457",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-BASE57",
        name: "T-BASE57",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &BIG_OPP,
            &UNDER,
            &MID4,
            &BASE5,
            &crate::cards::card_ex12_paishu::CARD,
        ])
    }

    #[test]
    fn on_play_plays_paishu_and_box2_chains_once() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-057".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER57", "T-MID457", "T-BIG57"]));
        g.players[1].battle.push(inst(11, &["T-BIG57"]));
        let mut e = Engine::new(g, &reg);
        // Playing 057 itself triggers box2 (Q6855) AND box1's gate. Pending order is engine-
        // chosen here (single-controller pendings resolve in queue order): box1 gate → yes →
        // Paishu plays → box2 (already pending from 057's own play) De-Digivolve pick → DP pick.
        // The Paishu play would RE-trigger box2, but its OPT key is already burned — exactly one
        // De-Digivolve happens.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut answered_gate = false;
        let mut answered_dedigi = false;
        let mut answered_dp = false;
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            // §16-12: the declaration can land anywhere in the sequence (it is raised
            // while the op is applied, not while the box runs), so answer it wherever it shows up
            // with the maximum — what the engine used to peel on its own.
            if let Some(DecisionKind::ChooseNumber { max, .. }) =
                e.decision().map(|d| d.kind.selection_kind().clone())
            {
                r = e.answer_choice(Answer::Number(max));
                continue;
            }
            // Answer in whatever order the engine asks: gate (Bool) first fails as Iids, so key
            // off the sequence — gate, then two picks.
            if !answered_gate {
                r = e.answer_choice(Answer::Bool(true));
                answered_gate = true;
            } else if !answered_dedigi {
                r = e.answer_choice(Answer::Iids(vec![10]));
                answered_dedigi = true;
            } else if !answered_dp {
                r = e.answer_choice(Answer::Iids(vec![11]));
                answered_dp = true;
            } else {
                panic!("unexpected extra decision");
            }
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "EX12-Paishu")),
            "box1 played the Paishu Token"
        );
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-UNDER57"],
            "box2 ＜De-Digivolve 2＞ exactly once (its OPT capped the Paishu-play re-trigger)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            2000,
            "8000 - 6000 until their turn ends"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play], a fresh
    // digivolve with its shared OPT key unburned actually plays the token.
    #[test]
    fn when_digivolving_plays_paishu_token() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE57"])); // Yellow Lv.5 — matches the digivolve req
        g.players[0].hand = vec!["EX12-057".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the token gate pauses");
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "EX12-Paishu")),
            "the Paishu Token was played"
        );
    }

    // Box coverage: the [Counter] registration (effect[2], same handler as box1) —
    // activated during the opponent's attack.
    #[test]
    fn counter_timing_plays_paishu_token() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10; // p0-axis: memory sits on the TURN PLAYER p1's side (§16-16)
        let mut target = inst(4, &["EX12-057"]);
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[1].battle.push(inst(10, &["T-BIG57"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the counter offer pauses");
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // activate the sole field [Counter]
        assert_eq!(r, StepResult::AwaitDecision, "the token gate pauses");
        r = e.answer_choice(Answer::Bool(true));
        // Q6857: the fresh unsuspended Paishu can block the ongoing attack — decline any such
        // follow-up so the test stays about the token play, not the block outcome.
        // Q6857: the fresh unsuspended Paishu (iid 100) is offered as a legal blocker — decline
        // (min 0) so the test stays about the token play, not the block outcome.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "EX12-Paishu")),
            "the Paishu Token was played via the [Counter]"
        );
    }

    #[test]
    fn new11_shared_key_blocks_a_second_timing_same_turn() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-057"]));
        g.players[0].battle.push(inst(2, &["EX12-057"]));
        g.set_top_use_count(1, 0, 1);
        assert_eq!(crate::Board::full(&g, 0).top_use_count(&reg, 1, 1), 1);
        assert_eq!(crate::Board::full(&g, 0).top_use_count(&reg, 2, 1), 0);
    }
}
