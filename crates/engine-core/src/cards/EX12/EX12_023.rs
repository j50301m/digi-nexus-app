//! EX12-023 Jellymon（ジェリーモン） — Digimon / Blue·Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Mollusk]/[DS].
//! Digivolve (standard): Blue·Yellow Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Puyoyomon]/Lv.2 w/[DS] trait: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Jellymon] in its text and
//!   1 card with the [DS] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] ＜Draw 1＞. Then, if your hand has 7 or more cards, trash 1
//!   card in your hand.
//! [Security] (none)
//!
//! References: Q6752, §2-3-1-2, §3-1-2-2-1.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_023::GROUP_JELLYMON_TEXT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_023::GROUP_DS_TRAIT;

use crate::decision::prompt::catalog::ex12_023::REVEAL_ADD;
use crate::decision::prompt::catalog::ex12_023::TRASH_PICK;

/// A card with the [DS] trait.
fn ds_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_023::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`: reveal 3, add up to 1 [Jellymon]-in-text + 1 [DS]-trait card, rest to the bottom.
fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group = |accept: fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                let n = eligible.len().min(1) as u8; // forced "add 1" per criterion, up to availability
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // Keep shared candidates so distinct cards can fill both roles.
            let a = group(
                |candidate| crate::card_query::catalog::ex12_023::TEXT_JELLYMON.matches(candidate),
                &GROUP_JELLYMON_TEXT,
            );
            let b = group(ds_trait, &GROUP_DS_TRAIT);

            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, vec![a, b], &REVEAL_ADD)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[When Attacking][Once Per Turn]`: ＜Draw 1＞ as step 1; then, if the hand that draw
