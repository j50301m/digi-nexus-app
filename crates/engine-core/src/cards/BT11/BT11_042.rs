//! BT11-042 Angewomon（エンジェウーモン） — Yellow Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Archangel], Vaccine.
//! Digivolve: Yellow/Purple Lv.4: Cost 3.
//! Effect: [When Digivolving] You may search your security stack for 1 card with [Angel],
//!         [Archangel], or [Fallen Angel] in its traits, reveal it, and add it to your hand. If you
//!         added a card, ＜Recovery +1 (Deck)＞. Then, shuffle your security stack.
//!         [Your Turn][Once Per Turn] When you play [LadyDevimon] or [Mirei Mikagura], gain 1 memory.
//! Inherited: [Opponent's Turn] While you have a purple Digimon in play, all of your Digimon with
//!            [Angel], [Archangel], or [Fallen Angel] in their traits gain ＜Blocker＞.
//! Security: (none)
//!
//! Q&A references: Q2077.

use crate::card_query::catalog::bt11_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_042::SEARCH_PROMPT;

// Viewing is optional; taking a card is a later choice, and the final shuffle is unconditional.
use crate::decision::prompt::catalog::bt11_042::SEARCH_GATE;

/// The §A7 trait predicate for the [Angel]/[Archangel]/[Fallen Angel] search (owned `Vec<String>`
/// so the op stays serde-safe). Built per-call (the op needs owned strings).
fn angel_traits() -> Vec<String> {
    vec![
        "天使型".to_string(),
        "大天使型".to_string(),
        "堕天使型".to_string(),
    ]
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if !ctx.pick_yesno_prompt(&SEARCH_GATE)? {
        return Ok(Outcome::Sequence(vec![Op::ShuffleSecurity { player: p }]));
    }
    Ok(Outcome::then_sequence(
        vec![Op::SearchSecurityToHand {
            player: p,
            any_traits: angel_traits(),
            card_type: None,
            prompt: SEARCH_PROMPT.clone(),
        }],
        |ctx, applied| {
            let mut ops = Vec::new();
            if applied.took_effect(0) {
                ops.push(Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                });
            }
            ops.push(Op::ShuffleSecurity {
                player: ctx.controller,
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// effect[1] OPT: when the controller plays [LadyDevimon] (a Digimon) or [Mirei Mikagura] (a Tamer),
/// gain 1 memory. Two `When` entries share one OPT key so it fires at most once per turn regardless
/// of which card was played.
fn when_played_gain_memory_trigger(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && ctx.event.plays().iter().any(|play| {
            play.player == ctx.controller
                && top_card_def(ctx.game, ctx.registry, play.iid.clone()).is_some_and(|d| {
                    d.matches_name(&query::NAME_EXACT_LADYDEVIMON)
                        || d.matches_name(&query::NAME_EXACT_2)
                })
        })
}

fn when_played_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `Scope::YourMatching` recipient predicate: an [Angel]/[Archangel]/[Fallen Angel]-trait Digimon
/// (the engine restricts to the controller's Digimon; this gates the trait on the recipient's top).
fn is_angel_trait(d: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt11_042::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt11_042::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt11_042::TRAIT_EXACT_3.matches(&d)
}

/// inherited `[Opponent's Turn]` board grant: while the controller has a purple Digimon in play, each
/// of their [Angel]/[Archangel]/[Fallen Angel]-trait Digimon gains ＜Blocker＞. The `Scope::YourMatching`
/// predicate already filters recipients by trait; this gates the whole grant on the purple condition.
fn inherited_blocker_grant_condition(pctx: &PersistentCtx) -> bool {
    // "While you have a purple Digimon in play" — any battle-area top owned by the controller whose
    // EFFECTIVE colours include purple (read via the single-source `effective_colors`).
    pctx.game
        .battle(pctx.controller)
        .any(|i| pctx.effective_colors(&i.iid()).contains(&Color::Purple))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-042",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ARCHANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may search your security stack for 1 card with [Angel], [Archangel], or [Fallen Angel] in its traits, reveal it, and add it to your hand. If you added a card, ＜Recovery +1 (Deck)＞. Then, shuffle your security stack.",
                "【進化時】自分のセキュリティの内容を全て確認し、その中の特徴に「天使型」か「大天使型」か「堕天使型」を持つカード1枚をオープンして手札に加えられる。加えたとき、≪リカバリー+1《デッキ》≫。その後、自分のセキュリティをシャッフルする。",
                "【進化時】確認我方安全區卡片全部的內容後，翻開其中1張擁有「天使型」或「大天使型」或「墮天使型」特徵的卡片，將其加入手牌。加入時，《復活+1《卡組》》。之後，將我方的安全區卡片洗牌。",
                "【进化时】确认我方所有的安防卡牌内容，可以翻开其中1张拥有“天使型”或“大天使型”或“堕天使型”特征的卡牌并加入手牌。当加入时，《恢复+1〈卡组〉》。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play [LadyDevimon] or [Mirei Mikagura], gain 1 memory.",
                "【自分のターン】[ターンに1回]自分の「レディーデビモン」か「御神楽ミレイ」が登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方「女惡魔獸」或「御神樂米蕾」登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的“女恶魔兽”或“御神乐美丽”登场时，内存值+1。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(when_played_gain_memory_trigger)),
            run: |ctx| when_played_gain_memory(ctx),
        };
        &[
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| when_digivolving(ctx),
                },
            ),
            BOX_0.at(When::WhenPlayed),
            BOX_0.at(When::WhenTamerPlayed),
        ]
    },
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(is_angel_trait),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_blocker_grant_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ANGELCARD: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static PLAINCARD: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // §15-14-1: 「「レディーデビモン」か「御神楽ミレイ」が登場したとき」 is one [ターンに1回] box —
    // playing a LadyDevimon and then Mirei in one turn gains 1 memory, not 2.
    #[test]
    fn the_two_played_halves_share_one_once_per_turn() {
        static LADY: CardDef = CardDef {
            number: "T-LADY",
            name: "レディーデビモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        static MIREI: CardDef = CardDef {
            number: "T-MIREI",
            name: "御神楽ミレイ",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LADY, &MIREI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT11-042".into()]));
        g.players[0].hand = vec!["T-LADY".into(), "T-MIREI".into()];
        let mut e = Engine::new(g, &reg);
        for _ in 0..2 {
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
        }
        assert_eq!(
            e.committed().memory,
            10 - 1 - 1 + 1,
            "two plays paid 2; the box gained 1 memory once, not twice"
        );
    }

    // [When Digivolving]: an [Angel] card in security is added to hand AND Recovery +1 fires (one
    // matching card was added, so the deck top goes onto security).
    #[test]
    fn search_adds_angel_and_recovery() {
        let reg = Registry::new(vec![&CARD, &SRC, &ANGELCARD, &PLAINCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-042".into()];
        g.players[0].security = vec![sec("T-PLAIN"), sec("T-ANG"), sec("T-PLAIN")];
        // Deck top (Vec tail) = the §8-1-3 digivolve draw, then a Recovery card under it.
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.decision().expect("view gate").kind, DecisionKind::YesNo);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let decision = e.decision().expect("private inspection");
        assert!(decision.prompt.inspection.is_some());
        assert!(matches!(
            &decision.kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANG".to_string()),
            "the [Angel] card was added to hand"
        );
        // Recovery +1 added 1 card to security AND the search removed 1 → net unchanged, but the
        // [Angel] left security.
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-ANG"),
            "[Angel] left security"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "Recovery +1 (+1) offset the search remove (-1)"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_angel_search_gate_tracks_the_matching_security_cards() {
        let reg = Registry::new(vec![&CARD, &SRC, &ANGELCARD, &PLAINCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-042".into()];
        g.players[0].security = vec![sec("T-PLAIN"), sec("T-ANG"), sec("T-PLAIN")];
        // Deck top (Vec tail) = the §8-1-3 digivolve draw, then a Recovery card under it.
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Optional view, then an explicit optional take even for one matching card.
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["YesNo", "Cards[\"T-ANG\"] 0..1"]);
    }

    // "You may search" is optional (§15-9 / Q2077): answering NO to the gate leaves the [Angel] in
    // security and adds nothing (no Recovery). Reverting the gate would make this impossible to decline.
    #[test]
    fn may_decline_search() {
        let reg = Registry::new(vec![&CARD, &SRC, &ANGELCARD, &PLAINCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-042".into()];
        g.players[0].security = vec![sec("T-PLAIN"), sec("T-ANG"), sec("T-PLAIN")];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.decision().expect("view gate").kind, DecisionKind::YesNo);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANG".to_string()),
            "declined: [Angel] not added to hand"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-ANG"),
            "declined: [Angel] stays in security"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "declined: no search, no Recovery — size unchanged"
        );
    }

    // No [Angel] in security → nothing added, NO Recovery (the deck top stays).
    #[test]
    fn no_match_no_recovery() {
        let reg = Registry::new(vec![&CARD, &SRC, &ANGELCARD, &PLAINCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-042".into()];
        g.players[0].security = vec![sec("T-PLAIN"), sec("T-PLAIN")];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.decision().expect("view gate").kind, DecisionKind::YesNo);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let decision = e.decision().expect("private inspection");
        assert!(decision.prompt.inspection.is_some());
        assert!(matches!(
            &decision.kind,
            DecisionKind::ChooseCards { min: 0, max: 0, .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Indices(Vec::new())),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no Recovery: security size unchanged"
        );
    }

    static LADYDEVIMON: CardDef = CardDef {
        number: "T-LADY",
        name: "レディーデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MIREI: CardDef = CardDef {
        number: "T-MIREI",
        name: "御神楽ミレイ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effects[1] [Your Turn][OPT] `When::WhenPlayed`: playing [LadyDevimon] gains 1 memory.
    #[test]
    fn when_played_ladydevimon_gains_memory() {
        let reg = Registry::new(vec![&CARD, &LADYDEVIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT11-042"]));
        g.players[0].hand = vec!["T-LADY".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 4 + 1,
            "paid the 4 play cost, then gained 1 memory when [LadyDevimon] was played"
        );
    }

    // effects[2] [Your Turn][OPT] `When::WhenTamerPlayed`: playing [Mirei Mikagura] also gains 1
    // memory (the shared OPT key with effects[1]).
    #[test]
    fn when_tamer_played_mirei_gains_memory() {
        let reg = Registry::new(vec![&CARD, &MIREI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT11-042"]));
        g.players[0].hand = vec!["T-MIREI".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 3 + 1,
            "paid the 3 play cost, then gained 1 memory when [Mirei Mikagura] was played"
        );
    }

    // Regression: this card's inherited `[Opponent's Turn]` grant asks
    // `effective_colors` about EVERY battle instance of its controller — including the very
    // carrier the grant is landing on. Before the read carried a budget, that self-question
    // re-entered `collect_modifiers` on the same instance forever: on a board with an
    // [Angel]-trait carrier and no purple Digimon, `effective_dp` overflowed the stack and
    // aborted the process (SIGABRT — the one failure the server's `catch_unwind` cannot
    // contain). Route the read back through the free `crate::effective_colors` and this test
    // does not fail, it kills the test binary.
    static ANGELTOP: CardDef = CardDef {
        number: "T-ANGELTOP",
        name: "Angeltopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };

    #[test]
    fn inherited_purple_check_on_an_angel_carrier_terminates() {
        let reg = Registry::new(vec![&CARD, &ANGELTOP]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn: the `[Opponent's Turn]` inherited box is live
        g.players[0].battle.push(Instance::new(
            1,
            vec!["BT11-042".to_string(), "T-ANGELTOP".to_string()],
        ));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "no purple Digimon: no grant, and above all a finite answer"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the purple condition is unmet"
        );
    }

    #[test]
    fn inherited_keyword_changes_battle_outcome() {
        static HOST: CardDef = CardDef {
            number: "TEST-KW-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            colors: &[Color::Purple],
            traits: &[crate::TypeTrait::ANGEL],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance::new(
            1,
            vec![CARD.number.into(), HOST.number.into()],
        ));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            false,
        );
    }
}
