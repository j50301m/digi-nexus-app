//! ST16-12 MetalGarurumon ACE（メタルガルルモンACE） — Purple Digimon, Lv.6, DP 11000, play cost 6, Mega, [Cyborg], Data.
//! Digivolve: Lv.5 Purple: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name: Cost 3
//!         {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [When Digivolving] By trashing up to 3 cards in your hand, gain 1 memory for each card
//!           trashed.
//!         [When Attacking][Once Per Turn] By trashing 1 card in your hand, delete 1 of your
//!           opponent's Digimon with the lowest level.
//!         [Special Rule] ＜Overflow (-4)＞ (When this card would move from the battle area or under
//!           a card to another area, lose 4 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-5-2, §2-3-1-4, §4-27.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st16_12::COST_TRASH_PROMPT;
use crate::decision::prompt::catalog::st16_12::DELETE_LOWEST_PROMPT;
use crate::decision::prompt::catalog::st16_12::TRASH_FOR_MEMORY_PROMPT;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("ST16-12");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining = decline the counter
    // (see ST15-12 / the single-counter collapse in `Sim::attack`).
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

static WHEN_DIGIVOLVING_TRASH_FOR_MEMORY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::UpTo(3),
        auto_single: false,
        prompt: &TRASH_FOR_MEMORY_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let applied = paid.applied();
        {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: applied.count(0) as i32,
            }]))
        }
    }),
});

