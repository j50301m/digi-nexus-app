//! BT20-011 ExVeemon（エクスブイモン） — digimon / red / Lv.4 / DP 4000 / play 4 / Champion / Free / [Mythical Dragon].
//! Digivolve: colors red·purple; cost 2; level 3.
//! Effect: 【登場時】【進化時】DP3000以下の相手のデジモン1体を消滅させる。その後、自分のターンなら、自分のデジモン2体で手札の名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードにジョグレス進化できる。
//! Inherited: 【自分のターン】このデジモンをDP+2000。
//! Security: (none)

use crate::card_query::catalog::bt20_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_011::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::bt20_011::DELETE_PICK;
/// A DNA-capable hand Digimon named [Imperialdramon] OR with the [Free] attribute (the "then" target).
fn imperialdramon_or_free(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && (query::NAME_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt20_011::TRAIT_EXACT_1.matches(&d))
}

// [On Play] [When Digivolving] delete ≤3000 opp; then if your turn, 2 of your Digimon may DNA digivolve.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) Delete 1 opponent Digimon with 3000 DP or less (mandatory if a target exists).
    if let Some(del) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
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
    number: "BT20-011",
    name: "エクスブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Red, Purple]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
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
            "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 3000 DP or less. Then, if it's your turn, 2 of your Digimon may DNA digivolve into a Digimon card with [Imperialdramon] in its name or the [Free] trait in the hand.",
            "【登場時】【進化時】DP3000以下の相手のデジモン1体を消滅させる。その後、自分のターンなら、自分のデジモン2体で手札の名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードにジョグレス進化できる。",
            "【登場時】【進化時】消滅對方1隻DP值3000以下的數碼寶貝。之後，若是我方回合，可將我方2隻數碼寶貝合體進化成手牌中名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡。",
            "【登场时】【进化时】消灭对方1只DP不高于3000的数码宝贝。此后，若在我方的回合中，则可以将我方2只数码宝贝合步进化成手牌中的名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Digimon with ≤3000 DP (the delete target).
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Lv.3 base for the [When Digivolving] path.
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Lv.3 DNA source (paired with the purple source below).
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &WEAK, &RED3, &REDSRC, &PURPLESRC, &IMPERIAL])
    }

    // [On Play]: delete a ≤3000 opp Digimon, then DNA digivolve 2 of your Digimon into [Imperialdramon].
    #[test]
    fn on_play_deletes_then_dna_digivolves() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // Two DNA sources in play; the opponent has a ≤3000 Digimon to delete.
        g.players[0].battle.push(inst(1, &["T-RS"])); // red Lv.5 source
        g.players[0].battle.push(inst(2, &["T-PS"])); // purple Lv.5 source
        g.players[1].battle.push(inst(10, &["T-WEAK"]));
        g.players[0].hand = vec!["BT20-011".into(), "T-IMP".into()];
        g.players[0].deck = vec!["T-R3".into(); 3]; // DNA digivolve draws 1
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
                DecisionKind::ChooseDigimon { options, max, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(max as usize).collect(),
                )),
                // The one DNA window: the hand Imperialdramon + the red/purple Lv.5 pair.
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
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 opponent Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IMP")),
            "2 of your Digimon DNA digivolved into Imperialdramon"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): delete a ≤3000 opp Digimon, then DNA
    // digivolve 2 of your Digimon into [Imperialdramon], via a real digivolve.
    #[test]
    fn when_digivolving_deletes_then_dna_digivolves() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R3"])); // the digivolve source
        g.players[0].battle.push(inst(2, &["T-RS"])); // red Lv.5 DNA source
        g.players[0].battle.push(inst(3, &["T-PS"])); // purple Lv.5 DNA source
        g.players[1].battle.push(inst(10, &["T-WEAK"]));
        g.players[0].hand = vec!["BT20-011".into(), "T-IMP".into()];
        g.players[0].deck = vec!["T-R3".into(); 3];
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
                DecisionKind::ChooseDigimon { options, max, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(max as usize).collect(),
                )),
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
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 opponent Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IMP")),
            "2 of your Digimon DNA digivolved into Imperialdramon"
        );
    }

    #[test]
    fn dna_clause_skipped_on_opponent_turn() {
        static CALLER: CardDef = CardDef {
            number: "T-CALLER",
            name: "Caller",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: 0,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &WEAK, &REDSRC, &PURPLESRC, &IMPERIAL, &CALLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RS"]));
        g.players[0].battle.push(inst(2, &["T-PS"]));
        g.players[1].battle.push(inst(10, &["T-WEAK"]));
        g.players[1].battle.push(inst(11, &["T-CALLER"]));
        g.players[0].hand = vec!["BT20-011".into(), "T-IMP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 11 });
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("DNA must not be offered off turn: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(c.players[1].trash, vec!["T-WEAK"]);
        assert_eq!(c.players[0].hand, vec!["T-IMP"]);
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].battle.iter().any(|i| i.iid == 2));
    }

    // Inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_grants_2000_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-011", "T-IMP"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000 + 2000,
            "+2000 on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
