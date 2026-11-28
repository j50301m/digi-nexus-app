//! BT20-091 Cool Boy（クールボーイ） — Tamer / White / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Your Turn] When your Digimon are played or digivolve, if any of them have the [Royal Knight]
//!     trait, by suspending this Tamer, ＜Draw 1＞ and gain 1 memory.
//!   [Opponent's Turn] [Once Per Turn] When any of your Digimon with the [Royal Knight] trait would
//!     leave the battle area, you may play 1 [Omekamon] from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A for this card)
//!
//! References: §15-7.

use crate::card_query::catalog::bt20_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_091::OMEKAMON_GATE;
use crate::decision::prompt::catalog::bt20_091::OMEKAMON_PICK;
use crate::decision::prompt::catalog::bt20_091::SUSPEND_GATE;

/// A field Digimon with the [Royal Knight] trait (rule-trait aware).
fn royal_knight_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt20_091::PRINTED_1.matches(&d)
}

/// effect[0] `[Your Turn]` shared box: when one of your Digimon is played or digivolves with the
/// [Royal Knight] trait, by suspending this Tamer ＜Draw 1＞ + gain 1 memory.
const PLAYED_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // The triggering instance, from whichever half of the dual event fired.
        if !your_played_or_digivolved(ctx).into_iter().any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| royal_knight_digimon(&d))
        }) {
            return false;
        }
        // §15-7: the "by suspending this Tamer" cost is unavailable if it is already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![
                Op::Draw {
                    player: ctx.controller,
                    n: 1,
                },
                Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
            ]))
        }),
    }),
};

/// effect[1] `[Opponent's Turn][Once Per Turn]` board observer: when one of your [Royal Knight]
/// Digimon would leave the battle area, optionally play 1 [Omekamon] from your hand for free.
fn on_royal_knight_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (ctx.game.turn() != ctx.controller)
            && m.facts.as_ref().is_some_and(|d| {
                d.owner == ctx.controller && (d.is_digimon && d.matches_trait(&query::PRINTED_1))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&OMEKAMON_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &OMEKAMON_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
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

pub static CARD: CardDef = CardDef {
    number: "BT20-091",
    name: "クールボーイ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon are played or digivolve, if any of them have the [Royal Knight] trait, by suspending this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「ロイヤルナイツ」を持つなら、このテイマーをレストさせることで、≪1ドロー≫し、メモリー+1。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝擁有「皇家騎士」特徵，使此馴獸師休息，《1抽》、記憶體+1。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝拥有“皇家骑士”特征，则可将此驯兽师转换为休息状态，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your Digimon with the [Royal Knight] trait would leave the battle area, you may play 1 [Omekamon] from your hand without paying the cost.",
                "【相手のターン】[ターンに1回]特徴に「ロイヤルナイツ」を持つ自分のデジモンがバトルエリアを離れるとき、自分の手札から、「オメカモン」1枚をコストを支払わずに登場できる。",
                "【對方回合】［每回合1次］我方擁有「皇家騎士」特徵的數碼寶貝即將離開戰鬥區時，從我方手牌中，1張「奧米卡獸」不需耗費消耗值即可登場。",
                "【对方的回合】[每回合1次]当我方拥有“皇家骑士”特征的数码宝贝将要离开战斗区时，可以从我方的手牌中，不支付费用登场1张“奥米卡兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedOrYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAYED_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_royal_knight_would_leave(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Knight] Digimon played/digivolved into.
    static RK4: CardDef = CardDef {
        number: "T-RK4",
        name: "Royalナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    // A trait-less Digimon — playing it must NOT fire the [Your Turn] box.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OMEKAMON: CardDef = CardDef {
        number: "T-OME",
        name: "オメカモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The opponent's big attacker (deletes our Royal Knight in battle).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &RK4, &PLAIN4, &OMEKAMON, &BIG, &FILL])
    }

    // [Your Turn]: playing a [Royal Knight] Digimon → the Tamer suspends to ＜Draw 1＞ + gain 1 memory.
    #[test]
    fn play_royal_knight_suspends_tamer_for_draw_and_memory() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-091"]));
        g.players[0].hand = vec!["T-RK4".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the suspend gate was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended itself as the cost"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "＜Draw 1＞ happened"
        );
        // memory 10 − 4 (play T-RK4) + 1 (the effect's gain) = 7 (p0-signed positive).
        assert_eq!(
            c.memory, 7,
            "+1 memory from the effect (10 − 4 play + 1 gain)"
        );
    }

    // A trait-less play does NOT fire the [Your Turn] box (no gate).
    #[test]
    fn non_royal_knight_play_never_prompts() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-091"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "a trait-less play raises no decision"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Tamer is not suspended"
        );
    }

    // [Opponent's Turn] board observer: the opponent battle-deletes our [Royal Knight] → play
    // [Omekamon] from hand for free; the deletion still happens.
    #[test]
    fn royal_knight_leave_plays_omekamon_and_leave_still_happens() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-091"]));
        let mut rk = inst(2, &["T-RK4"]);
        rk.suspended = true; // a legal §11-2-7-1 attack target
        g.players[0].battle.push(rk);
        g.players[0].hand = vec!["T-OME".into()];
        g.players[1].battle.push(inst(9, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&OMEKAMON_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&OMEKAMON_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the [Omekamon] play gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Royal Knight left (deleted)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-RK4"),
            "the deleted Digimon is in the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OME")),
            "[Omekamon] was played for free"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-RK4"]));
        g.players[0].security = vec!["BT20-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-091")),
            "Cool Boy played from security for free"
        );
    }
}
