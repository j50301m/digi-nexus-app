//! EX7-065 Yuuki（ユウキ） — Purple Tamer, play cost 3, [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Main] If you have 4 or fewer cards in your hand, by suspending this Tamer, 1 of your Digimon may
//!     digivolve into a Digimon card with the [Dark Dragon] or [Evil Dragon] trait in the trash.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: §15-7, §15-7-5, §15-8-4, §15-8-4-4-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_065::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex7_065::SOURCE_PICK;
use crate::decision::prompt::catalog::ex7_065::TARGET_PICK;

/// A [Dark Dragon] or [Evil Dragon] trait Digimon card (the trash digivolve target).
fn dark_or_evil_dragon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex7_065::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex7_065::TRAIT_EXACT_2.matches(&d))
}

/// `[Main]` activation condition: the printed "hand ≤4" clause plus the suspend cost being payable.
/// §15-8-4-4-1 gates declaration on the COST being performable; §15-7-5 keeps the digivolve target
/// out of it.
fn main_can_activate(ctx: &Ctx) -> bool {
    if ctx.game.hand_len(ctx.controller) > 4 {
        return false;
    }
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
}

/// The trash [Dark Dragon]/[Evil Dragon] Digimon cards `source` could digivolve into (the
/// digivolution requirements are ENFORCED), with their trash indices.
fn trash_targets(ctx: &Ctx, source: Iid) -> Vec<(usize, CardId)> {
    let trash = ctx.game.trash(ctx.controller);
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex7_065::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| dark_or_evil_dragon(d),
    )
    .into_iter()
    .filter_map(|i| trash.get(i).map(|c| (i, c.clone())))
    .collect()
}

/// The controller's Digimon with at least one such trash target.
fn eligible_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| !trash_targets(ctx, src.clone()).is_empty())
        .collect()
}

