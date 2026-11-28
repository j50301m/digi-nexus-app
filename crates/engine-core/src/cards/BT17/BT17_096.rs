//! BT17-096 Crimson Savior（紅蓮の救世主） — Option / Red / play 3.
//! [Effect] [Main] You may play 1 [Guilmon] or [Takato Matsuki] from your hand or trash without
//!   paying the cost. Then, place this card in the battle area.
//!   [All Turns] When an opponent's level 5 or higher Digimon is played, ＜Delay＞.
//!   ・1 of your Digimon may digivolve into a Digimon card with [Gallantmon] in its name in the hand
//!     without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Activate this card's [Main] effect.
//! Q&A:
//!   Q2884 — the ＜Delay＞ digivolve does NOT ignore the digivolution requirements; you can only
//!     digivolve into a [Gallantmon] whose printed line accepts the chosen source.
//!
//! - `[Security]`: "Activate this card's [Main] effect" — runs the SAME `[Main]` body (the play +
//!   place; ST24 sec=[Main] idiom).
//!
//! References: §16-17.

use crate::card_query::catalog::bt17_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_096::DELAY_GATE;
use crate::decision::prompt::catalog::bt17_096::DELAY_SOURCE_PICK;
use crate::decision::prompt::catalog::bt17_096::DELAY_TARGET_PICK;
use crate::decision::prompt::catalog::bt17_096::MAIN_GATE;

/// "[Guilmon] or [Takato Matsuki]" — name-contains, alias-aware (§A7).
fn guilmon_or_takato(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_GUILMON.matches(&d) || query::NAME_EXACT_2.matches(&d)
}

/// The hand slots `source` could digivolve into, narrowed to the [Gallantmon] name this prints.
fn gallantmon_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_096::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && query::NAME_CONTAINS_GALLANTMON.matches(&d)
        },
    )
}

/// The shared `[Main]` body (used by `[Main]` and by `[Security]` "Activate this card's [Main]").
fn main_play_then_place(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        guilmon_or_takato,
        &MAIN_GATE,
    )?;
    let mut ops: Vec<Op> = play.into_iter().collect();
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// The in-battle ＜Delay＞ observer (`When::WhenPlayed`): when an OPPONENT's Lv.5+ Digimon is played,
/// trash this Option + "1 of your Digimon may digivolve into a [Gallantmon] in hand for free" (reqs
/// enforced, Q2884).
fn delay_digivolve_into_gallantmon_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "an OPPONENT's Digimon is played"
        if player == ctx.controller {
            return false;
        }
        // "level 5 or higher Digimon" — read the just-played card's top.
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.is_digimon() && d.is_level_at_least(5))
        {
            return false;
        }
        true
    })
}