/// produced has 7 or more cards, trash 1 card in it (mandatory) — the EX12-027 sibling idiom.
fn inherited_draw_then_trash(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            // "if your hand has 7 or more cards" reads the hand the draw produced.
            if ctx.game.hand_len(ctx.controller) < 7 {
                return Ok(Outcome::Nothing);
            }
            let pick = ctx
                .pick_from_cards_prompt(hand, 1, 1, &TRASH_PICK)?
                .first()
                .copied()
                .unwrap_or(0);
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: vec![pick],
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-023",
    name: "ジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::DS],
    digivolve: &[
        // §4-24: the printed Blue·Yellow Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // SDC: [Puyoyomon] (bare-bracket exact name) / Lv.2 w/[DS] trait: Cost 0.
        DigivolveReq {
            name_exact: Some("プヨヨモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Jellymon] in its text and 1 card with the [DS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ジェリーモン」の記述があるカード1枚と特徴「DS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「海蜇獸」的卡片和1張擁有「DS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“洁莉兽”的卡牌和1张拥有“DS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞. Then, if your hand has 7 or more cards, trash 1 card in your hand.",
                "【アタック時】[ターン1回]≪1ドロー≫。その後、自分の手札が7枚以上なら、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》。之後，若我方手牌在7張卡片以上，廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》。此后，若我方持有7张或更多的手牌，则丢弃我方的1张手牌。",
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
                run: |ctx| on_play_reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_draw_then_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Jellymon]-in-text card that is NOT [DS] (name-contains member).
    static JTXT: CardDef = CardDef {
        number: "T-JTXT",
        name: "Mockジェリーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [DS]-trait card without [Jellymon] in its text.
    static DS: CardDef = CardDef {
        number: "T-DS23",
        name: "Deepmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // BOTH criteria (a [DS] card named Jellymon…) — the overlap-dedupe case.
    static BOTH: CardDef = CardDef {
        number: "T-BOTH23",
        name: "Overジェリーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN23",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 host so the INHERITED box is live (Jellymon buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST23",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC23",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-023");
        assert_eq!(CARD.colors, &[Color::Blue, Color::Yellow]);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "2 standard cost-1 + 2 SDC cost-0 lines"
        );
        assert_eq!(CARD.digivolve[2].name_exact, Some("プヨヨモン"));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["DS"] && r.level == Some(2) && r.cost == 0)
        );
    }

    // [On Play]: reveals a text-member, a [DS]-only, and a vanilla → force-adds the first two.
    #[test]
    fn on_play_adds_jellymon_text_and_ds() {
        let reg = Registry::new(vec![&CARD, &JTXT, &DS, &VANILLA]);
        let mut g = base();
        // Deck top→down: JTXT (offset 0), DS (offset 1), vanilla (offset 2).
        g.players[0].deck = vec!["T-VAN23".into(), "T-DS23".into(), "T-JTXT".into()];
        let answers = [Answer::Indices(vec![0, 1])];
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand.len() == 2 && hand.contains(&top[0]) && hand.contains(&top[1]),
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // A single revealed card matching BOTH groups is added ONCE (dropped from group A).
    #[test]
    fn on_play_overlap_card_added_once() {
        let reg = Registry::new(vec![&CARD, &BOTH, &VANILLA]);
        let mut g = base();
        g.players[0].deck = vec!["T-VAN23".into(), "T-VAN23".into(), "T-BOTH23".into()];
        let answers = [Answer::Indices(vec![0])];
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand.len() == 1 && hand.contains(&top[0]),
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Inherited: draw 1; the POST-draw hand (6 + 1 = 7) hits the threshold → trash 1 (hand ends 6).
    #[test]
    fn inherited_draws_then_trashes_at_seven() {
        let reg = Registry::new(vec![&CARD, &HOST, &VANILLA, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-023", "T-HOST23"]));
        g.players[0].hand = vec!["T-VAN23".into(); 6];
        g.players[0].deck = vec!["T-VAN23".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC23".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_trash_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TRASH_PICK) {
                saw_trash_pick = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_trash_pick, "the 7-card threshold forced the trash pick");
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 6, "6 + 1 drawn − 1 trashed");
        assert_eq!(c.players[0].deck.len(), 2, "1 card drawn");
    }

    // Below the threshold (2 + 1 = 3 < 7): draw only, no trash pick.
    #[test]
    fn inherited_no_trash_below_seven() {
        let reg = Registry::new(vec![&CARD, &HOST, &VANILLA, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-023", "T-HOST23"]));
        g.players[0].hand = vec!["T-VAN23".into(); 2];
        g.players[0].deck = vec!["T-VAN23".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC23".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_trash_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TRASH_PICK) {
                saw_trash_pick = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_trash_pick, "no trash below the 7-card threshold");
        assert_eq!(
            e.committed().players[0].hand.len(),
            3,
            "drew 1, trashed none"
        );
    }

    // Box coverage: [On Play] (effect[0]), driven end-to-end through the engine — the
    // pure-`Ctx::new` tests above leave no trace evidence.
    #[test]
    fn on_play_engine_driven_adds_jellymon_text_and_ds() {
        let reg = Registry::new(vec![&CARD, &JTXT, &DS, &VANILLA]);
        let mut g = base();
        // Deck bottom→top: vanilla, DS, JTXT — reveal offsets: 0 = JTXT, 1 = DS, 2 = vanilla.
        g.players[0].deck = vec!["T-VAN23".into(), "T-DS23".into(), "T-JTXT".into()];
        g.players[0].hand = vec!["EX12-023".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0, 1])); // JTXT (group A) + DS (group B)
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-JTXT"),
            "the [Jellymon]-text card added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DS23"),
            "the [DS] card added"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN23".to_string()],
            "the rest went to the bottom"
        );
    }

    // §3-1-2-2-1 / §15-1-6 (A−): "if your hand has 7 or more cards" counts the hand ＜Draw 1＞
    // produced. Six in hand over a stocked deck: the condition is false until the draw lands, so the
    // continuation asks nothing.
    #[test]
    fn the_seven_card_test_reads_the_real_hand_not_the_deck() {
        let reg = Registry::new(vec![&CARD, &VANILLA]);
        let mut g = Game::new();
        g.players[0].hand = vec!["T-VAN23".into(); 6];
        g.players[0].deck = vec!["T-VAN23".into(); 3];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX12-023".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            inherited_draw_then_trash(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-test shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "6 cards in hand is not 7 — the card the draw will take is not counted early"
        );
    }

    #[test]
    fn reveal_keeps_all_available_overlapping_roles() {
        for seat in [0, 1] {
            let filler = &crate::cards::card_bt1_010::CARD;
            let matched = &CARD;
            let reg = Registry::new(vec![&CARD, filler]);
            for count in [0usize, 1, 2] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 10;
                g.next_iid = 100;
                g.players[0].hand = vec![CARD.number.into()];
                g.players[0].deck = vec![filler.number.into(); 3 - count];
                g.players[0]
                    .deck
                    .extend(std::iter::repeat_n(matched.number.into(), count));
                let script = if count == 0 {
                    vec![]
                } else {
                    vec![Answer::Indices((0..count).collect())]
                };
                let mut e =
                    Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
                crate::cards::common::act_scripted_with_placement_order(
                    &mut e,
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    },
                    &script,
                );
                assert_eq!(e.committed().players[seat].hand.len(), count);
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .all(|card| card.number() == matched.number)
                );
                assert_eq!(e.committed().players[seat].deck.len(), 3 - count);
            }
        }
    }
}
