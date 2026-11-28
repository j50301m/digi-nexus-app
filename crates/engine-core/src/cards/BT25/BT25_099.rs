//! BT25-099 Gear Forest Village（ギア・フォレスト 森の集落） — Option / Green·Black / play cost 3 / [Iliad]·[TS] / U.
//! [Effect]
//!   While you have no face-up security cards, you can ignore this card's color requirements.
//!   {Security} [Your Turn] All of your green or black [TS] trait Digimon gain ＜Alliance＞. While
//!     you have [Bacchusmon] or [Ceresmon], they also gain ＜Piercing＞.
//!   [Main] Add your bottom security card to the hand and place this card face up as the bottom
//!     security card. Then, you may play 1 green or black [TS] trait Digimon card from your hand
//!     with the cost reduced by 3.
//! [Security] [Security] You may play 1 level 4 or lower green or black [TS] trait Digimon card
//!   from your hand or trash without paying the cost.
//! (ja) 自分の表向きのセキュリティがない間、このカードは色条件を無視できる。{セキュリティ}
//!   【自分のターン】特徴「TS」を持つ緑/黒の自分のデジモン全ては≪連携≫を得る。自分の
//!   「バッカスモン」/「ケレスモン」がいる間、加えて≪貫通≫を得る。【メイン】自分のセキュリティを
//!   下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札から、
//!   特徴「TS」を持つ緑/黒のデジモンカード1枚を支払うコスト-3で登場できる。
//!   【セキュリティ】自分の手札/トラッシュから、特徴「TS」を持つ緑/黒のLv.4以下のデジモンカード
//!   1枚をコストを支払わず登場できる。
//!
//! Q&A references: Q6465, Q6466, Q6467, Q6470, Q5681.

use crate::card_query::catalog::bt25_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_099::PLAY_PICK;
use crate::decision::prompt::catalog::bt25_099::SEC_GATE;

/// "While you have no face-up security cards" (own stack only) — the colour waiver (Q6465).
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// "all of your green or black [TS] trait Digimon" — an EFFECTIVE-colour OR + a [TS] trait, since
/// Taught the `Scope` predicate to ask the recipient instance rather than its print.
fn green_or_black_ts_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.has_color(Color::Green) || d.has_color(Color::Black))
        && crate::card_query::catalog::bt25_099::TRAIT_EXACT_1.matches(&d)
}

/// "While you have [Bacchusmon] or [Ceresmon]" — a battle card named either (alias-aware).
fn has_bacchusmon_or_ceresmon(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
    })
}

/// The gated ＜Piercing＞ half of the `{Security}` box.
fn piercing_while_named_condition(pctx: &PersistentCtx) -> bool {
    has_bacchusmon_or_ceresmon(pctx)
}

/// The hand-play target: a green/black [TS] Digimon card (any level — the [Main] play).
fn green_or_black_ts_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Green)
            || d.printed_colors().contains(&Color::Black))
        && crate::card_query::catalog::bt25_099::TRAIT_EXACT_1.matches(&d)
}

/// The `[Security]` play target: Lv≤4 green/black [TS] Digimon.
fn green_or_black_ts_le4(d: LiveCard<'_>) -> bool {
    green_or_black_ts_card(d) && d.is_level_at_most(4)
}

/// `[Main]`: bottom security card to hand + this card face up as the bottom security card;
/// then an optional discounted hand play.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // §1-3-2 do-what-you-can (Q6466): an empty security stack skips the add, never the placement.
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

