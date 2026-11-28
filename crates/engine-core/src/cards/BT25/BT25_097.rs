//! BT25-097 Guardian Palace（ガーディアン・パレス） — Option / Yellow·Purple / play cost 3 / [Iliad]·[TS].
//! [Effect]
//!   While you have no face-up security cards, you can ignore this card's color requirements.
//!   {Security} [All Turns] All of your yellow or purple [TS] trait Digimon gain ＜Alliance＞.
//!     While you have a Digimon with [Junomon] in its name, they also gain ＜Scapegoat＞.
//!   [Main] Add your bottom security card to the hand and place this card face up as the bottom
//!     security card. Then, you may play 1 yellow or purple [TS] trait Digimon card from your hand
//!     with the cost reduced by 3.
//! [Security] [Security] You may play 1 level 4 or lower yellow or purple [TS] trait Digimon card
//!   from your hand or trash without paying the cost.
//! ja: 自分の表向きのセキュリティがない間、このカードは色条件を無視できる。{セキュリティ}
//!   【お互いのターン】特徴「TS」を持つ黄/紫の自分のデジモン全ては≪連携≫を得る。名称に「ユノモン」
//!   を含む自分のデジモンがいる間、加えて≪スケープゴート≫を得る。【メイン】自分のセキュリティを
//!   下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札から、
//!   特徴「TS」を持つ黄/紫のデジモンカード1枚を支払うコスト-3で登場できる。
//!   【セキュリティ】自分の手札/トラッシュから、特徴「TS」を持つ黄/紫のLv.4以下のデジモンカード
//!   1枚をコストを支払わず登場できる。
//!
//! Q&A references: Q6457, Q6458, Q6459, Q6462, Q6463.

use crate::card_query::catalog::bt25_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_097::PLAY_PICK;
use crate::decision::prompt::catalog::bt25_097::SEC_GATE;

/// "While you have no face-up security cards" (own stack only; Q6457 empty qualifies).
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// "all of your yellow or purple [TS] trait Digimon" — an EFFECTIVE-colour OR + a [TS] trait,
///  taught the `Scope` predicate to ask the recipient instance rather than its print
/// (filter-native).
fn yellow_or_purple_ts_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.has_color(Color::Yellow) || d.has_color(Color::Purple))
        && crate::card_query::catalog::bt25_097::TRAIT_EXACT_1.matches(&d)
}

/// "While you have a Digimon with [Junomon] in its name" — a battle-area DIGIMON whose top name
/// CONTAINS "Junomon" (unlike the sibling Areas' bare-name gates).
fn has_junomon_named_digimon(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.matches_name(&query::PRINTED_1))
    })
}

/// The gated ＜Scapegoat＞ half of the `{Security}` box.
fn scapegoat_while_junomon_condition(pctx: &PersistentCtx) -> bool {
    has_junomon_named_digimon(pctx)
}

/// The hand-play target: a yellow/purple [TS] Digimon card (any level — the [Main] play).
fn yellow_or_purple_ts_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Yellow)
            || d.printed_colors().contains(&Color::Purple))
        && crate::card_query::catalog::bt25_097::TRAIT_EXACT_1.matches(&d)
}

/// The `[Security]` play target: Lv≤4 yellow/purple [TS] Digimon.
fn yellow_or_purple_ts_le4(d: LiveCard<'_>) -> bool {
    yellow_or_purple_ts_card(d) && d.is_level_at_most(4)
}

/// `[Main]`: bottom security card to hand + this card face up as the bottom security card
/// (step 1); then an optional discounted hand play read on the post-add hand (the continuation).
fn main_cycle(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // Q6458/§1-3-2 do-what-you-can: an empty security stack skips the add, never the placement.
    if ctx.game.security_len(p) > 0 {
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![0],
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        play_discounted_from_hand(ctx)
    }))
}

/// "Then, you may play 1 yellow or purple [TS] trait Digimon card from your hand with the cost
/// reduced by 3." — the hand as it stands when this step resolves (the just-added bottom
/// security card is in it, at its real index).
fn play_discounted_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_or_purple_ts_card))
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

