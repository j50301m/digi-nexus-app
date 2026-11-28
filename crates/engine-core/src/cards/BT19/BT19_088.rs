//! BT19-088 Ai & Mako（アイ＆マコト） — Purple Tamer, play cost 3.
//! Effect: [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!         [Main] If you have 20 or more cards in your trash, by suspending this Tamer, 1 of your
//!           [Impmon] may digivolve into [Beelzemon] in the hand or trash for a digivolution cost of
//!           4, ignoring digivolution requirements.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt19_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_088::BEELZE_PICK;
use crate::decision::prompt::catalog::bt19_088::IMPMON_PICK;
use crate::decision::prompt::catalog::bt19_088::MAIN_GATE;

/// "[Beelzemon]" in its name (§A7 alias-aware), a Digimon card.
fn is_beelzemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_BEELZEMON.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// The [Beelzemon] candidates in `player`'s hand and trash, as `(zone, index, card)` triples.
fn beelzemon_sources(ctx: &Ctx, host: Iid) -> Vec<(Zone, usize, CardId)> {
    let mut cands = Vec::new();
    for i in ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt19_088::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_beelzemon,
    ) {
        cands.push((Zone::Hand, i, ctx.game.own_hand()[i].clone()));
    }
    for i in ctx.effect_digivolve_candidates(
        &host,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt19_088::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_beelzemon,
    ) {
        cands.push((Zone::Trash, i, ctx.game.trash(ctx.controller)[i].clone()));
    }
    cands
}

/// §15-8-4-4-1 legality gate: the printed "If you have 20 or more cards in your trash" condition plus
/// the cost's payability (Ai & Mako can suspend). §15-7-5 keeps the [Impmon] host and the [Beelzemon]
/// target out of it — those belong to the benefit.
fn can_combo(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
    }) && ctx.game.trash_len(ctx.controller) >= 20
}

