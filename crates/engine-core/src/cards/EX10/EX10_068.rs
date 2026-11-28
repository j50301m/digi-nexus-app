//! EX10-068 Digimon Emperor（デジモンカイザー） — Tamer / White / play cost 5.
//! [Effect]
//!   [Start of Your Main Phase] For every 2 colors your opponent's Digimon and Tamers have, gain 1
//!     memory.
//!   [On Play] Delete 1 of your opponent's play cost 5 or lower Digimon. Then, by returning 1 Digimon
//!     card from your opponent's trash to the bottom of the deck, from your hand or trash and without
//!     paying the cost, you may play 1 level 4 or lower Digimon card with the same color as the card
//!     this effect returned.
//!   (Rule) Name: Also treated as [Ken Ichijoji].
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5181 — returning a blue/green 2-colour Digimon lets you play a level-4-or-lower Digimon that
//!   includes blue OR green in ANY of its colours. Q5182 — "the same color" = a card sharing ≥1 colour
//!   with the returned card.
//!
//! References: §15-7, §15-7-5, §2-3, §6-2-1-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_068::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_068::PLAY_PICK;
use crate::decision::prompt::catalog::ex10_068::RETURN_GATE;
use crate::decision::prompt::catalog::ex10_068::RETURN_PICK;

/// effect[0] `[Start of Your Main Phase]`: +1 memory per 2 distinct colours across the opponent's
/// battle-area Digimon AND Tamers.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    // Distinct colours across the opponent's field (Digimon + Tamer tops), effective-colour aware.
    let mut colors: Vec<Color> = Vec::new();
    for inst in ctx.game.battle(opp) {
        let is_dig_or_tamer = top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() || d.is_tamer());
        if !is_dig_or_tamer {
            continue;
        }
        for c in ctx.game.effective_colors(ctx.registry, &inst.iid()) {
            if !colors.contains(&c) {
                colors.push(c);
            }
        }
    }
    let gain = (colors.len() / 2) as i32;
    if gain == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: gain,
    }]))
}

/// effect[1] `[On Play]`: delete an opp ≤5-cost Digimon, then optionally return an opp-trash Digimon to
/// the opp deck bottom to free-play a same-colour ≤Lv4 Digimon from your hand/trash.
static ON_PLAY_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // "Delete 1 of your opponent's play cost 5 or lower Digimon" (mandatory single pick if any exist).
        let del_cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(5));
        if !del_cands.is_empty()
            && let Some(target) = ctx
                .pick_from_iids_prompt(del_cands, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Delete { iid: target });
        }

        Ok(ops)
    },
    next: &RETURN_COST_STAGES,
};

static RETURN_COST_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: true,
        accept: |d| d.printed_card_type() == CardType::Digimon,
        count: CostCardCount::Exact(1),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let colors = paid
            .applied()
            .returned_cards(0)
            .first()
            .and_then(|id| ctx.registry.get(id))
            .map_or(&[][..], |d| d.printed_colors());
        play_same_color(ctx, colors)
    }),
});