/// `[Main]`: by suspending this Tamer, 1 of your Digimon may digivolve into a trash [Dark Dragon]/[Evil
/// Dragon] card (requirement-respecting, no cost change).
const MAIN_DIGIVOLVE_FROM_TRASH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // Re-check the activation condition (hand ≤4 + suspendable) at run.
        if ctx.game.hand_len(ctx.controller) > 4 {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // "may digivolve" → single-optional labeled yes/no gate. §15-7-5: the offer stands whenever the
        // suspend cost is payable; the (source, trash-target) pair is read after it.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let sources = eligible_sources(ctx);
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands: Vec<(usize, CardId)> = trash_targets(ctx, source.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((trash_index, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: source,
                trash_index,
                payment: Payment::PrintedCost { discount: 0 }, // no cost reduction — the effect only enables the trash digivolution,
                requirements: crate::effect_evolution::catalog::ex7_065::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX7-065",
    name: "ユウキ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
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
                "[Main] If you have 4 or fewer cards in your hand, by suspending this Tamer, 1 of your Digimon may digivolve into a Digimon card with the [Dark Dragon] or [Evil Dragon] trait in the trash.",
                "【メイン】自分の手札が4枚以下なら、このテイマーをレストさせることで、自分のデジモン1体をトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードに進化できる。",
                "【主要】若我方手牌在4張卡片以下，使此馴獸師休息，我方1隻數碼寶貝即可進化成廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡。",
                "【主要】若我方持有的手牌不多于4张，则可将此驯兽师转换为休息状态，并可以将我方1只数码宝贝进化成废弃区中拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌。",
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
                condition: Some(EffectCondition::AtActivation(main_can_activate)),
                stages: &MAIN_DIGIVOLVE_FROM_TRASH_STAGES,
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

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if !controls_field_digimon(ctx.game, ctx.registry, opp, |d| d.is_digimon()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.4 base (the digivolve source).
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A purple Lv.5 [Dark Dragon] trash card whose printed line accepts a purple Lv.4 (cost 3).
    static DARKDRAGON5: CardDef = CardDef {
        number: "T-DD5",
        name: "DarkDragon5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Box coverage: effect[0] `[Start of Your Main Phase]` — advancing Breeding → Main on
    // your own turn gains 1 memory while the opponent has a Digimon, and nothing when they don't.
    #[test]
    fn start_of_main_gains_memory_only_with_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE4]);
        let base = |opp_digimon: bool| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // AdvancePhase → Main fires the box
            g.turn_count = 4;
            g.memory = 2;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["EX7-065"], false));
            if opp_digimon {
                g.players[1].battle.push(inst(10, &["T-B4"], false));
            }
            g
        };
        let mut e = Engine::new(base(true), &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(
            e.committed().memory,
            3,
            "the opponent has a Digimon → gain 1 memory"
        );

        let mut e2 = Engine::new(base(false), &reg);
        act_scripted(&mut e2, Action::AdvancePhase, &[]);
        assert_eq!(
            e2.committed().memory,
            2,
            "no opponent Digimon → no memory gain"
        );
    }

    // [Main]: not legal with 5 cards in hand; legal at ≤4 with an eligible source + trash target.
    #[test]
    fn main_gated_on_hand_size_four() {
        let reg = Registry::new(vec![&CARD, &BASE4, &DARKDRAGON5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-065"], false)); // Yuuki
        g.players[0].battle.push(inst(2, &["T-B4"], false)); // the source
        g.players[0].trash = vec!["T-DD5".into()];
        // 5 cards in hand → NOT legal.
        g.players[0].hand = vec!["T-FILL".into(); 5];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        // 4 cards → legal.
        g.players[0].hand = vec!["T-FILL".into(); 4];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }

    // §15-7-5 / §15-8-4-4-1: with no trash [Dark Dragon]/[Evil Dragon] to digivolve into, the [Main]
    // is still declarable (the suspend cost is payable) and the gate is still offered — accepting it
    // really suspends the Tamer for nothing.
    #[test]
    fn the_main_is_declarable_with_no_digivolve_target() {
        let reg = Registry::new(vec![&CARD, &BASE4, &DARKDRAGON5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-065"], false)); // Yuuki (unsuspended)
        g.players[0].battle.push(inst(2, &["T-B4"], false)); // a source with nothing to become
        g.players[0].hand = vec!["T-FILL".into(); 2]; // ≤4 — the printed condition holds
        // The trash holds no [Dark Dragon]/[Evil Dragon] card.
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DIGIVOLVE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is offered with no digivolve target");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid (the Tamer suspended)"
        );
    }

    // [Main]: suspend Yuuki, digivolve a purple Lv.4 into the trash [Dark Dragon] Lv.5 for its line
    // cost 3 (discount 0 — no reduction).
    #[test]
    fn main_digivolves_source_into_trash_dark_dragon() {
        let reg = Registry::new(vec![&CARD, &BASE4, &DARKDRAGON5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-065"], false)); // Yuuki
        g.players[0].battle.push(inst(2, &["T-B4"], false)); // the source
        g.players[0].hand = vec!["T-FILL".into(); 2];
        g.players[0].trash = vec!["T-DD5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-DD5"),
            "the source digivolved into the trash [Dark Dragon] card"
        );
        assert_eq!(c.memory, 6 - 3, "line cost 3 paid, discount 0");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Yuuki suspended as the cost"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DD5"),
            "the target left the trash"
        );
    }

    // The source choice is optional after payment; declining it preserves the paid suspend.
    #[test]
    fn declining_the_paid_source_picker_keeps_cost_and_skips_digivolution() {
        let reg = Registry::new(vec![&CARD, &BASE4, &DARKDRAGON5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-065"], false));
        g.players[0].battle.push(inst(2, &["T-B4"], false));
        g.players[0].hand = vec!["T-FILL".into(); 2];
        g.players[0].trash = vec!["T-DD5".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_paid_source = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&SOURCE_PICK) =>
                {
                    saw_paid_source = true;
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .is_some_and(|i| i.suspended),
                        "the suspend cost is paid before the optional source picker"
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle, "decision loop must settle");
        assert!(
            saw_paid_source,
            "a real Engine run reached the optional source picker"
        );
        let c = e.committed();
        assert_eq!(
            c.memory, 6,
            "no digivolution cost is paid after declining the source"
        );
        assert_eq!(c.players[0].hand.len(), 2, "no digivolution draw occurred");
        assert_eq!(c.players[0].deck.len(), 1, "the deck was not drawn from");
        assert!(c.players[0].trash.iter().any(|c| c == "T-DD5"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
    }

    // [Main]: declining the "may digivolve" gate does NOT suspend Yuuki (§15-7-2 — no cost on decline).
    #[test]
    fn main_decline_does_not_suspend() {
        let reg = Registry::new(vec![&CARD, &BASE4, &DARKDRAGON5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-065"], false));
        g.players[0].battle.push(inst(2, &["T-B4"], false));
        g.players[0].hand = vec!["T-FILL".into(); 2];
        g.players[0].trash = vec!["T-DD5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "declining does not pay the suspend cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DD5"),
            "no digivolve — target stays in trash"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-B4"], false));
        g.players[0].security = vec!["EX7-065".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX7-065".to_string()]),
            "Yuuki entered the field as a Tamer from security"
        );
    }
}
