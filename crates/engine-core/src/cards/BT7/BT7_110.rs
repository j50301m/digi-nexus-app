//! BT7-110 Evolution Ancient（エボリューションエンシェント） — White Option, play cost 0.
//! Effect: If you have a Digimon with [Hybrid] in its traits in play, you may use this Option card
//!         without meeting its color requirements.
//!         [Main] Your level 4 Digimon can digivolve into 1 Digimon card in your hand with matching
//!         colors and [Ten Warriors] in its traits for its digivolution cost, ignoring its level.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! References: Q1677.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_110::SOURCE_PICK;
use crate::decision::prompt::catalog::bt7_110::TARGET_PICK;

/// A6 (Q1677): "you have a Digimon with [Hybrid] in its traits in play" — the colour-requirement
/// waiver gate. [Hybrid] = the TRAIT STRING (NOT `Form::Hybrid`).
fn has_hybrid_trait_in_play(c: &PersistentCtx) -> bool {
    c.game.battle(c.controller).any(|inst| {
        top_card_def(c.game, c.registry, inst.iid()).is_some_and(|d| {
            d.is_digimon() && crate::card_query::catalog::bt7_110::TRAIT_EXACT_1.matches(&d)
        })
    })
}

/// The hand slots this Lv.4 source may digivolve into: a [Ten Warriors] Digimon card sharing a
/// colour with it whose printed line — level waived, nothing else — accepts it.
fn eligible_hand_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    let source_colors = ctx.game.effective_colors(ctx.registry, &source);
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt7_110::IGNORE_LEVEL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            crate::card_query::catalog::bt7_110::TRAIT_EXACT_2.matches(&d)
                && d.printed_colors()
                    .iter()
                    .any(|col| source_colors.contains(col))
        },
    )
}

fn evolution_ancient(ctx: &Ctx) -> RunResult {
    // "One of YOUR Lv.4 Digimon" — only those with somewhere to go.
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().max_level(4).min_level(4))
        .into_iter()
        .filter(|s| !eligible_hand_slots(ctx, s.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(sources, 1, 1, &SOURCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    let cands = eligible_hand_slots(ctx, source.clone());
    let opts: Vec<CardId> = cands.iter().filter_map(|&i| hand.get(i).cloned()).collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_index) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: source,
        hand_index,
        // "for its digivolution cost, ignoring its level".
        payment: Payment::PrintedCost { discount: 0 },
        requirements: crate::effect_evolution::catalog::bt7_110::IGNORE_LEVEL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-110",
    name: "エボリューションエンシェント",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    color_waiver: Some(has_hybrid_trait_in_play),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] Your level 4 Digimon can digivolve into 1 Digimon card in your hand with matching colors and [Ten Warriors] in its traits for its digivolution cost, ignoring its level.",
                "【メイン】Lv.4の自分のデジモン1体は、手札の特徴に「十闘士」を持つ、同じ色のデジモンカード1枚にLv.を無視して進化コストを支払って進化できる。",
                "【主要】我方1隻Lv.4的數碼寶貝，可無視Lv.耗費進化消耗值進化成手牌中1張擁有「十鬥士」特徵顏色相同的數碼寶貝卡。",
                "【主要】我方1只Lv.4的数码宝贝，可以无视等级条件支付进化费用，进化成手牌中1张拥有“十斗士”特征且颜色与其相同的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| evolution_ancient(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Lv.4 Hybrid-trait Digimon — the source AND the [Hybrid]-trait board condition for the
    // colour waiver.
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Levelfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A red Lv.5 [Ten Warriors] hand target (colour matches the red source). Printed digivolve cost 4.
    static TW5_RED: CardDef = CardDef {
        number: "T-TW5R",
        name: "Tenred",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A blue Lv.5 [Ten Warriors] hand card (colour does NOT match the red source → not a target).
    static TW5_BLUE: CardDef = CardDef {
        number: "T-TW5B",
        name: "Tenblue",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    // Red on the card (so the effect's own colour-match accepts it) but its only line wants a BLUE
    // Lv.4 — waiving the level does not reach the colour clause.
    static TW5_RED_BLUE_LINE: CardDef = CardDef {
        number: "T-TW5RB",
        name: "Tenredblueline",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Only the LEVEL is waived: a [Ten Warriors] card whose line wants a BLUE Lv.4 still refuses a
    // red Lv.4 source, so no source qualifies and nothing is asked.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &LV4, &TW5_RED_BLUE_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-110".into(), "T-TW5RB".into()];
        g.players[0].battle.push(inst(1, &["T-L4"]));
        g.players[0].deck = vec!["T-L4".into(); 3];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut asked = 0;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    asked += 1;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => {
                    asked += 1;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(asked, 0, "no legal source → nothing is asked");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-L4".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TW5RB"),
            "the card stayed in hand"
        );
        assert_eq!(
            start - crate::memory_from(c, 0),
            0,
            "the Option is free and no digivolution cost was paid"
        );
    }

    // [Main]: a red Lv.4 digivolves into a red [Ten Warriors] hand card for cost 4, ignoring level.
    // The colour waiver lets the white Option be used (no white on board) thanks to the Hybrid Lv.4.
    #[test]
    fn main_digivolves_into_matching_ten_warriors_ignoring_level() {
        let reg = Registry::new(vec![&CARD, &LV4, &TW5_RED, &TW5_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-110".into(), "T-TW5R".into(), "T-TW5B".into()];
        g.players[0].battle.push(inst(1, &["T-L4"])); // red Lv.4 Hybrid source
        g.players[0].deck = vec!["T-L4".into(); 3]; // §8-1-3 bonus draw filler
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the Lv.4 source
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the red [Ten Warriors] matches colours; the blue one is excluded.
                    assert!(
                        options.iter().any(|c| c == "T-TW5R")
                            && !options.iter().any(|c| c == "T-TW5B")
                    );
                    let idx = options.iter().position(|c| c == "T-TW5R").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-TW5R"),
            "digivolved into the red Ten Warriors"
        );
        // Paid the target's printed digivolve cost (4); the §8-1-3 draw is unaffected memory-wise.
        assert_eq!(
            start - crate::memory_from(c, 0),
            4,
            "paid the printed digivolve cost (4)"
        );
    }

    // color_waiver (Q1677): with a [Hybrid]-trait Digimon in play, the white Option is legal to use
    // even with NO white card on the board.
    #[test]
    fn color_waiver_allows_use_without_white() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &LV4, &TW5_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-110".into(), "T-TW5R".into()];
        g.players[0].battle.push(inst(1, &["T-L4"])); // red Lv.4 Hybrid — no white anywhere
        g.players[0].deck = vec!["T-L4".into(); 3];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the [Hybrid] Digimon waives the white colour requirement (Q1677)"
        );
    }

    // Without a [Hybrid]-trait Digimon (and no white), the colour waiver does NOT apply, so the white
    // Option can't be used.
    #[test]
    fn no_hybrid_no_white_cannot_use() {
        use crate::legal_actions;
        // A plain red Lv.4 (NOT [Hybrid]).
        static PLAIN4: CardDef = CardDef {
            number: "T-P4",
            name: "Plainfourmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN4, &TW5_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-110".into(), "T-TW5R".into()];
        g.players[0].battle.push(inst(1, &["T-P4"]));
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "no [Hybrid] Digimon and no white card → can't use the white Option"
        );
    }

    // [Security]: the revealed card returns to its owner's hand.
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-L4"]));
        g.players[0].security = vec!["BT7-110".into()];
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
        assert!(e.committed().players[0].hand.iter().any(|x| x == "BT7-110"));
    }
}
