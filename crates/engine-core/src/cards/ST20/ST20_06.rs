//! ST20-06 Angewomon（エンジェウーモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Archangel]/[ADVENTURE], Vaccine, rarity SR.
//! Digivolve: (a) [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3
//!            (b) Yellow Lv.4: Cost 3
//! Effect: [On Play] [When Digivolving] 1 of your other Digimon may digivolve into a Digimon card
//!         with the [ADVENTURE] trait in the hand without paying the cost.
//!         [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of
//!         them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn.
//!         Then, 1 of your Digimon may attack.
//! Inherited: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!            Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_06::EVO_CARD;
use crate::decision::prompt::catalog::st20_06::EVO_GATE;
use crate::decision::prompt::catalog::st20_06::EVO_TARGET;

fn free_digivolve_other(ctx: &ActivationCtx) -> RunResult {
    // Build the valid (target, hand card) pairs: distinct hand [ADVENTURE] Digimon cards with
    // ≥1 eligible OTHER source. `blast_digivolve_sources` is the §16-26-shaped single
    // eligibility source (line accepted by the source's CURRENT top + no "can't digivolve"
    // restriction); only the cost is waived.
    let hand = ctx.game.own_hand();
    let mut cards: Vec<usize> = Vec::new();
    let mut targets: Vec<Iid> = Vec::new();
    for (hand_index, card) in hand.iter().enumerate() {
        let ok = ctx.registry.get(card).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && adventure(&d, &crate::card_query::catalog::st20_06::TRAIT_EXACT_1)
        });
        if !ok {
            continue;
        }
        let sources: Vec<Iid> = ctx
            .blast_digivolve_sources(card)
            .into_iter()
            .filter(|s| Some(s) != ctx.self_iid.clone().as_ref()) // "1 of your OTHER Digimon"
            .collect();
        if sources.is_empty() {
            continue;
        }
        cards.push(hand_index);
        for s in sources {
            if !targets.contains(&s) {
                targets.push(s);
            }
        }
    }
    // "may": gate first (skip everything when no pair exists), then the two mandatory picks.
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVO_GATE, |ctx| {
        let pairs: Vec<_> = cards
            .iter()
            .flat_map(|&index| {
                targets
                    .iter()
                    .filter(move |&target| {
                        ctx.game
                            .own_hand()
                            .get(index)
                            .is_some_and(|card| ctx.blast_digivolve_sources(card).contains(target))
                    })
                    .cloned()
                    .map(move |target| (index, target))
            })
            .collect();
        let Some((into, target)) =
            ctx.pick_zone_card_host_pair_prompt(CardZone::Hand, &pairs, &EVO_CARD, &EVO_TARGET)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target,
            hand_index: into,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "ST20-06",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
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
    ],
    // The localized special-condition text explicitly labels engine requirement 0.
    // The database's colour-cost array is not the index source for this mapping.
    digivolve_labels: &[(
        DigivolveLabel::Printed(0),
        PromptText::new(
            "Lv.4 with the [ADVENTURE] trait",
            "特徴に「アドベンチャー」を持つLv.4",
            "擁有「大冒險」特徵的Lv.4",
            "拥有“大冒险”特征的Lv.4",
        ),
    )],
    traits: &[crate::TypeTrait::ARCHANGEL, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your other Digimon may digivolve into a Digimon card with the [ADVENTURE] trait in the hand without paying the cost.",
                "【登場時】【進化時】他の自分のデジモン1体を手札の特徴に「アドベンチャー」を持つデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【進化時】我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中擁有「大冒險」特徵的數碼寶貝卡。",
                "【登场时】【进化时】可以不支付费用将我方另1只数码宝贝进化成手牌中拥有“大冒险”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「アドベンチャー」を持つなら、ターン終了まで、自分のデジモン1体は≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「大冒險」特徵，在回合結束前，我方1隻數碼寶貝獲得《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“大冒险”特征，则直到回合结束为止，我方的1只数码宝贝获得《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_digivolve_other(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_digivolve_other(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    adventure_ally_alliance_then_attack(
                        ctx,
                        &crate::card_query::catalog::st20_06::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    persistent: &[INHERITED_ALLIANCE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [ADVENTURE] source — the only board Digimon the hand card's line accepts.
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Lv.3 Digimon that does NOT satisfy the hand card's Lv.4 line → never offered.
    static LOW3: CardDef = CardDef {
        number: "T-LOW3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // The [ADVENTURE] Lv.5 hand card with the ST20-style trait line (Lv.4 w/[ADVENTURE]: cost 3).
    static EVO5: CardDef = CardDef {
        number: "T-EVO5",
        name: "Evomon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn setup() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(2, &["T-SRC4"]), inst(3, &["T-LOW3"])];
        g.players[0].hand = vec!["ST20-06".into(), "T-EVO5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g
    }

    #[test]
    fn same_price_conditions_show_localized_adventure_and_keep_both_choices() {
        // This explicit assertion also pins the authored description to its engine requirement.
        assert_eq!(CARD.digivolve[0].traits, &["アドベンチャー"]);
        assert_eq!(CARD.digivolve[0].level, Some(4));
        assert_eq!(CARD.digivolve[1].colors, &[Color::Yellow]);
        let reg = Registry::new(vec![&CARD, &SRC4, &FILLER]);
        for choice in [0, 1] {
            let mut g = setup();
            g.players[0].battle = vec![inst(2, &["T-SRC4"])];
            g.players[0].hand = vec!["ST20-06".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2
                }),
                StepResult::AwaitDecision
            );
            let decision = e.decision().unwrap();
            assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
            let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
                panic!("requirements")
            };
            assert_eq!(labels.len(), 2);
            for (text, term) in [
                (labels[0].en.as_ref(), "ADVENTURE"),
                (labels[0].ja.as_ref(), "アドベンチャー"),
                (labels[0].zh_hant.as_ref(), "大冒險"),
                (labels[0].zh_hans.as_ref(), "大冒险"),
            ] {
                assert!(text.contains(term) && text.ends_with("3"), "{text}");
            }
            assert!(!labels[0].ja.contains("ADVENTURE"));
            assert!(!labels[0].zh_hant.contains("ADVENTURE"));
            assert!(labels[1].en.contains("Yellow"));
            assert_eq!(
                e.answer_choice(Answer::Number(choice)),
                StepResult::AwaitDecision
            );
            let DecisionKind::ChoosePendingEffect { options } =
                &e.decision().expect("effect order").kind
            else {
                panic!("expected effect order");
            };
            assert_eq!(options.len(), 2);
            assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
            assert_eq!(e.committed().memory, 7);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack()
                    .last()
                    .map(String::as_str),
                Some("ST20-06")
            );
            assert_eq!(e.committed().players[0].hand.len(), 1);
        }
    }

    // [On Play]: the free digivolve still validates the target's lines (only the Lv.4
    // [ADVENTURE] source is offered — the Lv.3 and Angewomon itself are not) and waives only
    // the cost. The digivolve then fires Angewomon's OWN shared box (an [ADVENTURE] Digimon
    // of yours just digivolved).
    #[test]
    fn free_digivolve_validates_line_and_waives_cost() {
        let reg = Registry::new(vec![&CARD, &SRC4, &LOW3, &EVO5, &FILLER]);
        let mut e = Engine::new(setup(), &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut target_options: Option<Vec<crate::Iid>> = None;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&EVO_GATE) => {
                    e.answer_choice(Answer::Bool(true))
                }
                // The shared box's attack gate fires after the digivolve — decline it.
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if label.as_ref() == Some(&ADVENTURE_ATTACKER_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&EVO_TARGET) =>
                {
                    target_options = Some(options);
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&ADVENTURE_ALLIANCE_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseGrouped { locations, .. } => {
                    target_options = Some(
                        locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect(),
                    );
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            target_options,
            Some(vec![2]),
            "only the Lv.4 [ADVENTURE] source satisfies the hand card's line (no Lv.3, no self)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(2),
            "the source stacked the hand card on top"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-EVO5"),
            "iid 2 digivolved into the hand [ADVENTURE] card"
        );
        assert_eq!(
            c.memory, 3,
            "only the play cost 7 was paid — the digivolve cost was waived"
        );
        // §8-1-3 digivolve draw: hand had 2, played 1, blasted 1, drew 1 → 1 left.
        assert_eq!(c.players[0].hand.len(), 1);
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Alliance),
            "the free digivolve triggered Angewomon's own shared box (Digivolved half)"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same free-digivolve body on the
    // digivolve trigger (a plain Yellow Lv.4 base so only the printed line matches).
    #[test]
    fn when_digivolving_free_digivolves_another() {
        static Y4: CardDef = CardDef {
            number: "T-Y4",
            name: "Yellow4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &EVO5, &FILLER, &Y4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["T-Y4"]), inst(2, &["T-SRC4"])];
        g.players[0].hand = vec!["ST20-06".into(), "T-EVO5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&EVO_GATE) => {
                    e.answer_choice(Answer::Bool(true))
                }
                // The shared box's attack gate fires after the free digivolve — decline it.
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if label.as_ref() == Some(&ADVENTURE_ATTACKER_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the activation resolved");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-EVO5"),
            "the OTHER Digimon digivolved into the hand [ADVENTURE] card"
        );
        assert_eq!(
            c.memory,
            10 - 3,
            "only Angewomon's own line cost 3 was paid — the second digivolution was free"
        );
    }

    // Declining the "may" gate leaves the board unchanged.
    #[test]
    fn declining_gate_leaves_board_unchanged() {
        let reg = Registry::new(vec![&CARD, &SRC4, &LOW3, &EVO5, &FILLER]);
        let mut e = Engine::new(setup(), &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-SRC4"),
            "no digivolve happened"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-EVO5".to_string()],
            "the hand card stays"
        );
        assert_eq!(c.memory, 3, "only the play cost was paid");
    }

    // No valid (target, hand card) pair → the clause is skipped without ANY prompt.
    #[test]
    fn no_valid_pair_skips_the_question() {
        let reg = Registry::new(vec![&CARD, &LOW3, &EVO5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        // Only a Lv.3 on the board: the hand card's Lv.4 line accepts nothing.
        g.players[0].battle = vec![inst(3, &["T-LOW3"])];
        g.players[0].hand = vec!["ST20-06".into(), "T-EVO5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }
}
