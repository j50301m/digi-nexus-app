//! BT21-100 The Digimon I Designed（僕の考えたデジモン） — Option / Purple / play cost 2.
//! [Effect]
//!   While you have [Takato Matsuki], you can ignore this card's color requirements.
//!   [Main] ＜Draw 1＞ and trash 1 card in your hand. Then, place this card in the battle area.
//!   [Your Turn] When effects delete Digimon, ＜Delay＞.
//!     ・1 of your Digimon with [Guilmon] or [Growlmon] in its name may digivolve into a Digimon card
//!       with [Growlmon], [Gallantmon] or [Megidramon] in its name in the trash without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Gain 1 memory. Then, place this card in the battle area.
//! (no official Q&A)

use crate::card_query::catalog::bt21_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_100::DELAY_GATE;
use crate::decision::prompt::catalog::bt21_100::DELAY_SOURCE;
use crate::decision::prompt::catalog::bt21_100::DELAY_TARGET;

/// "While you have [Takato Matsuki]" — a battle-area card named [Takato Matsuki].
fn has_takato(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1))
    })
}

/// The digivolve TARGET — "a Digimon card with [Growlmon], [Gallantmon] or [Megidramon] in its name".
fn growlmon_line_target(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_GROWLMON.matches(&d)
            || query::NAME_CONTAINS_GALLANTMON.matches(&d)
            || query::NAME_CONTAINS_3.matches(&d))
}

/// Your [Guilmon]/[Growlmon]-name field Digimon — the digivolve sources.
fn guilmon_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| {
            ctx.matches_name(s, &query::NAME_CONTAINS_GUILMON)
                || ctx.matches_name(s, &query::NAME_CONTAINS_GROWLMON)
        })
        .collect()
}

/// The trash slots `source` may digivolve into — the engine's own enumeration on the axes the op
/// below declares, narrowed by the face's own [Growlmon]/[Gallantmon]/[Megidramon] names.
fn trash_slots_for(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt21_100::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &growlmon_line_target,
    )
}

/// The trash [Growlmon]/[Gallantmon]/[Megidramon] cards (with their trash index) at least one of
/// `sources` can digivolve into.
fn trash_line_targets(ctx: &Ctx, sources: &[Iid]) -> Vec<(usize, CardId)> {
    let mut slots: Vec<usize> = sources
        .iter()
        .flat_map(|s| trash_slots_for(ctx, s.clone()))
        .collect();
    slots.sort_unstable();
    slots.dedup();
    slots
        .into_iter()
        .filter_map(|i| {
            ctx.game
                .trash(ctx.controller)
                .get(i)
                .map(|c| (i, c.clone()))
        })
        .collect()
}

/// effect[0] `[Main]`: ＜Draw 1＞ + trash 1 hand card, then place this Option in battle.
fn main_draw_trash_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _applied| {
            let mut ops = trash_one_in_hand(ctx)?;
            ops.push(Op::PlaceThisOptionInBattle);
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// effect[1] `[Your Turn]` ＜Delay＞: when an effect deletes a Digimon, by trashing this Option,
/// digivolve a [Guilmon]/[Growlmon] Digimon into a trash [Growlmon]/[Gallantmon]/[Megidramon] free.
const DELAY_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        if !ctx
            .event
            .deletions()
            .iter()
            .any(|m| m.cause.is_effect() && m.facts.as_ref().is_some_and(|f| f.is_digimon))
        {
            return false;
        }

        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §16-17's trash cost is always payable; §15-7-5 leaves the source/trash-target pool to the
        // continuation.

        // §16-17: trashing this Option is the ＜Delay＞ activation cost.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: target and source are chosen on the board the cost left behind (this
            // Option is now in the trash, so the candidate list is re-read from there).
            let sources = guilmon_sources(ctx);
            let cands = trash_line_targets(ctx, &sources);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &DELAY_TARGET)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some((trash_index, _)) = cands.get(pos).cloned() else {
                return Ok(Outcome::Nothing);
            };
            // Only the [Guilmon]/[Growlmon] the chosen card's own printed lines accept (Q1740).
            let valid_sources: Vec<Iid> = sources
                .into_iter()
                .filter(|s| trash_slots_for(ctx, s.clone()).contains(&trash_index))
                .collect();
            let Some(source) = ctx
                .pick_from_iids_prompt(valid_sources, 1, 1, &DELAY_SOURCE)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: source,
                trash_index,
                payment: Payment::WithoutPaying, // "without paying the cost",
                requirements: crate::effect_evolution::catalog::bt21_100::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