fn play_same_color(ctx: &Ctx, colors: &[Color]) -> RunResult {
    let is_target = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 4)
                && d.printed_colors().iter().any(|col| colors.contains(col))
        })
    };
    let mut candidates = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if is_target(c) {
            candidates.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(ctx.controller).iter().enumerate() {
        if is_target(c) {
            candidates.push((Zone::Trash, i, c.clone()));
        }
    }
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let cards = candidates.iter().map(|(_, _, c)| c.clone()).collect();
    let zones = candidates
        .iter()
        .map(|(z, _, _)| match z {
            Zone::Trash => CardZone::Trash,
            _ => CardZone::Hand,
        })
        .collect();
    let Some((zone, index, _)) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_zoned_prompt(cards, zones, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&j| candidates.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: ctx.controller,
        zone,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-068",
    name: "デジモンカイザー",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(5),
    also_named: &["一乗寺賢"],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] For every 2 colors your opponent's Digimon and Tamers have, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンとテイマーの色2色ごとに、メモリー+1。",
                "【我方主要階段開始時】對方的數碼寶貝和馴獸師每有2種顏色，記憶體+1。",
                "【我方的主要阶段开始时】对方的数码宝贝和驯兽师每有2种颜色，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's play cost 5 or lower Digimon. Then, by returning 1 Digimon card from your opponent's trash to the bottom of the deck, from your hand or trash and without paying the cost, you may play 1 level 4 or lower Digimon card with the same color as the card this effect returned.",
                "【登場時】登場コスト5以下の相手のデジモン1体を消滅させる。その後、相手のトラッシュから、デジモンカード1枚をデッキの下に戻すことで、自分の手札/トラッシュから、この効果で戻したカードと同じ色のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】消滅對方1隻登場消耗值5以下的數碼寶貝。之後，從對方廢卡區中，將1張數碼寶貝卡放回卡組下面，從我方手牌/廢卡區中，1張和以此效果放回的卡片顏色相同Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】消灭对方1只登场费用不高于5的数码宝贝。此后，可从对方的废弃区中，将1张数码宝贝卡牌放回到其卡组的最下方，并可以从我方的手牌/废弃区中，不支付费用登场1张颜色与通过此效果放回的卡牌颜色相同且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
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

    // Opponent Digimon: red (cost 3), blue (cost 5), green Tamer — 3 distinct colours across the board.
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-BLU5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTAM",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A >5-cost opp Digimon (never a delete candidate).
    static BIG7: CardDef = CardDef {
        number: "T-BIG7",
        name: "Big7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A blue/green 2-colour Digimon in the opponent's trash (the return target, Q5181).
    static BLUEGREEN: CardDef = CardDef {
        number: "T-BG",
        name: "BlueGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A green ≤Lv4 Digimon in the controller's hand (a same-colour play target for BLUEGREEN).
    static GREEN4: CardDef = CardDef {
        number: "T-GRN4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A red Lv.4 Digimon (NOT a same-colour target for a blue/green returned card).
    static REDPLAY4: CardDef = CardDef {
        number: "T-RP4",
        name: "RedPlay4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.colors, &[Color::White]);
        assert_eq!(CARD.also_named, &["一乗寺賢"]);
        assert_eq!(CARD.effects.len(), 3);
    }

    // box #0 [Start of Your Main Phase] (real drive): the phase advance into Main pays out
    // floor(distinct opponent colours / 2) memory — 4 colours (incl. the green Tamer) → +2.
    #[test]
    fn start_of_main_real_gains_memory_per_two_colours() {
        let reg = Registry::new(vec![&CARD, &RED3, &BLUE5, &GREEN_TAMER, &BIG7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-068"]));
        // Opponent: red, blue, purple Digimon + a green Tamer = 4 distinct colours → +2 memory.
        g.players[1].battle.push(stack_of(2, &["T-RED3"]));
        g.players[1].battle.push(stack_of(3, &["T-BLU5"]));
        g.players[1].battle.push(stack_of(4, &["T-BIG7"]));
        g.players[1].battle.push(stack_of(5, &["T-GTAM"])); // a Tamer contributes green
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            3,
            "1 + floor(4 distinct opponent colours / 2)"
        );
    }

    // [Start of Your Main Phase]: 3 distinct opp colours (red + blue Digimon + green Tamer) → +1 memory
    // (3 / 2 = 1). Revert-proof: dropping the Tamer scan would still give 1 here, so use 4 colours below.
    #[test]
    fn start_of_main_gains_memory_per_two_colours() {
        let reg = Registry::new(vec![&CARD, &RED3, &BLUE5, &GREEN_TAMER, &BIG7]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-068"]));
        // Opponent: red, blue, purple Digimon + a green Tamer = 4 distinct colours → +2 memory.
        g.players[1].battle.push(stack_of(2, &["T-RED3"]));
        g.players[1].battle.push(stack_of(3, &["T-BLU5"]));
        g.players[1].battle.push(stack_of(4, &["T-BIG7"]));
        g.players[1].battle.push(stack_of(5, &["T-GTAM"])); // a Tamer contributes green
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-068".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        );
        match start_of_main(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::GainMemory { delta: 2, .. })),
                "4 distinct colours (incl. the green Tamer) → +2 memory, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Actual engine controls: the delete and return precede the next choice. A paid return
    // remains paid both when the optional play is declined and when no colour matches.
    #[test]
    fn on_play_return_then_optional_same_colour_play() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &BIG7, &BLUEGREEN, &GREEN4, &REDPLAY4]);
        for (has_match, accept_play) in [(true, true), (true, false), (false, false)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 10;
            g.next_iid = 100;
            g.players[0].hand = vec!["EX10-068".into(), "T-RP4".into()];
            if has_match {
                g.players[0].hand.push("T-GRN4".into());
            }
            g.players[1].battle.push(stack_of(2, &["T-BLU5"]));
            g.players[1].battle.push(stack_of(3, &["T-BIG7"]));
            g.players[1].trash = vec!["T-BG".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![2])),
                StepResult::AwaitDecision
            );
            assert!(e.game().players[1].trash.iter().any(|c| c == "T-BLU5"));

            let result = e.answer_choice(Answer::Indices(vec![0]));
            assert_eq!(e.game().players[1].deck, vec!["T-BG".to_owned()]);
            if has_match {
                assert_eq!(result, StepResult::AwaitDecision);
                let DecisionKind::ChooseCards { options, .. } = &e.decision().unwrap().kind else {
                    panic!("play choice");
                };
                assert_eq!(options, &vec!["T-GRN4".to_owned()]);
                assert_eq!(
                    e.answer_choice(Answer::Indices(if accept_play { vec![0] } else { vec![] })),
                    StepResult::Idle
                );
            } else {
                assert_eq!(result, StepResult::Idle);
            }
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack() == ["T-GRN4"]),
                accept_play
            );
            assert_eq!(e.committed().players[1].trash, vec!["T-BLU5".to_owned()]);
            assert!(e.committed().players[0].hand.iter().any(|c| c == "T-RP4"));
        }
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FOE"]));
        g.players[0].security = vec!["EX10-068".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        // The security play fires this Tamer's `[On Play]`: a mandatory delete pick over the
        // attacker's Digimon, then the optional return gate (declined). Answer each decision kind.
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-068")),
            "the Tamer played from security for free"
        );
    }
}
