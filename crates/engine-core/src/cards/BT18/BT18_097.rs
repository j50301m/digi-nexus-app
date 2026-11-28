//! BT18-097 Dark to Light, Thunder to Gunfire（闇は光に雷牙は砲に） — Option / Yellow·Purple·Black / play cost 3 /
//!   [Ten Warriors].
//! Effect: [Main] You may place up to 5 [Hybrid] trait cards with different names from your hand or
//!           trash under 1 of your Tamers. Then, 1 of your Tamers with 5 or more cards under it may
//!           digivolve into [MagnaGarurumon] in the hand or trash, ignoring digivolution requirements
//!           and without paying the cost.
//! Inherited: (none)
//! Security: [Security] You may play 1 Tamer card with inherited effects from your hand or trash
//!           without paying the cost. Then, add this card to the hand.
//!
//! - `[Main]` (mirror of BT18-095 → [MagnaGarurumon]): step 1 = place up to 5 different-name [Hybrid]
//!   cards from hand/trash under a chosen Tamer (`common::place_hybrid_under_tamer`); step 2 = a Tamer
//!   with ≥5 under-cards MAY digivolve into [MagnaGarurumon] from hand/trash, ignoring reqs + free
//!   (`common::digivolve_named_onto_tamer`).
//! - `[Security]`: play 1 Tamer-with-inherited from hand or trash for free, then add this card to the
//!   hand (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_097::SEC_PLAY_GATE;

fn main_effect(ctx: &Ctx) -> RunResult {
    let mut first = Vec::new();
    place_hybrid_under_tamer(
        ctx,
        &mut first,
        &crate::card_query::catalog::bt18_097::TRAIT_EXACT_1,
    )?;
    if first.is_empty() {
        return digivolve_named_onto_tamer(
            ctx,
            &crate::card_query::catalog::bt18_097::NAME_EXACT_1,
            &crate::effect_evolution::catalog::bt18_097::IGNORE_ALL,
        );
    }
    Ok(Outcome::then_sequence(first, |ctx, _| {
        digivolve_named_onto_tamer(
            ctx,
            &crate::card_query::catalog::bt18_097::NAME_EXACT_1,
            &crate::effect_evolution::catalog::bt18_097::IGNORE_ALL,
        )
    }))
}