/// effect[2] `[Security]`: gain 1 memory, then place this Option in battle.
fn security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-100",
    name: "僕の考えたデジモン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    color_waiver: Some(has_takato),
    effect_texts: &[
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
                "[Main] ＜Draw 1＞ and trash 1 card in your hand. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫し、自分の手札1枚を破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》、廢除我方手牌1張。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》，并丢弃我方的1张手牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Gain 1 memory. Then, place this card in the battle area.",
                "【セキュリティ】メモリー+1。その後、このカードをバトルエリアに置く。",
                "【安全區】記憶體+1。之後，將這張卡片放置在戰鬥區。",
                "【安防】内存值+1。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When effects delete Digimon, ＜Delay＞.・1 of your Digimon with [Guilmon] or [Growlmon] in its name may digivolve into a Digimon card with [Growlmon], [Gallantmon] or [Megidramon] in its name in the trash without paying the cost.",
                "【自分のターン】デジモンが効果で消滅したとき、≪ディレイ≫。・名称に「ギルモン」/「グラウモン」を含む自分のデジモン1体をトラッシュの名称に「グラウモン」/「デュークモン」/「メギドラモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【我方回合】數碼寶貝因效果而消滅時，《延遲》。・我方1隻名稱包含「基爾獸」/「古拉獸」的數碼寶貝不需耗費消耗值即可進化成廢卡區中名稱包含「古拉獸」/「紅蓮騎士獸」/「滅世魔龍獸」的數碼寶貝卡。",
                "【我方的回合】当数码宝贝因效果被消灭时，《延迟》。\n·可以不支付费用将我方1只名称中包含“基尔兽”/“古拉兽”的数码宝贝进化成废弃区中的名称中包含“古拉兽”/“公爵兽”/“灭世龙兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_trash_place(ctx),
        }),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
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
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GROWLMON: CardDef = CardDef {
        number: "T-GROW",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// A [Growlmon] whose only line wants a GREEN Lv.3 — the purple [Guilmon] never meets it.
    static GROWLMON_GREEN_LINE: CardDef = CardDef {
        number: "T-GROWG",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon + a helper whose [Main] deletes it (an EFFECT deletion → fires the delay).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Runs to idle through the ＜Delay＞, recording the card lists and the source lists offered.
    fn run_delay(
        e: &mut Engine<'_>,
        mut r: StepResult,
    ) -> (Vec<Vec<CardId>>, Vec<Vec<crate::Iid>>) {
        let mut cards: Vec<Vec<CardId>> = Vec::new();
        let mut sources: Vec<Vec<crate::Iid>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    cards.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let first = options.first().copied();
                    sources.push(options);
                    e.answer_choice(Answer::Iids(first.into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        (cards, sources)
    }

    // [Main]: ＜Draw 1＞ + trash 1, then place the Option in battle.
    #[test]
    fn main_draws_trashes_then_places() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GUIL"])); // purple §4-22 field card
        g.players[0].hand = vec!["BT21-100".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // trash the first candidate
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-100")),
            "the Option was placed in the battle area"
        );
        assert!(
            !c.players[0].trash.is_empty(),
            "a card was trashed after the draw"
        );
    }

    // [Your Turn] ＜Delay＞: an effect deletes a Digimon → trash this Option + digivolve a field
    // [Guilmon] into a trash [Growlmon] for free.
    #[test]
    fn delay_digivolves_growlmon_from_trash_on_effect_deletion() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &FOE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-100"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-GUIL"])); // the [Guilmon] source
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        g.players[1].battle.push(inst(20, &["T-FOE"])); // the opponent Digimon to delete
        g.players[0].trash = vec!["T-GROW".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 }); // Deletermon deletes the foe (effect)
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
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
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
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered on the effect deletion"
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-GROW"),
            "digivolved into the trash [Growlmon]"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — a green
    // Lv.3 line refuses the purple [Guilmon], so the trashed [Growlmon] is not offered at all.
    #[test]
    fn a_card_no_source_line_accepts_is_not_offered() {
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON_GREEN_LINE,
            &FOE,
            &DELETER,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-100"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-GUIL"]));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        g.players[0].trash = vec!["T-GROWG".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 3 });
        let (cards, _) = run_delay(&mut e, r);
        assert!(
            cards.is_empty(),
            "no source line accepts it → nothing offered"
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the would-be source");
        assert_eq!(src.stack(), ["T-GUIL"], "the stack is untouched");
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-GROWG"),
            "the card stayed in the trash"
        );
        assert_eq!(c.memory, 10);
    }

    // Beside a [Growlmon] whose line the [Guilmon] does meet, only that card is offered.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        let reg = Registry::new(vec![
            &CARD,
            &GUILMON,
            &GROWLMON,
            &GROWLMON_GREEN_LINE,
            &FOE,
            &DELETER,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-100"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-GUIL"]));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        g.players[0].trash = vec!["T-GROWG".into(), "T-GROW".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 3 });
        let (cards, sources) = run_delay(&mut e, r);
        assert_eq!(
            cards,
            vec![vec!["T-GROW".to_string()]],
            "the green-line [Growlmon] is not a candidate"
        );
        assert_eq!(
            sources,
            vec![vec![2]],
            "only the [Guilmon] is a legal source"
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the source");
        assert_eq!(src.stack_top().map(String::as_str), Some("T-GROW"));
    }

    // §15-7-5: with no [Growlmon]/[Gallantmon]/[Megidramon] card in the trash, the ＜Delay＞ gate is
    // still offered and saying yes really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_trash_target() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &FOE, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-100"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-GUIL"]));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        g.players[0].trash = vec!["T-FILL".into()]; // no [Growlmon]-line card to digivolve into
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GUIL"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: gain 1 memory, then place this Option in battle.
    #[test]
    fn security_gains_memory_and_places() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT21-100".into()];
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-100")),
            "the Option was placed in the battle area from security"
        );
    }
}
