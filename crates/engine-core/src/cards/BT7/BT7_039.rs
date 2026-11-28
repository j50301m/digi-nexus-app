//! BT7-039 Stefilmon（スティフィルモン） — Yellow Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Beastkin], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [When Digivolving] If this Digimon has 1 digivolution card, you may place up to 2 level 4
//!         or lower yellow Digimon cards from your hand at the bottom of this Digimon's digivolution
//!         cards in any order. Then, ＜Draw 1＞ for each Digimon card you placed. (Draw 1 card from
//!         your deck.)
//! Inherited: [Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞,
//!            1 of your Digimon gains ＜Security Attack +1＞ for the turn.
//! Security: (none)
//!
//! References: Q1567.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_039::PLACE_PICK;
use crate::decision::prompt::catalog::bt7_039::SEC_ATK_PICK;

fn yellow_le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Yellow)
        && d.is_level_at_most(4)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has 1 digivolution card" — exactly 1 (stack = [under, top]).
    if digivolution_card_count(ctx.game, &me) != 1 {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_le4_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing); // nothing to place
    }
    // "up to 2" mass pick — label only, no gate (0..=2). Capped to the candidate count.
    let max = hand_cands.len().min(2) as u8;
    let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
    let picked =
        ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 0, max, &PLACE_PICK), &[])?;
    let hand_indices: Vec<usize> = picked
        .iter()
        .filter_map(|&j| hand_cands.get(j).map(|(i, _)| *i))
        .collect();
    if hand_indices.is_empty() {
        return Ok(Outcome::Nothing); // declined the optional placement
    }
    let ops = Simultaneous::PlaceCardsUnder {
        order: PlacementOrder::Selected,
        host: me,
        cards: hand_indices
            .into_iter()
            .map(|index| UnderCardPlacement::Hand {
                index,
                bottom: true,
            })
            .collect(),
    }
    .into_ops();
    Ok(Outcome::then_sequence(ops, move |_ctx, applied| {
        let placed = applied.count(0);
        if placed == 0 {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: p,
            n: placed as u8,
        }]))
    }))
}

/// INH box: 1 of your Digimon gains ＜Security Attack +1＞ for the turn (after the ＜Digi-Burst＞
/// effect resolves, Q1567). The carrying card is already trashed, so `self_iid` is `None`; the
/// pending effect's `controller` is the trashing OWNER (`enqueue_digiburst_trash_triggers`), so
/// `Filter::your_digimon()` (controller-relative) is exactly "1 of your Digimon".
fn digiburst_grant_security_attack(ctx: &Ctx) -> RunResult {
    let Event::TrashedAsDigiBurstCost { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &SEC_ATK_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-039",
    name: "スティフィルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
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
                "[When Digivolving] If this Digimon has 1 digivolution card, you may place up to 2 level 4 or lower yellow Digimon cards from your hand at the bottom of this Digimon's digivolution cards in any order. Then, ＜Draw 1＞ for each Digimon card you placed. (Draw 1 card from your deck.)",
                "【進化時】このデジモンの進化元が1枚のとき、自分の手札から、Lv.4以下の黄のデジモンカード2枚までをこのデジモンの進化元の下に好きな順番で置ける。その後、置いたデジモンカード1枚ごとに≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【進化時】此數碼寶貝的進化元1張時，從我方手牌中，可將Lv.4以下的黃色數碼寶貝卡至多2張依任意順序放置在此數碼寶貝的進化元下面。之後，每放置1張數碼寶貝卡《1抽》（從我方的卡組中抽取1張卡片）。",
                "【进化时】当此数码宝贝的进化源为1张时，可以从我方的手牌中，将最多2张等级不高于Lv.4的黄色数码宝贝卡牌自选顺序置于此数码宝贝进化源的最下方。此后，放置的数码宝贝卡牌每有1张就《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, 1 of your Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、このターンの間、自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【我方回合】此數碼寶貝因發揮《數碼爆裂》效果而被廢除時，在這個回合，我方1隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【我方的回合】当此卡牌因此数码宝贝发动的《数码爆裂》效果而被丢弃时，本回合中，我方的1只数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::TrashedAsDigiBurstCost,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| digiburst_grant_security_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    // A non-yellow deck filler: drawn by §8-1-3 / placement draws, but NOT a yellow-Lv.4 placement
    // candidate, so the drawn card never inflates the placement options.
    static DECKFILL: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    // A ＜Digi-Burst 1＞ host carrying Stefilmon as an under-card (to exercise the INH box).
    static BURSTER: CardDef = CardDef {
        number: "T-BURST",
        name: "Bursermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        properties: &[Property::DigiBurst(1)],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| digivolution_card_count(ctx.game, me) >= 1)
                })),
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashChosenDigivolution {
                            iid: me,
                            count: Declared::Fixed(1),
                            digiburst: true,
                            selected: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box 1: digivolve onto a Lv.4 (1 digivolution card after) → place 2 yellow Lv.4 from hand at
    // the bottom, then draw 2.
    #[test]
    fn places_two_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &SRC4, &Y4, &FILL, &DECKFILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // Lv.4 source → 1 digivolution card after
        g.players[0].hand = vec!["BT7-039".into(), "T-Y4".into(), "T-Y4".into()];
        // Non-candidate (blue) deck filler: §8-1-3 draw + 2 placement draws never add a yellow-Lv.4.
        g.players[0].deck = vec!["T-DECK".into(); 4];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                // The placement pick: after the digivolve the hand is [T-Y4, T-Y4, T-DECK]; only the
                // two yellow Lv.4 are candidates (the §8-1-3-drawn blue card is not).
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 2, "two yellow Lv.4 candidates");
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stef = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("stef");
        // Stack: 2 placed (bottom) + original source + Stefilmon top = 4.
        assert_eq!(stef.stack().len(), 4, "2 placed at bottom + source + top");
        assert_eq!(stef.stack_top().map(String::as_str), Some("BT7-039"));
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-Y4"),
            "both Lv.4 cards left the hand (placed under)"
        );
        // §8-1-3 digivolve draw (1) + 2 placement draws = 3 cards drawn.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 3,
            "digivolve draw + 2 placement draws"
        );
    }

    // box 1 condition: with 2+ digivolution cards the placement is skipped entirely.
    #[test]
    fn skips_with_more_than_one_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &SRC4, &Y4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 20;
        // Source already has an under-card → after digivolve there are 2 digivolution cards.
        g.players[0].battle.push(inst(1, &["T-FILL", "T-SRC4"]));
        g.players[0].hand = vec!["BT7-039".into(), "T-Y4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => {
                    panic!("no placement pick at 2 digivolution cards")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-Y4"),
            "the Lv.4 stayed in hand (placement skipped)"
        );
    }

    // INH box: trashing Stefilmon as a ＜Digi-Burst＞ cost grants 1 of your Digimon ＜Security Attack +1＞.
    #[test]
    fn digiburst_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &BURSTER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 20;
        // Burster over Stefilmon (the burst-cost under-card).
        g.players[0].battle.push(inst(1, &["BT7-039", "T-BURST"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the chosen Digimon holds ＜Security Attack +1＞"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT7-039"),
            "Stefilmon stayed trashed (no self-return — that's BT7-031, not this card)"
        );
    }
}
