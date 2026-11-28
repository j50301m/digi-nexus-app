//! EX12-027 TeslaJellymon（テスラジェリーモン） — Digimon / Blue·Yellow / Lv.4 / DP 6000 / play 5 / Champion / Data /
//!   [Mollusk]/[DS].
//! Digivolve: Blue·Yellow Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Jellymon]/Lv.3 w/[DS] trait: Cost 2.
//! [Effect]
//!   [Main] [Once Per Turn] You may play or use 1 card with [Jellymon] in its text or the [DS]
//!     trait from your hand with the cost reduced by 2.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] ＜Draw 1＞. Then, if your hand has 7 or more cards, trash 1
//!     card in your hand.
//! [Security] (none)
//! Q&A:
//!   Q6754 — "[Jellymon] in its text" spans name / traits / effects / inherited / (Rule) /
//!     digivolve / DNA / DigiXros / burst / App-Fusion / Link / Assembly (the shared
//!     `has_jellymon_in_text`; a Jellymon-NAMED card qualifies too).
//!   Q6755 — two copies can't stack their [Main] discounts on one play/use (inherent: each
//!     activation plays/uses at most one card; effects never merge).
//!
//! - dual colour → TWO single-colour OR printed lines (§4-24). SDC "[Jellymon]/Lv.3 w/[DS] trait:
//!   Cost 2" = a bare-bracket name line (`name_exact`, §2-3-1-2) + a Lv.3 [DS] trait line.
//! - effect[0] `[Main]` `[Once Per Turn]` (`When::Main`, the ST23-04 idiom):
//!   `common::gated_play_or_use_discounted` (discount 2), candidates = hand cards passing
//!   `has_jellymon_in_text` OR the [DS] trait. Declined / no candidate ⇒ `Outcome::Nothing`, so
//!   the [Once Per Turn] is not spent.
//! - inherited `[When Attacking]` `[Once Per Turn]`: mandatory ＜Draw 1＞ as step 1; "if your hand
//!   has 7 or more cards" and the trash pick both read the hand that draw produced (the EX12-023
//!   sibling). §3-1-2-2-1: the deck top is not a candidate before it is drawn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_027::PLAY_USE_GATE;
use crate::decision::prompt::catalog::ex12_027::PLAY_USE_PICK;
use crate::decision::prompt::catalog::ex12_027::TRASH_PICK;

/// "1 card with [Jellymon] in its text or the [DS] trait" (Q6754).
fn jellymon_text_or_ds(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_027::TEXT_JELLYMON.matches(&d)
        || crate::card_query::catalog::ex12_027::TRAIT_EXACT_1.matches(&d)
}

/// `[Main]` `[Once Per Turn]`: the discounted play/use. Empty ops ⇒ `Nothing` (OPT not spent).
fn main_play_or_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        jellymon_text_or_ds,
        2,
        &PLAY_USE_GATE,
        &PLAY_USE_PICK,
    )?;
    if ops.is_empty() {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(ops))
    }
}

/// Inherited `[When Attacking]` `[Once Per Turn]`: ＜Draw 1＞ as step 1; then, if the hand that draw
/// produced has 7 or more cards, trash 1 card in it (mandatory).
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
    number: "EX12-027",
    name: "テスラジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Blue·Yellow Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Jellymon]/Lv.3 w/[DS] trait: Cost 2.
        DigivolveReq {
            name_exact: Some("ジェリーモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::DS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] You may play or use 1 card with [Jellymon] in its text or the [DS] trait from your hand with the cost reduced by 2.",
                "【メイン】[ターン1回]自分の手札から、「ジェリーモン」の記述があるか特徴「DS」を持つカード1枚を支払うコスト-2で登場/使用できる。",
                "【主要】［每回合1次］從我方手牌中，1張有記載「海蜇獸」或擁有「DS」特徵的卡片耗費消耗值-2即可登場/使用。",
                "【主要】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场/使用1张记述有“洁莉兽”或拥有“DS”特征的卡牌。",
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
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| main_play_or_use(ctx),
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

    // A [DS]-trait Digimon (play cost 5) — the [Main] discounted-play candidate.
    static DS5: CardDef = CardDef {
        number: "T-DS5",
        name: "Deepmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A Lv.5 host so the INHERITED box is live (TeslaJellymon buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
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
        assert_eq!(CARD.number, "EX12-027");
        assert_eq!(CARD.colors, &[Color::Blue, Color::Yellow]);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
        assert_eq!(CARD.digivolve.len(), 4, "2 standard + 2 SDC lines");
        assert_eq!(CARD.digivolve[2].name_exact, Some("ジェリーモン"));
        assert!((CARD.effects[0].uses_per_turn == 1) && (CARD.effects[1].uses_per_turn == 1));
    }

    // [Main][Once Per Turn]: plays a [DS] hand Digimon with the cost reduced by 2 (5 − 2 = 3 paid).
    #[test]
    fn main_plays_ds_card_discounted() {
        let reg = Registry::new(vec![&CARD, &DS5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-027"]));
        g.players[0].hand = vec!["T-DS5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DS5")),
            "the [DS] card was played"
        );
        assert_eq!(c.memory, 5 - 3, "paid 5 − 2 = 3");
    }

    // Inherited [When Attacking]: draw 1; the POST-draw hand (6 + 1 = 7) hits the threshold, so 1
    // card is trashed — hand ends at 6.
    #[test]
    fn inherited_draws_then_trashes_at_seven() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-027", "T-HOST"]));
        g.players[0].hand = vec!["T-FILL".into(); 6];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_trash_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TRASH_PICK) {
                saw_trash_pick = true;
            }
            r = match d.kind.selection_kind().clone() {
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

    // Below the threshold (2 + 1 = 3 < 7) the Then-half never runs: draw only, no trash pick.
    #[test]
    fn inherited_no_trash_below_seven() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-027", "T-HOST"]));
        g.players[0].hand = vec!["T-FILL".into(); 2];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_trash_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TRASH_PICK) {
                saw_trash_pick = true;
            }
            r = match d.kind.selection_kind().clone() {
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

    // §3-1-2-2-1 / §15-1-6 (A−): "if your hand has 7 or more cards" counts the hand ＜Draw 1＞
    // produced. Six in hand over a stocked deck: the condition is false until the draw lands, so the
    // continuation asks nothing.
    #[test]
    fn the_seven_card_test_reads_the_real_hand_not_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.players[0].hand = vec!["T-FILL".into(); 6];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX12-027".into()),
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
}