/// "Then, you may play 1 green or black [TS] trait Digimon card from your hand with the cost reduced
/// by 3." — the candidates are the hand as it stands at this step (§15-8-3-7): the bottom security
/// card step 1 added is simply in it, at its real index.
fn play_discounted(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(green_or_black_ts_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .for_play(
            p,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::PrintedCost { discount: 3 },
        player: p,
        zone: Zone::Hand,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// `[Security]`: optional gated free play of 1 Lv≤4 green/black [TS] Digimon (hand or trash).
fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        green_or_black_ts_le4,
        &SEC_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-099",
    name: "ギア・フォレスト 森の集落",
    card_type: CardType::Option,
    colors: &[Color::Green, Color::Black],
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
                "[Main] Add your bottom security card to the hand and place this card face up as the bottom security card. Then, you may play 1 green or black [TS] trait Digimon card from your hand with the cost reduced by 3.",
                "【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札から、特徴「TS」を持つ緑/黒のデジモンカード1枚を支払うコスト-3で登場できる。",
                "【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。之後，從我方手牌中，1張擁有「TS」特徵綠色/黑色的數碼寶貝卡耗費消耗值-3即可登場。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。此后，可以从我方的手牌中，以需支付的费用-3登场1张拥有“TS”特征的绿色/黑色数码宝贝卡牌。",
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
                "[Security] You may play 1 level 4 or lower green or black [TS] trait Digimon card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「TS」を持つ緑/黒のLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「TS」特徵綠色/黑色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且等级不高于Lv.4的绿色/黑色数码宝贝卡牌。",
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
        // {Security}[Your Turn]: all your green/black [TS] Digimon gain <Alliance>.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(green_or_black_ts_digimon),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Alliance)],
            },
        },
        // {Security}[Your Turn]: while you have [Bacchusmon]/[Ceresmon], they also gain <Piercing>.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(green_or_black_ts_digimon),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: piercing_while_named_condition,
                grants: &[Modifier::Keyword(Property::Piercing)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_TS: CardDef = CardDef {
        number: "T-GTS",
        name: "Greentsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static BACCHUS: CardDef = CardDef {
        number: "T-BAC",
        name: "バッカスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Security} while FACE UP: [Your Turn]-scoped — the green [TS] Digimon gains <Alliance> on
    // the controller's turn only; <Piercing> additionally needs a [Bacchusmon]/[Ceresmon].
    #[test]
    fn security_persistents_gate_on_turn_faceup_and_names() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &BACCHUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GTS"]));
        g.players[0].security = vec![SecCard::up(("BT25-099".to_string()).into())];
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "your turn + face up → the green [TS] Digimon gains ＜Alliance＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "no [Bacchusmon]/[Ceresmon] → no ＜Piercing＞"
        );
        g.players[0].battle.push(inst(2, &["T-BAC"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "with [Bacchusmon] in play the [TS] Digimon also gains ＜Piercing＞"
        );
        // [Your Turn]: dormant on the opponent's turn.
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "[Your Turn] → dormant on the opponent's turn"
        );
        // Face DOWN → the zone persistent is dormant (§15-14-5).
        g.turn = 0;
        g.players[0].security = vec![SecCard::down(("BT25-099".to_string()).into())];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "face-down = dormant"
        );
    }

    // [Main]: bottom security → hand, self face-up to the security bottom, then the discounted
    // play — including the JUST-ADDED card as a candidate (played here: cost 4 − 3 = 1).
    #[test]
    fn main_cycles_bottom_security_and_plays_discounted() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // green §4-22 field card
        g.players[0].hand = vec!["BT25-099".into()];
        g.players[0].security = vec![
            SecCard::down(("T-GTS".to_string()).into()),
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-GTS".to_string()],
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
        assert_eq!(c.players[0].security.len(), 2);
        assert_eq!(
            c.players[0].security[0].card, "BT25-099",
            "this card is the bottom"
        );
        assert!(c.players[0].security[0].faceup, "placed face up (Q6467)");
        assert_eq!(
            c.players[0].security[1].card, "T-FILL",
            "the old top stayed on top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GTS")),
            "the added green [TS] Digimon was then played"
        );
        // Memory: 5 − 3 (the Option's use cost) − 1 (play cost 4 − 3) = 1.
        assert_eq!(c.memory, 1, "use cost 3 + discounted play cost 1 paid");
    }

    // [Security]: the revealed card's box plays a Lv≤4 green/black [TS] Digimon from the trash
    // for free.
    #[test]
    fn security_box_plays_le4_ts_free() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].trash = vec!["T-GTS".into()];
        g.players[1].security = vec![SecCard::down(("BT25-099".to_string()).into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GTS")),
            "the defender played the Lv≤4 [TS] Digimon from the trash for free"
        );
    }
}
