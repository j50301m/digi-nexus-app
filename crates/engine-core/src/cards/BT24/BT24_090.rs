//! BT24-090 Abyss Sanctuary: Throne Room（アビス・サンクチュアリ 玉座の間） — Option / Blue·Yellow / play cost 3 / [Iliad]·[TS].
//! [Effect]
//!   While you have no face-up security cards, you can ignore this card's color requirements.
//!   {Security} [All Turns] All of your blue or yellow [TS] trait Digimon gain ＜Blocker＞. While
//!     you have [Neptunemon] or [Venusmon], all of your blue or yellow [TS] trait Digimon gain
//!     ＜Alliance＞.
//!   [Main] Add your bottom security card to the hand and place this card face up as the bottom
//!     security card. Then, you may play 1 blue or yellow [TS] trait Digimon card from your hand
//!     with the play cost reduced by 3.
//! [Security] [Security] You may play 1 level 4 or lower blue or yellow [TS] trait Digimon card
//!   from your hand or trash without paying the cost.
//! Q&A: Q5681 — a face-up security placement stays revealed; otherwise normal security rules.
//!   Q6720 — Neptunemon/Venusmon themselves gain nothing unless they match the blue/yellow-[TS]
//!     filter (filter-native).

use crate::card_query::catalog::bt24_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_090::PLAY_PICK;
use crate::decision::prompt::catalog::bt24_090::SEC_GATE;

/// "While you have no face-up security cards" (own stack only) — the colour waiver.
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// "all of your blue or yellow [TS] trait Digimon" — an EFFECTIVE-colour OR + a [TS] trait, since
/// Taught the `Scope` predicate to ask the recipient instance rather than its print
/// (Q6720: a card not matching this gains nothing, whatever its name).
fn blue_or_yellow_ts_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.has_color(Color::Blue) || d.has_color(Color::Yellow))
        && crate::card_query::catalog::bt24_090::TRAIT_EXACT_1.matches(&d)
}

/// "While you have [Neptunemon] or [Venusmon]" — a battle card named either (alias-aware).
fn has_neptunemon_or_venusmon(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
    })
}

/// The gated ＜Alliance＞ half of the `{Security}` box.
fn alliance_while_named_condition(pctx: &PersistentCtx) -> bool {
    has_neptunemon_or_venusmon(pctx)
}

/// The hand-play target: a blue/yellow [TS] Digimon card (any level — the [Main] play).
fn blue_or_yellow_ts_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Blue)
            || d.printed_colors().contains(&Color::Yellow))
        && crate::card_query::catalog::bt24_090::TRAIT_EXACT_1.matches(&d)
}

/// The `[Security]` play target: Lv≤4 blue/yellow [TS] Digimon.
fn blue_or_yellow_ts_le4(d: LiveCard<'_>) -> bool {
    blue_or_yellow_ts_card(d) && d.is_level_at_most(4)
}

/// `[Main]`: bottom security card to hand + this card face up as the bottom security card
/// (step 1); then an optional discounted play from the hand as it then stands (the continuation).
fn main_cycle(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // §1-3-2 do-what-you-can: an empty security stack skips the add, never the placement.
    if ctx.game.security_len(p) > 0 {
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![0],
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        play_discounted(ctx)
    }))
}