/// `[Security]`: optional gated free play of 1 Lv≤4 yellow/purple [TS] Digimon (hand or trash).
fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        yellow_or_purple_ts_le4,
        &SEC_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-097",
    name: "ガーディアン・パレス",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Purple],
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
                "[Main] Add your bottom security card to the hand and place this card face up as the bottom security card. Then, you may play 1 yellow or purple [TS] trait Digimon card from your hand with the cost reduced by 3.",
                "【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札から、特徴「TS」を持つ黄/紫のデジモンカード1枚を支払うコスト-3で登場できる。",
                "【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。之後，從我方手牌中，1張擁有「TS」特徵黃色/紫色的數碼寶貝卡耗費消耗值-3即可登場。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。此后，可以从我方的手牌中，以需支付的费用-3登场1张拥有“TS”特征的黄色/紫色数码宝贝卡牌。",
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
                "[Security] You may play 1 level 4 or lower yellow or purple [TS] trait Digimon card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「TS」を持つ黄/紫のLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「TS」特徵黃色/紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且等级不高于Lv.4的黄色/紫色数码宝贝卡牌。",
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
        // {Security} [All Turns]: all your yellow/purple [TS] Digimon gain <Alliance>.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(yellow_or_purple_ts_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Alliance)],
            },
        },
        // {Security} [All Turns]: while you have a [Junomon]-named Digimon, they also gain
        // <Scapegoat>.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(yellow_or_purple_ts_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: scapegoat_while_junomon_condition,
                grants: &[Modifier::Keyword(Property::Scapegoat)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL_TS: CardDef = CardDef {
        number: "T-YTS",
        name: "Yellowtsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // Yellow but NOT [TS] — never a recipient (filter-native).
    static YEL_PLAIN: CardDef = CardDef {
        number: "T-YPL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // "with [Junomon] in its NAME" — a name-contains match, not a bare name.
    static JUNO_X: CardDef = CardDef {
        number: "T-JUNOX",
        name: "ユノモン：ヒステリックモード",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Security} while FACE UP: yellow [TS] Digimon gains <Alliance> ([All Turns] — both turns);
    // <Scapegoat> only while a Digimon with "Junomon" IN ITS NAME is in play.
    #[test]
    fn security_persistents_gate_on_faceup_and_junomon_name_contains() {
        let reg = Registry::new(vec![&CARD, &YEL_TS, &YEL_PLAIN, &JUNO_X]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-YTS"]));
        g.players[0].battle.push(inst(2, &["T-YPL"]));
        g.players[0].security = vec![SecCard::up(("BT25-097".to_string()).into())];
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "yellow [TS] gains ＜Alliance＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "non-[TS] gains nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "no [Junomon]-named Digimon → no ＜Scapegoat＞"
        );
        // "Junomon: Hysteric Mode" CONTAINS "Junomon" — the name-contains gate opens.
        g.players[0].battle.push(inst(3, &["T-JUNOX"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Scapegoat,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "a Digimon with [Junomon] in its name → the [TS] Digimon also gains ＜Scapegoat＞"
        );
        // [All Turns]: still live on the opponent's turn.
        g.turn = 1;
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "[All Turns] — live on the opponent's turn too"
        );
        g.turn = 0;
        // Face DOWN → the zone persistent is dormant (§15-14-5).
        g.players[0].security = vec![SecCard::down(("BT25-097".to_string()).into())];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "face-down = dormant"
        );
    }

    // [Main]: bottom security → hand, self face-up to the security bottom, then the discounted
    // play — including the JUST-ADDED card as a candidate (played here: cost 4 - 3 = 1).
    #[test]
    fn main_cycles_bottom_security_and_plays_discounted() {
        let reg = Registry::new(vec![&CARD, &YEL_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // yellow §4-22 field card
        g.players[0].hand = vec!["BT25-097".into()];
        // Security bottom (index 0) = the yellow [TS] Digimon; top = a filler.
        g.players[0].security = vec![
            SecCard::down(("T-YTS".to_string()).into()),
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
                        vec!["T-YTS".to_string()],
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
            c.players[0].security[0].card, "BT25-097",
            "this card is the bottom"
        );
        assert!(c.players[0].security[0].faceup, "placed face up (Q6459)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YTS")),
            "the added yellow [TS] Digimon was then played"
        );
        // Memory: 5 − 3 (the Option's use cost) − 1 (play cost 4 − 3) = 1.
        assert_eq!(c.memory, 1, "use cost 3 + discounted play cost 1 paid");
    }

    // The play half reads the hand AFTER the add, not a pre-op prediction of it. Pure:
    // step 1 on the pre-op board is the add + the placement marker; the continuation over the
    // UNTOUCHED board (the security card never reached the hand) finds no candidate and asks
    // nothing; over a board where the add happened it offers the card at its real hand index.
    #[test]
    fn play_half_reads_the_hand_after_the_add() {
        let reg = Registry::new(vec![&CARD, &YEL_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        // §9-1-4: the used Option has already left the hand when its [Main] runs.
        g.players[0].security = vec![
            SecCard::down(("T-YTS".to_string()).into()),
            SecCard::down(("T-FILL".to_string()).into()),
        ];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT25-097".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = main_cycle(&ctx).expect("no pause")
        else {
            panic!("expected a two-step effect");
        };
        assert!(
            matches!(
                ops.as_slice(),
                [
                    crate::OpData::MoveToHand {
                        player: 0,
                        zone: CardZone::Security,
                        ..
                    },
                    crate::OpData::PlaceThisCardFaceUpOnSecurityBottom
                ]
            ),
            "step 1 = the add + the placement marker, got {ops:?}"
        );
        // (a) the untouched board: the [TS] card is still in security, the hand is empty ⇒ no
        // candidate ⇒ no gate, no pick, nothing.
        let took = crate::AppliedData::test_from_reports(vec![
            crate::OpReportData::Took,
            crate::OpReportData::Took,
        ]);
        assert!(
            matches!(
                then(&ctx, &took).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no [TS] card in the hand ⇒ the play half has nothing to offer"
        );
        // (b) the add happened: the card sits at the end of the hand ⇒ offered and played from
        // its REAL index (0 here).
        let mut g2 = g.clone();
        let added = g2.players[0].security.remove(0);
        g2.players[0].hand.push(added.card);
        let ctx2 = Ctx::test_new(
            &g2,
            &reg,
            None,
            Some("BT25-097".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { then, .. } = main_cycle(&ctx2).expect("no pause")
        else {
            panic!("expected a two-step effect");
        };
        match then(&ctx2, &took).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(
                    ops.as_slice(),
                    [crate::OpData::PlayCardFromZone {
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::PrintedCost { discount: 3 },
                        ..
                    }]
                ),
                "the added card is played from its real hand index, got {ops:?}"
            ),
            other => panic!("expected the discounted play, got {other:?}"),
        }
    }

    // [Security]: the revealed card's box plays a Lv≤4 yellow/purple [TS] Digimon from the trash
    // for free.
    #[test]
    fn security_box_plays_le4_ts_free() {
        let reg = Registry::new(vec![&CARD, &YEL_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].trash = vec!["T-YTS".into()];
        g.players[1].security = vec![SecCard::down(("BT25-097".to_string()).into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YTS")),
            "the defender played the Lv≤4 [TS] Digimon from the trash for free"
        );
    }
}