const MAIN_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        if ctx.game.trash_len(ctx.controller) < 20 {
            return false;
        }
        // §15-7-4: "by suspending this Tamer" is optional — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the host and the digivolve target are read, and chosen, on the post-cost
            // board.
            let impmons =
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_IMPMON));
            let impmons: Vec<_> = impmons
                .into_iter()
                .filter(|host| !beelzemon_sources(ctx, host.clone()).is_empty())
                .collect();
            if impmons.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // The paid cost does not commit the player to digivolving.
            let Some(host) = ctx
                .pick_from_iids_prompt(impmons, 0, 1, &IMPMON_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands = beelzemon_sources(ctx, host.clone());
            // Pick the [Beelzemon] source (hand or trash).
            let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
            let zones = cands
                .iter()
                .map(|(zone, _, _)| match zone {
                    Zone::Hand => CardZone::Hand,
                    _ => CardZone::Trash,
                })
                .collect();
            let Some((zone, index, _)) = ctx
                .pick_from_cards_zoned_prompt(opts, zones, 1, 1, &BEELZE_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![match zone {
                Zone::Trash => Op::EffectDigivolveFromTrash {
                    controller: ctx.controller,
                    target: host,
                    trash_index: index,
                    payment: Payment::Specified(4),
                    requirements: crate::effect_evolution::catalog::bt19_088::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
                _ => Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index: index,
                    payment: Payment::Specified(4),
                    requirements: crate::effect_evolution::catalog::bt19_088::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-088",
    name: "アイ＆マコト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If you have 20 or more cards in your trash, by suspending this Tamer, 1 of your [Impmon] may digivolve into [Beelzemon] in the hand or trash for a digivolution cost of 4, ignoring digivolution requirements.",
                "【メイン】自分のトラッシュが20枚以上なら、このテイマーをレストさせることで、自分の「インプモン」1体を手札/トラッシュの「ベルゼブモン」に進化条件を無視して進化コスト4で進化できる。",
                "【主要】若我方廢卡區的卡片20張以上，使此馴獸師休息，我方1隻「小妖獸」可無視進化條件耗費進化消耗值4進化成手牌/廢卡區中的「墮天地獄獸」。",
                "【主要】若我方的废弃区中有20张或更多卡牌，则可将此驯兽师转换为休息状态，并可以将我方1只“小妖兽”无视进化条件且支付4费用进化成手牌/废弃区中的“别西卜兽”。",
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
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_combo)),
                stages: &MAIN_DIGIVOLVE_STAGES,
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
    use crate::legal_actions;

    static IMPMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BEELZEMON: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    /// A 20-card trash (19 fillers + 1 Beelzemon at index 19), or 20 fillers when `with_beelzemon`
    /// is false.
    fn trash20(with_beelzemon: bool) -> Vec<String> {
        let mut t: Vec<String> = (0..19).map(|_| "T-FILL".to_string()).collect();
        t.push(if with_beelzemon { "T-BEEL" } else { "T-FILL" }.to_string());
        t
    }

    // [Start of Your Main Phase]: opponent has a Digimon → +1 memory.
    #[test]
    fn start_of_main_gains_memory_with_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-088"));
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "opp has a Digimon → +1"
        );
    }

    // [Main]: with ≥20 trash, suspend Ai & Mako and digivolve [Impmon] → [Beelzemon] from the TRASH
    // for cost 4 ignoring requirements.
    #[test]
    fn main_digivolves_impmon_into_beelzemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &IMPMON, &BEELZEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-088")); // Ai & Mako
        g.players[0].battle.push(inst(2, "T-IMP")); // an [Impmon]
        g.players[0].trash = (trash20(true)).into_iter().map(Into::into).collect(); // 20 cards incl. a Beelzemon at idx 19
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // Impmon host
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Beelzemon
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // the activation gate
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host alive");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-BEEL"),
            "digivolved into Beelzemon"
        );
        assert!(
            host.stack().contains(&"T-IMP".to_string()),
            "Impmon is now a digivolution card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Ai & Mako suspended (the §15-7 cost)"
        );
        assert_eq!(c.memory, 4, "cost 4 paid (8 → 4)");
    }

    // [Main]: the [Beelzemon] may also come from the HAND.
    #[test]
    fn main_digivolves_from_hand() {
        let reg = Registry::new(vec![&CARD, &IMPMON, &BEELZEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-088"));
        g.players[0].battle.push(inst(2, "T-IMP"));
        g.players[0].hand = vec!["T-BEEL".into()];
        g.players[0].trash = (trash20(false)).into_iter().map(Into::into).collect(); // 20 fillers, no Beelzemon in trash
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));
        let before = e.game();
        assert!(
            before.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        let snapshot = e.snapshot();
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, vec!["T-BEEL"]);
        assert_eq!(e.committed().players[0].deck, vec!["T-FILL"]);
        assert_eq!(e.committed().memory, 8);
        let mut e = Engine::restore(snapshot, &reg);
        let mut r = StepResult::AwaitDecision;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // the activation gate
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host alive");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-BEEL"),
            "digivolved from hand"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BEEL".to_string()),
            "Beelzemon left the hand"
        );
    }

    // The [Main] is NOT offered without 20 trash cards (and is once the trash hits 20).
    // §15-7-5: with no [Impmon] and no [Beelzemon] the benefit is empty, but the printed condition
    // and the cost are both met — the [Main] is declarable, the Tamer really suspends, and no
    // "processing condition unmet" is reported.
    #[test]
    fn the_main_is_declarable_with_no_impmon_or_beelzemon() {
        let reg = Registry::new(vec![&CARD, &IMPMON, &BEELZEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-088"));
        g.players[0].trash = (trash20(false)).into_iter().map(Into::into).collect(); // 20 cards, none a [Beelzemon]; no [Impmon] on the field
        let mut e = Engine::new(g, &reg);
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the [Main] is declarable"
        );
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    #[test]
    fn main_not_offered_below_twenty_trash() {
        let reg = Registry::new(vec![&CARD, &IMPMON, &BEELZEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-088"));
        g.players[0].battle.push(inst(2, "T-IMP"));
        g.players[0].hand = vec!["T-BEEL".into()];
        // 19 trash cards → below the threshold.
        g.players[0].trash = (0..19)
            .map(|_| "T-FILL".to_string())
            .map(Into::into)
            .collect();
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "[Main] must NOT be offered with only 19 trash cards"
        );
        g.players[0].trash.push("T-FILL".into()); // the 20th
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with 20 trash cards the [Main] is offered"
        );
    }

    // [Security]: play Ai & Mako for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE"));
        g.players[0].security = vec!["BT19-088".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-088")),
            "Ai & Mako played from security for free"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: a suspend LOCK bars the cost just as being suspended does.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &IMPMON, &BEELZEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, "BT19-088")));
        g.players[0].battle.push(inst(2, "T-IMP"));
        g.players[0].hand = vec!["T-BEEL".into()];
        g.players[0].trash = (0..20)
            .map(|_| "T-FILL".to_string())
            .map(Into::into)
            .collect();
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::ActivateMain { iid: 1 }),
            "a suspend-locked Ai & Mako cannot declare the [Main]: {legal:?}"
        );
    }

    // §15-7-4: declining the gate suspends nothing and digivolves nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &IMPMON, &BEELZEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-088"));
        g.players[0].battle.push(inst(2, "T-IMP"));
        g.players[0].trash = (trash20(true)).into_iter().map(Into::into).collect();
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("アイ＆マコト")
                .suspended,
            "not suspended — the cost was never paid"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-IMP"),
            "the [Impmon] did not digivolve"
        );
        assert_eq!(c.memory, 8, "no cost was paid");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