static WHEN_ATTACKING_DELETE_LOWEST_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_TRASH_PROMPT),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_TRASH_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // "lowest level" is read at processing time (§15-8-3-7); a tie is a real pick.
            let opps = ctx.all_digimons(Filter::opponent_digimon());
            let lvl = CardNumber::lowest(opps.iter().map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }));
            if !lvl.exists() {
                return Ok(Outcome::Nothing);
            }
            let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().min_level(lvl).max_level(lvl),
                false,
                &DELETE_LOWEST_PROMPT,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "ST16-12",
    name: "メタルガルルモンACE",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            // The printed [Special Digivolution Condition] names NO colour, so this line
            // must not inherit the cost-area line's one.
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("ガルルモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "MetalGarurumon" too.
    also_named: &["メタルガルルモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "{手札}【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] By trashing 1 card in your hand, delete 1 of your opponent's Digimon with the lowest level.",
                "【アタック時】[ターンに1回]自分の手札を1枚破棄することで、最もLv.の低い相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］廢除我方手牌1張，並消滅對方1隻Lv.最低的數碼寶貝。",
                "【攻击时】[每回合1次]可丢弃我方的1张手牌，并消灭对方1只Lv.最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing up to 3 cards in your hand, gain 1 memory for each card trashed.",
                "【進化時】自分の手札を3枚まで破棄することで、破棄した枚数1枚ごとに、メモリー+1。",
                "【進化時】廢除我方手牌至多3張，每廢除1張卡片，記憶體+1。",
                "【进化时】可丢弃我方的最多3张手牌，每丢弃1张，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_TRASH_FOR_MEMORY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_DELETE_LOWEST_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARU5: CardDef = CardDef {
        number: "T-GARU5",
        name: "ワーガルルモン", // a Lv.5 with [Garurumon] in its name (alias-aware name_contains)
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A plain Lv.5 Purple (NOT [Garurumon]) — matches ONLY the regular digivolve line, so the
    // digivolve doesn't prompt a line-choice (the special line at the same cost would otherwise add
    // an ambiguity). Used as the digivolve source in the [When Digivolving] tests.
    static PLAIN5: CardDef = CardDef {
        number: "T-PLAIN5",
        name: "Plain5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_L3: CardDef = CardDef {
        number: "T-OPPL3",
        name: "OppL3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-OPPL5",
        name: "OppL5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A purple Tamer that reacts to A1 hand-trash by gaining 1 memory (for the BATCH-once proof).
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "Matt",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    let suspended = is_suspended(ctx.game, &me);
                    if suspended || !ctx.pick_yesno()? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Suspend { iid: me },
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // A COST-FREE, no-OPT A1 reactor: gains 1 memory unconditionally for EACH `HandTrashedByEffect`
    // it sees. Unlike MATT (whose suspend cost can only be paid once), this discriminates batch-once
    // from per-card emit: a 3-card batch yields +1 if the trigger fires once, +3 if per-card.
    static COUNTER: CardDef = CardDef {
        number: "T-CTR",
        name: "Countermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn optional_attacking_cost_can_be_declined_after_restore() {
        let reg = Registry::new(vec![&CARD, &OPP_L3]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 3;
        game.turn_count = 2;
        game.players[0].battle.push(stack_of(1, &["ST16-12"]));
        game.players[0].hand = vec!["ST16-12".into(); 2];
        game.players[1].battle.push(stack_of(2, &["T-OPPL3"]));
        game.players[1].security = vec!["T-OPPL3".into(); 2];
        game.ensure_next_iid(3);
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.resume(Answer::Optional(None)), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[0].hand.len(), 2);
        assert!(game.players[0].trash.is_empty());
        assert!(game.players[0].battle[0].suspended);
        assert!(game.players[1].battle.iter().any(|card| card.iid == 2));
        assert_eq!(game.players[1].security.len(), 1);
    }

    #[test]
    fn icons_and_special_digivolve() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST16-12"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(crate::test_name_is(&CARD, "メタルガルルモン"));
        assert!(crate::test_name_is(&CARD, "メタルガルルモンACE"));
    }

    // [When Digivolving] batch trash 3 → +3 memory, and the A1 reactor (Matt) fires ONCE (ruling b).
    #[test]
    fn digivolve_batch_trash_3_gains_3_and_fires_reactor_once() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-PLAIN5"])); // digivolve source (Lv.5, regular line)
        g.players[0].battle.push(stack_of(2, &["T-MATT"])); // A1 reactor (unsuspended)
        // 4 hand cards: MetalGarurumon to digivolve + 3 pitch fodder.
        g.players[0].hand = vec![
            "ST16-12".into(),
            "ST16-12".into(),
            "ST16-12".into(),
            "ST16-12".into(),
        ];
        g.players[0].deck = vec!["ST16-12".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        // [When Digivolving]: trash all 3 pitch cards (post-digivolve hand indices 0,1,2).
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::AwaitDecision
        );
        // Matt's A1 trigger fires ONCE for the whole batch: "by suspending, gain 1 memory" → yes.
        let mut r = e.answer_choice(Answer::Bool(true));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 3, "trashed exactly 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "Matt suspended once"
        );
        // Memory: digivolve cost 3 (5 → 2), +3 from MetalGarurumon, +1 from Matt (fired ONCE) = 6.
        assert_eq!(c.memory, 6, "+3 (own) +1 (Matt fired once)");
    }

    // §4-27 batch-once, discriminating: a COST-FREE reactor (Countermon, +1 per fire). A 3-card
    // batch fires it ONCE (+1) — if the choke emitted per-card it would be +3. (MATT can't show
    // this: its suspend cost is payable only once, masking per-card emit.)
    #[test]
    fn batch_trash_fires_costfree_reactor_exactly_once() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &COUNTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-PLAIN5"])); // digivolve source
        g.players[0].battle.push(stack_of(2, &["T-CTR"])); // cost-free A1 reactor
        g.players[0].hand = vec![
            "ST16-12".into(),
            "ST16-12".into(),
            "ST16-12".into(),
            "ST16-12".into(),
        ];
        g.players[0].deck = vec!["ST16-12".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        // Trash all 3 pitch cards in one batch; Countermon then fires once (no further decision).
        let mut r = e.answer_choice(Answer::Indices(vec![0, 1, 2]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // 5 − 3 (cost) + 3 (own, per card) + 1 (Countermon fired ONCE) = 6. Per-card emit → 8.
        assert_eq!(
            e.committed().memory,
            6,
            "batch fired the cost-free reactor exactly once (+1, not +3)"
        );
    }

    // [When Digivolving] choosing to trash 0 → no memory, no A1.
    #[test]
    fn digivolve_trash_zero_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-PLAIN5"]));
        g.players[0].hand = vec!["ST16-12".into(), "ST16-12".into()];
        g.players[0].deck = vec!["ST16-12".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        // "up to 3" — choose to trash none.
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "trashed nothing");
        assert_eq!(
            c.memory, 2,
            "only the digivolve cost (5 → 2), no memory gain"
        );
    }

    // [When Attacking] by trashing 1 → delete the opponent's LOWEST-level Digimon.
    #[test]
    fn when_attacking_deletes_lowest_level() {
        let reg = Registry::new(vec![&CARD, &GARU5, &OPP_L3, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-GARU5", "ST16-12"])); // MetalGarurumon attacker
        g.players[0].hand = vec!["ST16-12".into()];
        let mut l3 = stack_of(2, &["T-OPPL3"]); // level 3 = lowest → the forced delete target
        l3.suspended = true;
        g.players[1].battle.push(l3);
        g.players[1].battle.push(stack_of(3, &["T-OPPL5"])); // level 5 → survives
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // [When Attacking] cost — trash hand index 0.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // Delete target: only the lowest-level (iid 2) is offered.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "lowest-level deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "higher-level survives"
        );
    }

    // box #0 {Hand}[Counter] ＜Blast Digivolve＞: a legal Purple Lv.5 source digivolves into
    // MetalGarurumon ACE for free during an opponent's attack (a counter window).
    #[test]
    fn counter_blast_digivolve_from_field_source() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-PLAIN5"])); // legal Blast source (Purple Lv.5)
        g.players[0].hand = vec!["ST16-12".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPPL5"])); // the attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("ST16-12")),
            "blast-digivolved into MetalGarurumon ACE for free"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "ST16-12"),
            "left hand"
        );
    }

    #[test]
    fn overflow_loses_4_memory_when_leaving_the_field() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        let mut mg = stack_of(1, &["ST16-12"]);
        mg.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-11000),
            crate::DurationData::ThisTurn, // §17-1-3-1: 0 DP → rule-check deletion (a field leave)
        ));
        g.players[0].battle.push(mg);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalGarurumon left (0 DP)"
        );
        assert_eq!(c.memory, 1, "Overflow(-4): p0 lost 4 memory (5 → 1)");
    }
}
