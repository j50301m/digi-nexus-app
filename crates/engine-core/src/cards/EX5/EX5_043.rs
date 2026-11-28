//! EX5-043 Leopardmon (X Antibody)（ドゥフトモンX抗体） — Digimon / Green / Lv.6 / DP 12000 / play 13 / Mega / Data /
//!   [Holy Warrior]·[Royal Knight]·[X-Antibody].
//! Digivolve: Green Lv.5: Cost 4 (single-colour line).
//!   [Special Digivolution Condition] [Digivolve] Lv.6 w/[Leopardmon] in name w/o [X Antibody] trait:
//!     Cost 1.
//! [Effect]
//!   [When Digivolving][Main][Once Per Turn] You may play 1 green Digimon card from your hand with
//!     the play cost reduced by 4. If a card with [Leopardmon] in its name or [X Antibody] is in this
//!     Digimon's digivolution cards, further reduce it by 3.
//!   [Your Turn][Once Per Turn] When one of your Digimon is played, you may return 1 of your
//!     opponent's 5000 DP or lower Digimon to the hand. For each of your other Digimon, add 3000 to
//!     the maximum DP this effect can choose.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3621/Q3622 — the "further reduce by 3" is applied at most ONCE (a single -3 no matter how
//!   many [Leopardmon]/[X Antibody] cards sit in the digivolution cards); modeled as a boolean → the
//!   discount is 4 or 7, never more.
//!
//! References: Q1827, §2-3-1-2, §2-3-1-3.

use crate::card_query::catalog::ex5_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_043::PLAY_GATE;
use crate::decision::prompt::catalog::ex5_043::PLAY_PICK;
use crate::decision::prompt::catalog::ex5_043::RETURN_GATE;
use crate::decision::prompt::catalog::ex5_043::RETURN_PICK;

/// "a green Digimon card".
fn green_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Green)
}

/// Whether a card with [Leopardmon] IN ITS NAME, or a card NAMED [X Antibody], is among `me`'s
/// digivolution cards (the under-cards, below the active top).
///
/// The two brackets read DIFFERENTLY and the printed text says which is which: "If a card with
/// [Leopardmon] IN ITS NAME or [X Antibody] is in this Digimon's digivolution cards" — the first is
/// §2-3-1-3 substring (`name_contains`), the second is a BARE bracket, i.e. a §2-3-1-2 exact NAME
/// reference (`name_in_under_cards` → `name_is`, alias-aware). Per Q1827 a card merely carrying the
/// [X-Antibody] TRAIT does NOT satisfy the bare bracket.
fn leopardmon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    if name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex5_043::NAME_EXACT_1,
    ) {
        return true;
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_CONTAINS_LEOPARDMON.matches(&d))
}