const DELAY_DIGIVOLVE_INTO_GALLANTMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §15-7-5: the §16-17 cost (trash this Option) is the whole offer test — whether any source can
        // accept a hand [Gallantmon] (Q2884) is the BENEFIT's candidate set, rebuilt post-cost below.

        // The Delay cost is separate from the optional ordinary effect-driven digivolution.
        // Its requirements and Would window still apply on the opponent's turn.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the candidates, the source and the line are read on the board
            // the cost left behind.
            let sources: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|s| !gallantmon_slots(ctx, s.clone()).is_empty())
                .collect();
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &DELAY_SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            // Hand [Gallantmon] the CHOSEN source can reach.
            let valid_targets = gallantmon_slots(ctx, source.clone());
            let opts: Vec<CardId> = valid_targets
                .iter()
                .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
                .collect();
            let Some(&tpos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &DELAY_TARGET_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = valid_targets.get(tpos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt17_096::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-096",
    name: "紅蓮の救世主",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 [Guilmon] or [Takato Matsuki] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「ギルモン」/「松田啓人」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「基爾獸」/「松田啟人」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“基尔兽”/“松田启人”。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an opponent's level 5 or higher Digimon is played, ＜Delay＞.・1 of your Digimon may digivolve into a Digimon card with [Gallantmon] in its name in the hand without paying the cost.",
                "【お互いのターン】Lv.5以上の相手のデジモンが登場したとき、≪ディレイ≫。・自分のデジモン1体を手札の名称に「デュークモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】對方Lv.5以上的數碼寶貝登場時，《延遲》。・我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「紅蓮騎士獸」的數碼寶貝卡。",
                "【双方的回合】当对方Lv.5或更高等级的数码宝贝登场时，《延迟》。\n·可以不支付费用将我方1只数码宝贝进化成手牌中的名称中包含“公爵兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_then_place(ctx),
        }),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    delay_digivolve_into_gallantmon_trigger,
                )),
                stages: &DELAY_DIGIVOLVE_INTO_GALLANTMON_STAGES,
            },
        ),
        // [Security] "Activate this card's [Main] effect."
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_play_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 red source the [Gallantmon] line accepts.
    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The [Gallantmon] hand target (Red Lv.4 line, cost 4).
    static GALLANTMON: CardDef = CardDef {
        number: "T-GALL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // An opponent Lv.5 Digimon (the trigger for the observer).
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Main]: play a [Guilmon] from hand for free, then place the Option in the battle area.
    #[test]
    fn main_plays_guilmon_then_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &GUILMON]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-GUIL"])); // a red Digimon (colour req)
        g.players[0].hand = vec!["BT17-096".into(), "T-GUIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-096")),
            "the Option landed in the battle area"
        );
    }

    // §15-7-5: the §16-17 trash cost is payable, so the gate is offered with no [Gallantmon] in hand
    // — the Option really goes to the trash and the digivolve half finds nothing.
    #[test]
    fn the_delay_gate_is_offered_with_no_gallantmon_in_hand() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &GALLANTMON, &OPP5]);
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        let mut opt = inst(1, &["BT17-096"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-GROWL"]));
        g.players[0].hand = vec![]; // no [Gallantmon] to digivolve into
        g.players[1].hand = vec!["T-OPP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — the trash cost is payable");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT17-096"),
            "the cost really was paid — the Option is in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("source")
                .stack()
                .last()
                .map(String::as_str),
            Some("T-GROWL"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // ＜Delay＞ observer: a turn AFTER placement, the opponent plays a Lv.5 Digimon → digivolve a
    // friendly source into [Gallantmon] in hand for free (reqs enforced).
    #[test]
    fn delay_digivolves_into_gallantmon_when_opp_plays_lv5() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &GALLANTMON, &OPP5]);
        let mut g = game();
        g.turn = 1; // opponent's turn; [All Turns] observer
        g.memory = -5;
        let mut opt = inst(1, &["BT17-096"]).with_effect_placement();
        opt.entered_turn = 1; // placed a previous turn (lock cleared)
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-GROWL"])); // the Lv.4 source
        g.players[0].hand = vec!["T-GALL".into()]; // the [Gallantmon] target
        g.players[0].deck = vec!["T-GROWL".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].hand = vec!["T-OPP5".into()]; // the opponent's Lv.5 to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GALL")),
            "a friendly Digimon digivolved into [Gallantmon] in hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT17-096"),
            "the ＜Delay＞ activation trashed the Option"
        );
    }

    #[test]
    fn delay_paid_can_decline_free_hand_digivolution() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &GALLANTMON, &OPP5]);
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        let mut opt = inst(1, &["BT17-096"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-GROWL"]));
        g.players[0].hand = vec!["T-GALL".into()];
        g.players[0].deck = vec!["T-GROWL".into(); 3];
        g.players[1].hand = vec!["T-OPP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut declined = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { min, .. } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(DELAY_SOURCE_PICK.text()));
                    assert_eq!(min, 0);
                    assert!(e.game().players[0].trash.iter().any(|c| c == "BT17-096"));
                    declined = true;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert!(declined);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 0);
        assert_eq!(c.players[0].hand, vec!["T-GALL"]);
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            &["T-GROWL"]
        );
    }

    // box2 [Security] "Activate this card's [Main] effect": runs the same play-then-place body.
    #[test]
    fn security_activates_main_effect() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GUILMON, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].hand = vec!["T-GUIL".into()];
        g.players[0].security = vec!["BT17-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GUIL")),
            "the [Guilmon] was played free from hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-096")),
            "the security reveal placed the Option in the battle area"
        );
    }
}