fn security_effect(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |card| (tamer_with_inherited)(&card),
        &SEC_PLAY_GATE,
    )?;
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-097",
    name: "闇は光に雷牙は砲に",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Purple, Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TEN_WARRIORS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Tamer card with inherited effects from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。此后，此卡牌加入手牌。",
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
                "[Main] You may place up to 5 [Hybrid] trait cards with different names from your hand or trash under 1 of your Tamers. Then, 1 of your Tamers with 5 or more cards under it may digivolve into [MagnaGarurumon] in the hand or trash, ignoring digivolution requirements and without paying the cost.",
                "【メイン】自分の手札/トラッシュから、特徴に「ハイブリッド体」を持ち、名称の異なるカード5枚までを自分のテイマー1体の下に置ける。その後、下にカードが5枚以上ある自分のテイマー1体を手札/トラッシュの「マグナガルルモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【主要】從我方手牌/廢卡區中，可將至多5張擁有「混合體」特徵名稱不同的卡片放置在我方1隻馴獸師下面。之後，我方1隻下面有5張以上卡片的馴獸師可無視進化條件，不需耗費消耗值即可進化成手牌/廢卡區中的「鎧甲加魯魯獸」。",
                "【主要】可以从我方的手牌/废弃区中，将最多5张拥有“混合体”特征且名称不同的卡牌置于我方1张驯兽师的下方。此后，可以不支付费用将我方1张下方有5张或更多卡牌的驯兽师无视进化条件进化成手牌/废弃区中的“盔甲加鲁鲁兽”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Yellow·Purple·Black Tamer so the Option's §4-22 colour requirement is met by the single host.
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Purple, Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Five DIFFERENT-name [Hybrid] cards.
    static H1: CardDef = CardDef {
        number: "T-H1",
        name: "Hyb1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H2: CardDef = CardDef {
        number: "T-H2",
        name: "Hyb2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H3: CardDef = CardDef {
        number: "T-H3",
        name: "Hyb3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H4: CardDef = CardDef {
        number: "T-H4",
        name: "Hyb4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H5: CardDef = CardDef {
        number: "T-H5",
        name: "Hyb5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static MAGNA: CardDef = CardDef {
        number: "T-MAG",
        name: "マグナガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place 5 different-name [Hybrid] from trash under the Tamer, then digivolve into
    // MagnaGarurumon from the hand for free.
    #[test]
    fn places_five_hybrid_then_digivolves_into_magna() {
        let reg = Registry::new(vec![&CARD, &TAMER, &H1, &H2, &H3, &H4, &H5, &MAGNA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TMR"]));
        g.players[0].hand = vec!["BT18-097".into(), "T-MAG".into()];
        // The five [Hybrid] cards live in the TRASH (exercises the trash-placement branch).
        g.players[0].trash = vec![
            "T-H1".into(),
            "T-H2".into(),
            "T-H3".into(),
            "T-H4".into(),
            "T-H5".into(),
        ];
        g.players[0].deck = vec!["T-H1".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Place picks: choose the first H-card option (NOT T-MAG — keep MagnaGarurumon in hand
                // to digivolve into; MagnaGarurumon also carries [Hybrid], so it is offered too).
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c != "T-MAG").unwrap_or(0);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![idx]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    options, locations, ..
                } => {
                    let selected = options
                        .iter()
                        .enumerate()
                        .filter_map(|(i, card)| {
                            (card.starts_with("T-H") || locations[i].is_some()).then_some(i)
                        })
                        .collect();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(selected),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let selected = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, selected)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-MAG"),
            "the Tamer (≥5 under) digivolved into MagnaGarurumon for free"
        );
        assert!(
            host.stack().len() >= 6,
            "≥5 [Hybrid] under + MagnaGarurumon on top"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[1] [Security]: no Tamer-with-inherited to play → declines the optional part, then
    // unconditionally adds this card to the hand.
    #[test]
    fn security_adds_to_hand_with_no_tamer_to_play() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT18-097".into()];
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
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-097"),
            "the card was added to hand"
        );
    }

    // Without 5 cards under any Tamer, the digivolve step does nothing.
    #[test]
    fn no_digivolve_without_five_under() {
        let reg = Registry::new(vec![&CARD, &TAMER, &H1, &MAGNA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TMR"]));
        g.players[0].hand = vec!["BT18-097".into(), "T-MAG".into(), "T-H1".into()];
        g.players[0].deck = vec!["T-H1".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Place only the single [Hybrid], then decline / nothing eligible.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMaterials {
                    options, locations, ..
                } => {
                    let selected = options
                        .iter()
                        .enumerate()
                        .filter_map(|(i, card)| {
                            (card == "T-H1" || locations[i].is_some()).then_some(i)
                        })
                        .collect();
                    e.answer_choice(Answer::Indices(selected))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TMR"),
            "only 1 under ⇒ the ≥5 digivolve step did not fire (Tamer still on top)"
        );
    }
    #[test]
    fn named_digivolve_keeps_distinct_hand_and_trash_card_labels() {
        static OTHER_MAGNA: CardDef = CardDef {
            number: "T-MAG-OTHER",
            name: "マグナガルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &H1, &MAGNA, &OTHER_MAGNA]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.players[0]
            .battle
            .push(inst(1, &["T-H1", "T-H1", "T-H1", "T-H1", "T-H1", "T-TMR"]));
        g.players[0].hand = vec!["BT18-097".into(), "T-MAG".into()];
        g.players[0].trash = vec!["T-MAG-OTHER".into()];
        g.players[0].deck = vec!["T-H1".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseGrouped { options, zones, .. } =
            e.decision().unwrap().kind.selection_kind()
        else {
            panic!("source pick");
        };
        assert_eq!(
            options,
            &vec![
                "T-MAG".to_owned(),
                "T-MAG-OTHER".to_owned(),
                "T-TMR".to_owned()
            ]
        );
        assert_eq!(
            zones,
            &vec![CardZone::Hand, CardZone::Trash, CardZone::Battle]
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some("T-MAG-OTHER")
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec!["T-MAG".to_owned(), "T-H1".to_owned()]
        );
        assert!(
            !e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "T-MAG-OTHER")
        );
    }
}