/// `[When Digivolving][Main][Once Per Turn]` shared body: you may play 1 green Digimon from hand with
/// the play cost reduced by 4 (or 7 if [Leopardmon]/[X Antibody] is in the digivolution cards).
fn play_green_reduced(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(green_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect::<Vec<_>>();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // Q3621/Q3622: the -3 is applied at most once (boolean) → total discount 4 or 7.
        let discount = if leopardmon_or_xab_in_digivolution(ctx, me) {
            7
        } else {
            4
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index,
            // "with the play cost reduced by 4" — the remainder is still paid
            payment: Payment::PrintedCost { discount },
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][Once Per Turn]` (`When::WhenPlayed`): when the controller plays a Digimon on their
/// turn, optionally return 1 opponent Digimon with EFFECTIVE DP ≤ (5000 + 3000 × other-own-Digimon).
fn your_turn_return_opp(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR Digimon"
        }
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // "For each of your OTHER Digimon, add 3000" — your battle-area Digimon except this Leopardmon.
    let others = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| Some(i) != ctx.self_iid.clone().as_ref())
        .count() as i32;
    let cap = 5000 + 3000 * others;
    let candidates: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|i| ctx.dp(i) <= cap)
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &RETURN_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Special-line pred: "Lv.6 w/[Leopardmon] in name w/o [X Antibody] trait" — the level + negative-trait
/// half (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv6_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(6) && !crate::card_query::catalog::ex5_043::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX5-043",
    name: "ドゥフトモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Printed "Green Lv.5 cost 4" (single-colour line).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] Lv.6 w/[Leopardmon] in name w/o [X Antibody] trait: Cost 1.
    // The negative-trait exclusion rides `ConditionalDigivolveFrom.from_pred` (the BT23-070 / EX5-061
    // idiom) — a plain `DigivolveReq { name: "ドゥフトモン" }` would wrongly accept THIS card as a
    // source (it is a Lv.6 [Leopardmon] WITH the [X-Antibody] trait), letting a field copy digivolve
    // for cost 1 in violation of "w/o [X Antibody] trait".
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ドゥフトモン"),
        from_pred: Some(lv6_without_x_antibody),
        cost: 1,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][Main][Once Per Turn]",
                "【進化時】【メイン】［ターンに1回］",
                "【進化時】【主要】［每回合1次］",
                "【进化时】【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][Main][Once Per Turn] You may play 1 green Digimon card from your hand with the play cost reduced by 4. If a card with [Leopardmon] in its name or [X Antibody] is in this Digimon's digivolution cards, further reduce it by 3.",
                "【進化時】【メイン】［ターンに1回］自分の手札から、緑のデジモンカード1枚を支払う登場コスト-4で登場できる。このデジモンの進化元に名称に「ドゥフトモン」を含むカードか「X抗体」があるなら、このコスト軽減効果の数値-3。",
                "【進化時】【主要】［每回合1次］從我方手牌中，1張綠色的數碼寶貝卡耗費登場消耗值-4即可登場。若此數碼寶貝的進化元有名稱包含「芳香獸」的卡片或有「X抗體」，此消耗值減輕效果的數值-3。",
                "【进化时】【主要】[每回合1次]可以从我方的手牌中，以需支付的登场费用-4登场1张绿色数码宝贝卡牌。若此数码宝贝的进化源中存在名称中包含“芳香兽”的卡牌或“X抗体”，则此费用减少效果的数值再-3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon is played, you may return 1 of your opponent's 5000 DP or lower Digimon to the hand. For each of your other Digimon, add 3000 to the maximum DP this effect can choose.",
                "【自分のターン】［ターンに1回］自分のデジモンが登場したとき、DP5000以下の相手のデジモン1体を手札に戻せる。他の自分のデジモン1体ごとに、この効果で選べるDP上限+3000。",
                "【我方回合】［每回合1次］我方數碼寶貝登場時，可將對方1隻DP值5000以下的數碼寶貝放回手牌。我方每有1隻其他的數碼寶貝，使用此效果可以選擇的DP值上限+3000。",
                "【我方的回合】[每回合1次]当我方的数码宝贝登场时，可以将对方1只DP不高于5000的数码宝贝放回到其手牌中。我方场上每存在1只其它的数码宝贝，通过此效果可以选择的DP上限+3000。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| play_green_reduced(ctx),
        };
        &[
            // idx 0 — [When Digivolving] half of the shared [Once Per Turn] box.
            BOX_0.at(When::WhenDigivolving),
            // idx 1 — [Main] half of the shared [Once Per Turn] box.
            BOX_0.at(When::Main),
            // idx 2 — [Your Turn][OPT] WhenPlayed return-opponent reactor.
            Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::YourTurn,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| your_turn_return_opp(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    const IDX_WHEN_DIGIVOLVING: usize = 0;
    const IDX_MAIN: usize = 1;

    use super::*;

    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_D: CardDef = CardDef {
        number: "T-GD",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Leopardmon]-named under-card so the digivolution-card condition (+3) fires.
    static LEOPARD_UNDER: CardDef = CardDef {
        number: "T-LEOU",
        name: "ドゥフトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture for the bare bracket.
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The mirror image: the [X-Antibody] TRAIT, but [Leopardmon] is not in its name and its name is
    // not [X Antibody] — the §2-3-1-2 NEGATIVE fixture (Q1827).
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static OPP_8000: CardDef = CardDef {
        number: "T-O8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(5) && r.cost == 4)
        );
        // The special "Lv.6 w/[Leopardmon] in name w/o [X Antibody] trait: Cost 1" line lives on
        // `conditional_digivolve_from` so the negative-trait exclusion is enforced.
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let cdf = &CARD.conditional_digivolve_from[0];
        assert_eq!(
            (cdf.from_name_contains, cdf.cost),
            (Some("ドゥフトモン"), 1)
        );
        // The exclusion MUST ride `from_pred` — the engine's `digivolve_costs` gates the cost-1 line on
        // `from_pred.is_none_or(|p| p(source))`, so dropping it to `None` silently re-admits an
        // [X-Antibody] Leopardmon source (the round-1 P2-1 bug). Pin the wiring, not just the free fn.
        assert!(
            cdf.from_pred.is_some(),
            "the X-Antibody exclusion must be wired via from_pred"
        );
        // The exclusion actually excludes an [X-Antibody] Lv.6 [Leopardmon] (i.e. THIS card) …
        assert!(
            !lv6_without_x_antibody(&LiveCard::loose(&CARD)),
            "X-Antibody Lv.6 Leopardmon is NOT a cost-1 source"
        );
        // … but accepts a plain (non-X) Lv.6 [Leopardmon].
        static PLAIN_LEO6: CardDef = CardDef {
            number: "T-LEO6",
            name: "ドゥフトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            traits: &[
                crate::TypeTrait::HOLY_WARRIOR,
                crate::TypeTrait::ROYAL_KNIGHT,
            ],
            ..CardDef::EMPTY
        };
        assert!(
            lv6_without_x_antibody(&LiveCard::loose(&PLAIN_LEO6)),
            "plain Lv.6 Leopardmon IS a cost-1 source"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "canonical hyphen trait"
        );
    }

    // [When Digivolving] (effect index 0): the SAME [Once Per Turn] body off a real Green Lv.5
    // digivolution — no [Leopardmon]/[X Antibody] under-card, so only the base -4 applies.
    #[test]
    fn when_digivolving_plays_green_with_base_discount() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.players[0].hand = vec!["EX5-043".into(), "T-GD".into()];
        g.players[0].deck = vec!["T-G5".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the lone green Digimon in hand
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GD")),
            "the green Digimon was played from hand"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            8 - 4 - 1,
            "digivolution cost 4, then the cost-5 green Digimon at -4 = 1"
        );
    }

    // [Main]: play a green Digimon for cost − 7 (a [Leopardmon] under-card gives the +3). Revert-proof
    // for the +3: with a non-[Leopardmon] under-card the discount is only 4.
    #[test]
    fn main_plays_green_with_extra_discount_when_leopardmon_under() {
        let reg = Registry::new(vec![&CARD, &LEOPARD_UNDER, &GREEN_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // Leopardmon (top) over a [Leopardmon] under-card → the +3 condition holds → discount 7.
        g.players[0].battle.push(inst(1, &["T-LEOU", "EX5-043"]));
        g.players[0].hand = vec!["T-GD".into()]; // a green cost-5 Digimon
        let before = g.memory;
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GD")),
            "green Digimon played"
        );
        // cost 5, discount 7 → floored at 0 paid; memory unchanged.
        assert_eq!(c.memory, before, "cost 5 reduced by 7 → 0 paid");
    }

    // [Main]: with a NON-[Leopardmon] under-card, only the -4 applies (cost 5 → 1 paid).
    #[test]
    fn main_plays_green_with_base_discount_only() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5", "EX5-043"])); // Green5 under-card (no [Leopardmon])
        g.players[0].hand = vec!["T-GD".into()];
        let before = g.memory;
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
        assert_eq!(c.memory, before - 1, "cost 5 reduced by 4 → 1 paid (no +3)");
    }

    /// Round 5: the two timings are ONE [Once Per Turn] (`shared_use_groups`), enforced by
    /// the engine's `at_cap` — not by the card. With the [When Digivolving] half spent this turn the
    /// [Main] half is not even offered; with the [Main] half spent, digivolving into this card asks
    /// nothing. Revert proof: delete the `shared_use_groups` line → `ActivateMain` is offered and
    /// the digivolution pauses on the play gate → red.
    #[test]
    fn the_two_timings_share_one_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN_D]);
        // [When Digivolving] spent → [Main] is off the legal list.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5", "EX5-043"]));
        g.players[0].hand = vec!["T-GD".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "control: the [Main] half is offered while neither timing has fired"
        );
        g.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 1);
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the [When Digivolving] half spent the shared [Once Per Turn]: [Main] is not offered"
        );
        let mut same = g;
        same.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 0);
        same.set_top_use_count(1, IDX_MAIN, 1);
        assert_eq!(
            crate::Board::full(&same, 0).top_use_count(&reg, 1, IDX_WHEN_DIGIVOLVING),
            1,
            "both timings consume the same copy's allowance"
        );
    }

    /// Run the `[Main]` play with `under` as the sole digivolution card and return the memory PAID
    /// for the cost-5 green Digimon: 0 when the +3 condition holds (5 - 7), 1 when it doesn't (5 - 4).
    fn main_play_paid_with_under(reg: &Registry, under: &str) -> i32 {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[under, "EX5-043"]));
        g.players[0].hand = vec!["T-GD".into()]; // a green cost-5 Digimon
        let before = g.memory;
        let mut e = Engine::new(g, reg);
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GD")),
            "green Digimon played"
        );
        before - c.memory
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the bare bracket → the extra -3 applies (cost 5 - 7 → 0 paid).
    #[test]
    fn x_antibody_named_under_card_gives_the_extra_discount() {
        let reg = Registry::new(vec![&CARD, &XA_NAMED, &GREEN_D]);
        assert_eq!(
            main_play_paid_with_under(&reg, "T-XANAME"),
            0,
            "a card NAMED [X Antibody] satisfies the bare bracket → discount 7"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT satisfies
    // neither bracket → only the base -4 applies (cost 5 - 4 → 1 paid).
    #[test]
    fn x_antibody_trait_only_under_card_gives_only_the_base_discount() {
        let reg = Registry::new(vec![&CARD, &XA_TRAIT_ONLY, &GREEN_D]);
        assert_eq!(
            main_play_paid_with_under(&reg, "T-XATRAIT"),
            1,
            "the [X-Antibody] TRAIT does not satisfy the bare [X Antibody] bracket (Q1827)"
        );
    }

    // [Your Turn][OPT]: playing a Digimon lets Leopardmon return an opponent Digimon at/under the cap.
    // With 1 OTHER own Digimon (the just-played one), cap = 5000 + 3000 = 8000, so the 8000 opp is
    // returnable but a 5000 opp with no others would need the base cap. Revert-proof: the just-played
    // Digimon raises the cap to 8000, letting the 8000 opp be returned.
    #[test]
    fn your_turn_return_opp_uses_dynamic_cap() {
        let reg = Registry::new(vec![&CARD, &GREEN_D, &OPP_8000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Leopardmon (the reactor) as a top so its [Your Turn] WhenPlayed box is live.
        g.players[0].battle.push(inst(1, &["EX5-043"]));
        g.players[0].hand = vec!["T-GD".into()]; // play a green Digimon → triggers the reactor
        g.players[1].battle.push(inst(9, &["T-O8"])); // 8000 DP opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // After the just-played Greenmon is on the field, "other" own Digimon = 1 (Greenmon) →
        // cap = 8000 → the 8000 opponent Digimon is returned to hand.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the 8000 opponent was returned"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-O8"),
            "returned to hand"
        );
    }

    // [Your Turn][OPT]: an opponent Digimon ABOVE the cap can't be chosen (no candidate → no gate).
    #[test]
    fn your_turn_no_return_when_all_opp_above_cap() {
        let reg = Registry::new(vec![&CARD, &OPP_8000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 20;
        g.next_iid = 30;
        // Leopardmon alone (no other own Digimon after playing the trigger) — but we play Leopardmon
        // FROM HAND here as the trigger; with only Leopardmon on the field, others = 0 → cap = 5000,
        // and the 8000 opponent is above it.
        g.players[0].hand = vec!["EX5-043".into()];
        g.players[1].battle.push(inst(9, &["T-O8"])); // 8000 > 5000 cap
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the 8000 opponent stayed (above the 5000 cap)"
        );
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source deliberately FAILS every printed
    // requirement, so the line that got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ドゥフトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX5-043".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "the cost-1 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX5-043"),
            "digivolved onto the source"
        );
    }
}
