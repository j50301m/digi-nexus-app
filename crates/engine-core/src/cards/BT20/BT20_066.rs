//! BT20-066 Stingmon（スティングモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 /
//!   digivolve Purple,Red 2 from Lv.3 / Champion / Free / [Insectoid].
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 3 Digimon. Then, if it's your
//!     turn, 2 of your Digimon may DNA digivolve into a Digimon card with [Imperialdramon] in its name
//!     or the [Free] trait in the hand.
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! [Security] (none)
//! Q&A: (none) — mirrors BT20-011 ExVeemon (delete ≤3000, then DNA into [Imperialdramon]/[Free]); the
//!   only difference is the delete clause targets a LEVEL-3 Digimon, and Stingmon's own attribute is
//!   [Free] (so it is itself a valid Imperialdramon-DNA target in other contexts).

use crate::card_query::catalog::bt20_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_066::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::bt20_066::DELETE_PICK;
/// A DNA-capable hand Digimon named [Imperialdramon] OR with the [Free] attribute (the "then" target).
fn imperialdramon_or_free(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && (query::NAME_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt20_066::TRAIT_EXACT_1.matches(&d))
}

// [On Play] [When Digivolving] delete 1 opp Lv.3; then if your turn, 2 of your Digimon may DNA digivolve.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) Delete 1 opponent LEVEL-3 Digimon (mandatory if a target exists).
    if let Some(del) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: del });
    }
    if ops.is_empty() {
        dna_digivolve(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| dna_digivolve(ctx)))
    }
}

fn dna_digivolve(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    if ctx.game.turn() == p {
        let dna_hand: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(imperialdramon_or_free))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let source_pool: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
        if !dna_hand.is_empty()
            && source_pool.len() >= 2
            && let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
                DnaTargetSlot {
                    zone: CardZone::Hand,
                    candidates: dna_hand,
                },
                DnaSourceSlots::optional_pool(source_pool),
                None,
                &DNA_SET_PROMPT,
            )?
        {
            ops.push(Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT20-066",
    name: "スティングモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Purple, Red]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Delete 1 of your opponent's level 3 Digimon. Then, if it's your turn, 2 of your Digimon may DNA digivolve into a Digimon card with [Imperialdramon] in its name or the [Free] trait in the hand.",
            "【登場時】【進化時】Lv.3の相手のデジモン1体を消滅させる。その後、自分のターンなら、自分のデジモン2体で手札の名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードにジョグレス進化できる。",
            "【登場時】【進化時】消滅對方1隻Lv.3的數碼寶貝。之後，若是我方回合，可將我方2隻數碼寶貝合體進化成手牌中名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡。",
            "【登场时】【进化时】消灭对方1只Lv.3的数码宝贝。此后，若在我方的回合中，则可以将我方2只数码宝贝合步进化成手牌中的名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    // inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent level-3 Digimon (the delete target).
    static OPP_LV3: CardDef = CardDef {
        number: "T-OL3",
        name: "OppLv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(6000), // high DP, still Lv.3 — proves the gate is by LEVEL, not DP.
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-OL4",
        name: "OppLv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A purple Lv.3 base for the [When Digivolving] path.
    static PUR3: CardDef = CardDef {
        number: "T-P3",
        name: "Pur3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Two Lv.5 DNA sources (red + purple).
    static REDSRC: CardDef = CardDef {
        number: "T-RS",
        name: "RedSrcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PURPLESRC: CardDef = CardDef {
        number: "T-PS",
        name: "PurpleSrcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A DNA-capable [Imperialdramon]-named hand card (red Lv.5 + purple Lv.5).
    static IMPERIAL: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &OPP_LV3, &OPP_LV4, &PUR3, &REDSRC, &PURPLESRC, &IMPERIAL, &CARRIER,
        ])
    }

    #[test]
    fn attribute_is_free() {
        assert_eq!(
            CARD.attribute.as_trait(),
            ["フリー"],
            "[Free] is the ATTRIBUTE"
        );
    }

    // [On Play]: delete the LEVEL-3 opponent (not the Lv.4), then DNA digivolve 2 into Imperialdramon.
    #[test]
    fn on_play_deletes_lv3_then_dna_digivolves() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RS"])); // red Lv.5 source
        g.players[0].battle.push(inst(2, &["T-PS"])); // purple Lv.5 source
        g.players[1].battle.push(inst(10, &["T-OL3"])); // Lv.3 (deletable)
        g.players[1].battle.push(inst(11, &["T-OL4"])); // Lv.4 (NOT deletable)
        g.players[0].hand = vec!["BT20-066".into(), "T-IMP".into()];
        g.players[0].deck = vec!["T-P3".into(); 3]; // DNA digivolve draws 1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-RS"))
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                // The mandatory delete pick (min/max 1) — the Lv.3 (iid 10) only, never the Lv.4.
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    if options.len() == 1 {
                        assert!(options.contains(&10) && !options.contains(&11));
                    }
                    let pick: Vec<crate::Iid> =
                        options.iter().copied().take(max as usize).collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                // The one DNA window: the hand Imperialdramon + the red/purple Lv.5 pair (NOT the
                // just-played Stingmon, which would leave the DnaReq unmatched).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-IMP",
                    &["T-RS", "T-PS"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 opponent stays (not level 3)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IMP")),
            "2 of your Digimon DNA digivolved into Imperialdramon"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): delete the LEVEL-3 opponent, then DNA
    // digivolve 2 into Imperialdramon, via a real digivolve.
    #[test]
    fn when_digivolving_deletes_lv3_then_dna_digivolves() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"])); // the digivolve source
        g.players[0].battle.push(inst(2, &["T-RS"])); // red Lv.5 DNA source
        g.players[0].battle.push(inst(3, &["T-PS"])); // purple Lv.5 DNA source
        g.players[1].battle.push(inst(10, &["T-OL3"])); // Lv.3 (deletable)
        g.players[1].battle.push(inst(11, &["T-OL4"])); // Lv.4 (NOT deletable)
        g.players[0].hand = vec!["BT20-066".into(), "T-IMP".into()];
        g.players[0].deck = vec!["T-P3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-RS"))
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    let pick: Vec<crate::Iid> =
                        options.iter().copied().take(max as usize).collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-IMP",
                    &["T-RS", "T-PS"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 opponent stays (not level 3)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IMP")),
            "2 of your Digimon DNA digivolved into Imperialdramon"
        );
    }

    // Without a DNA hand target, deletion still resolves.
    #[test]
    fn dna_clause_skipped_without_dna_target() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // your turn — the play is legal; the DNA clause is gated on a hand target
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RS"]));
        g.players[0].battle.push(inst(2, &["T-PS"]));
        g.players[1].battle.push(inst(10, &["T-OL3"]));
        // Hand holds Stingmon + a plain Lv.3 (NOT [Imperialdramon] / [Free]) → no DNA target.
        g.players[0].hand = vec!["BT20-066".into(), "T-P3".into()];
        g.players[0].deck = vec!["T-P3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_dna_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_dna_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_dna_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the delete still runs"
        );
        assert!(
            !saw_dna_gate,
            "the DNA yes/no gate is NOT offered when there is no DNA hand target"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IMP")),
            "no DNA digivolve happened"
        );
    }

    // inherited ＜Retaliation＞: a buried Stingmon grants ＜Retaliation＞ to its carrier.
    #[test]
    fn inherited_grants_retaliation() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-066", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "carrier gains inherited ＜Retaliation＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