/// "Then, you may play 1 blue or yellow [TS] trait Digimon card from your hand with the play cost
/// reduced by 3." — the candidates are the hand as it stands at this step (§15-8-3-7): the bottom
/// security card step 1 added is simply in it.
fn play_discounted(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(blue_or_yellow_ts_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    Ok(
        match ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j).cloned())
        {
            Some((index, _)) => Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::PrintedCost { discount: 3 },
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[Security]`: optional gated free play of 1 Lv≤4 blue/yellow [TS] Digimon (hand or trash).
fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        blue_or_yellow_ts_le4,
        &SEC_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT24-090",
    name: "アビス・サンクチュアリ 玉座の間",
    card_type: CardType::Option,
    colors: &[Color::Blue, Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
    color_waiver: Some(no_faceup_security),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Add your bottom security card to the hand and place this card face up as the bottom security card. Then, you may play 1 blue or yellow [TS] trait Digimon card from your hand with the play cost reduced by 3.",
                "【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札から、特徴に「TS」を持つ青/黄のデジモンカード1枚を支払う登場コスト-3で登場できる。",
                "【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。之後，從我方手牌中，1張擁有「TS」特徵藍色/黃色的數碼寶貝卡耗費登場消耗值-3即可登場。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。此后，可以从我方的手牌中，以需支付的登场费用-3登场1张拥有“TS”特征的蓝色/黄色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 4 or lower blue or yellow [TS] trait Digimon card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「TS」を持つ青/黄のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「TS」特徵藍色/黃色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且等级不高于Lv.4的蓝色/黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_cycle(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    persistent: &[
        // {Security}: all your blue/yellow [TS] Digimon gain <Blocker>.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(blue_or_yellow_ts_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
        // {Security}: while you have [Neptunemon]/[Venusmon], they also gain <Alliance>.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(blue_or_yellow_ts_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: alliance_while_named_condition,
                grants: &[Modifier::Keyword(Property::Alliance)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TS: CardDef = CardDef {
        number: "T-BTS",
        name: "Bluetsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // Blue but NOT [TS] — never a recipient (Q6720 filter-native).
    static BLUE_PLAIN: CardDef = CardDef {
        number: "T-BPL",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static NEPTUNE: CardDef = CardDef {
        number: "T-NEP",
        name: "ネプトゥーンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::OLYMPOS_XII],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // {Security} while FACE UP: blue [TS] Digimon gains <Blocker>; <Alliance> only while a
    // [Neptunemon] is in play; a non-[TS] Digimon gains neither (Q6720).
    #[test]
    fn security_persistents_gate_on_faceup_and_names() {
        let reg = Registry::new(vec![&CARD, &BLUE_TS, &BLUE_PLAIN, &NEPTUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTS"]));
        g.players[0].battle.push(inst(2, &["T-BPL"]));
        g.players[0].security = vec![SecCard::up(("BT24-090".to_string()).into())];
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "blue [TS] gains ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "non-[TS] gains nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "no [Neptunemon]/[Venusmon] → no ＜Alliance＞"
        );
        g.players[0].battle.push(inst(3, &["T-NEP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "with [Neptunemon] in play the [TS] Digimon also gains ＜Alliance＞"
        );
        // Face DOWN → the zone persistent is dormant (§15-14-5).
        g.players[0].security = vec![SecCard::down(("BT24-090".to_string()).into())];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "face-down = dormant"
        );
    }

    // [Main]: bottom security → hand, self face-up to the security bottom, then the discounted
    // play — including the JUST-ADDED card as a candidate (played here: cost 4 - 3 = 1).
    #[test]
    fn main_cycles_bottom_security_and_plays_discounted() {
        let reg = Registry::new(vec![&CARD, &BLUE_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTS"])); // blue §4-22 field card
        g.players[0].hand = vec!["BT24-090".into()];
        // Security bottom (index 0) = the blue [TS] Digimon; top = a filler.
        g.players[0].security = vec![
            SecCard::down(("T-BTS".to_string()).into()),
            SecCard::down(("T-FILL".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(e.game().players[0].security[0].card, CARD.number);
                    assert!(e.game().players[0].security[0].faceup);
                    assert!(crate::has_keyword(e.game(), &reg, 1, Property::Blocker));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-BTS".to_string()],
                        "the added card is the candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The security stack: the filler stayed, this card sits face up at the BOTTOM (index 0).
        assert_eq!(c.players[0].security.len(), 2);
        assert_eq!(
            c.players[0].security[0].card, "BT24-090",
            "this card is the bottom"
        );
        assert!(c.players[0].security[0].faceup, "placed face up (Q5681)");
        assert_eq!(
            c.players[0].security[1].card, "T-FILL",
            "the old top stayed on top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BTS")),
            "the added blue [TS] Digimon was then played"
        );
        // Memory: 5 − 3 (the Option's use cost) − 1 (play cost 4 − 3) = 1.
        assert_eq!(c.memory, 1, "use cost 3 + discounted play cost 1 paid");
    }

    // The play half reads the hand AFTER step 1 — the just-added bottom security card
    // sits at its real hand index (behind the card that was already there), the pick offers it,
    // and the play op takes exactly that card (the other hand card stays).
    #[test]
    fn play_half_reads_the_hand_after_the_add() {
        let reg = Registry::new(vec![&CARD, &BLUE_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FILL"]));
        g.players[0].hand = vec!["BT24-090".into(), "T-FILL".into()]; // a non-[TS] stays behind
        g.players[0].security = vec![
            SecCard::down(("T-BTS".to_string()).into()),
            SecCard::down(("T-FILL".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut offered = None;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = Some(options.clone());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            Some(vec!["T-BTS".to_string()]),
            "the added card, read from the post-add hand, is the one candidate"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BTS")),
            "the added blue [TS] Digimon was played from its real hand index"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "the non-[TS] hand card was left alone"
        );
        assert_eq!(c.memory, 1, "use cost 3 + discounted play cost 1 paid");
    }

    // [Security]: the revealed card's box plays a Lv≤4 blue/yellow [TS] Digimon from the trash
    // for free (the Lv≥5 filter is the CardDef predicate — only the Lv.4 offered).
    #[test]
    fn security_box_plays_le4_ts_free() {
        let reg = Registry::new(vec![&CARD, &BLUE_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].trash = vec!["T-BTS".into()];
        g.players[1].security = vec![SecCard::down(("BT24-090".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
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
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BTS")),
            "the defender played the Lv≤4 [TS] Digimon from the trash for free"
        );
    }
}
