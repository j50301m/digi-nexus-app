//! EX8-037 Sakuyamon (X Antibody)（サクヤモンX抗体） — Digimon / Yellow / Lv.6 / DP 12000 / play cost 12 / Mega / Data /
//!   [Shaman]·[X Antibody].
//! Digivolve: Yellow Lv.5: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.6 w/[Sakuyamon] in name w/o [X Antibody] trait: Cost 1
//! [Effect]
//!   [When Digivolving] If [Sakuyamon] or [X Antibody] is in this Digimon's digivolution cards, play 1
//!     [Uka no Mitama] Token. (Digimon/Yellow/9000 DP/＜Rush＞)
//!   [Your Turn] [Once Per Turn] When one of your Digimon attacks, you may use 1 single-color Option
//!     card with a use cost of 5 or less from your hand without paying the cost. If this effect used, 1
//!     of your Digimon unsuspends.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q1827, Q3923, Q4737, Q4738, §15-14-1, §2-3-1-2.

use crate::cards::prelude::*;

/// The [Uka no Mitama] token registry key (`cards/EX8/EX8_UkaNoMitamaToken.rs`; the key equals the
/// token's `number` field = its file-stem-derived number).
const UKA_TOKEN: &str = "EX8-UkaNoMitamaToken";

use crate::decision::prompt::catalog::ex8_037::UNSUSPEND_PICK;
use crate::decision::prompt::catalog::ex8_037::USE_OPT_GATE;
use crate::decision::prompt::catalog::ex8_037::USE_OPT_PICK;

/// N10 pred: "Lv.6 … w/o [X Antibody] trait" — the level + negative-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv6_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(6) && !crate::card_query::catalog::ex8_037::TRAIT_EXACT_1.matches(&d)
}

/// A single-color Option card (`colors.len() == 1`) with a use cost ≤ 5.
fn single_color_option_le5(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && d.option_color_count() == 1
        && ctx
            .option_use_cost(ctx.controller, CardZone::Hand, &d)
            .matches(|cost| cost <= 5)
}

/// Whether a card NAMED [Sakuyamon] or NAMED [X Antibody] is among `me`'s digivolution cards (self
/// under-cards).
///
/// The effect's brackets are BARE — "If [Sakuyamon] or [X Antibody] is in this Digimon's digivolution
/// cards" — so both are §2-3-1-2 exact NAME references (alias-aware). Note the deliberate contrast
/// with the SDC line ON THE SAME CARD, which spells out "Lv.6 w/[Sakuyamon] IN NAME" (§2-3-1-3
/// substring, `from_name_contains`): the same card uses both forms, so the bare one is not shorthand
/// for "in its name". Per Q1827 the [X-Antibody] TRAIT does not satisfy [X Antibody] either.
fn sakuyamon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex8_037::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex8_037::NAME_EXACT_2)
}

/// `[When Digivolving]`: if a [Sakuyamon]/[X Antibody] card is in the digivolution cards, play 1
/// [Uka no Mitama] Token.
fn when_digivolving_play_token(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.registry.get(UKA_TOKEN).is_none() || !sakuyamon_or_xab_in_digivolution(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: UKA_TOKEN.to_string(),
        count: 1,
    }]))
}

/// `[Your Turn][Once Per Turn]` broadcast (`When::WhenYouAttack`): when one of your Digimon attacks,
/// you may use 1 single-color Option (use cost ≤ 5) from hand free; if used, 1 of your Digimon
/// unsuspends (Q3923: the unsuspend follows the used Option, so it is queued after the use).
fn on_you_attack_use_option(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Attacking { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "you may use 1 single-color Option … from your HAND" — hand-only, usable-free candidates.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| single_color_option_le5(ctx, d))
                && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&USE_OPT_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((hand_index, _)) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &USE_OPT_PICK)?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // "If this effect USED, 1 of your Digimon unsuspends." — read off the use op's own report, and
        // Q3923: the target is picked on the board the used Option left.
        Ok(Outcome::then_sequence(
            vec![Op::UseOptionFree {
                player: p,
                source: OptionUseSource::Hand(hand_index),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false, // §4-22 colour still binds (only the cost is waived)
            }],
            |ctx, applied| {
                if !applied.took_effect(0) {
                    return Ok(Outcome::Nothing);
                }
                let Some(iid) = ctx
                    .pick_from_iids_prompt(
                        ctx.all_digimons(Filter::your_digimon()),
                        1,
                        1,
                        &UNSUSPEND_PICK,
                    )?
                    .first()
                    .cloned()
                else {
                    return Ok(Outcome::Nothing); // no own Digimon ⇒ nothing to unsuspend
                };
                Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-037",
    name: "サクヤモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    // [Special Digivolution Condition] Lv.6 w/[Sakuyamon] in name w/o [X Antibody] trait: Cost 1.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("サクヤモン"),
        from_pred: Some(lv6_without_x_antibody),
        cost: 1,
        condition: |_| true,
    }],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If [Sakuyamon] or [X Antibody] is in this Digimon's digivolution cards, play 1 [Uka no Mitama] Token. (Digimon/Yellow/9000 DP/＜Rush＞)",
                "【進化時】このデジモンの進化元に「サクヤモン」/「X抗体」があるなら、「宇迦之御魂」（デジモン・黄・DP9000・≪速攻≫）トークン1体を登場させる。",
                "【進化時】若此數碼寶貝的進化元中有「沙古牙獸」/「X抗體」，使1隻「宇迦之御魂」（數碼寶貝・黃・DP9000・《速攻》）的指示物登場。",
                "【进化时】若此数码宝贝的进化源中存在“咲耶兽”/“X抗体”，则登场1只“宇迦之御魂”（数码宝贝·黄色·DP9000·《速攻》）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When one of your Digimon attacks, you may use 1 single-color Option card with a use cost of 5 or less from your hand without paying the cost. If this effect used, 1 of your Digimon unsuspends.",
                "【自分のターン】[ターンに1回]自分のデジモンがアタックしたとき、自分の手札から、1色の使用コスト5以下のオプションカード1枚をコストを支払わずに使用できる。この効果で使用したなら、自分のデジモン1体をアクティブにする。",
                "【我方回合】［每回合1次］我方數碼寶貝攻擊時，從我方手牌中，1張單一顏色消耗值5以下的行動卡不需耗費消耗值即可使用。若以此效果使用，將我方1隻數碼寶貝置為活動狀態。",
                "【我方的回合】[每回合1次]当我方的数码宝贝进行攻击时，可以从我方的手牌中，不支付费用使用1张费用不高于5的1色选项卡牌。若通过此效果使用了，则将我方的1只数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving_play_token(ctx),
            },
        ),
        Effect::new(
            When::WhenYouAttack,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_you_attack_use_option(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_ex8_ukanomitamatoken::CARD as UKA;

    // A Lv.5 yellow source for the printed line.
    static YELLOW5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Sakuyamon]-named source WITHOUT the X-Antibody trait (satisfies the special line, and
    // sits as a [Sakuyamon] digivolution card so the [When Digivolving] token plays).
    static SAKU6: CardDef = CardDef {
        number: "T-SAKU6",
        name: "サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Sakuyamon]-named source WITH the hyphenated X-Antibody trait (excluded by the pred).
    static SAKU6_XA: CardDef = CardDef {
        number: "T-SAKU6XA",
        name: "サクヤモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture (sits as a bottom digivolution card).
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // Carries the [X-Antibody] TRAIT but is named neither [Sakuyamon] nor [X Antibody] — the
    // §2-3-1-2 NEGATIVE fixture (Q1827). Yellow Lv.5 so it is a legal printed-line digivolve source.
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A name that CONTAINS "Sakuyamon" without BEING it (modeled on the real BT10-041 "Sakuyamon:
    // Maid Mode") — the bare [Sakuyamon] bracket is §2-3-1-2 exact, so this must NOT satisfy it.
    static SAKU_MAID: CardDef = CardDef {
        number: "T-SAKUMAID",
        name: "サクヤモン：巫女モード",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    // A single-color yellow Option, use cost 4 (a valid free-use target). No own effect (no-op body).
    static YELLOW_OPT: CardDef = CardDef {
        number: "T-YOPT",
        name: "Yellow Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A DUAL-color Option, use cost 3 — NOT single-color, so NOT a candidate.
    static DUAL_OPT: CardDef = CardDef {
        number: "T-DOPT",
        name: "Dual Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow, Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A single-color Option with use cost 6 — over the ≤5 cap, NOT a candidate.
    static COSTLY_OPT: CardDef = CardDef {
        number: "T-COPT",
        name: "Costly Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 12000);
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let c = &CARD.conditional_digivolve_from[0];
        assert_eq!((c.from_name_contains, c.cost), (Some("サクヤモン"), 1));
        assert!(
            c.from_pred.is_some(),
            "the X-Antibody exclusion must ride from_pred"
        );
        // The exclusion excludes an [X-Antibody] Lv.6 [Sakuyamon] (i.e. THIS card) …
        assert!(
            !lv6_without_x_antibody(&LiveCard::loose(&CARD)),
            "X-Antibody Lv.6 Sakuyamon is NOT a cost-1 source"
        );
        assert!(
            !lv6_without_x_antibody(&LiveCard::loose(&SAKU6_XA)),
            "X-Antibody trait excluded (\"w/o\")"
        );
        // … but accepts a plain (non-X) Lv.6 [Sakuyamon].
        assert!(
            lv6_without_x_antibody(&LiveCard::loose(&SAKU6)),
            "plain Lv.6 Sakuyamon IS a cost-1 source"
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
        assert_eq!(CARD.effects.len(), 2);
    }

    // [When Digivolving] via a real Digivolve on the SPECIAL SDC line: a [Sakuyamon]-named Lv.6
    // source (no X-Antibody trait) satisfies the condition → a [Uka no Mitama] Token is played.
    #[test]
    fn when_digivolving_plays_uka_token_from_sakuyamon_source() {
        let reg = Registry::new(vec![&CARD, &UKA, &SAKU6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // above the special line's cost of 1
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SAKU6"], false));
        g.players[0].hand = vec!["EX8-037".into()];
        g.players[0].deck = vec!["T-SAKU6".into()]; // §8-1-3 bonus draw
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(UKA_TOKEN)),
            "a [Uka no Mitama] Token was played"
        );
    }

    // REVERT-PROOF: digivolving from a plain (non-Sakuyamon, non-XA) Lv.5 source via the PRINTED
    // line → the condition fails → no token.
    #[test]
    fn when_digivolving_no_token_without_condition() {
        let reg = Registry::new(vec![&CARD, &UKA, &YELLOW5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // above the printed line's cost of 4
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].hand = vec!["EX8-037".into()];
        g.players[0].deck = vec!["T-Y5".into()]; // §8-1-3 bonus draw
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
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(UKA_TOKEN)),
            "no token without a [Sakuyamon]/[X Antibody] dv card"
        );
    }

    /// Digivolve EX8-037 onto a base whose stack is `base` (bottom-up, top must be a legal source)
    /// and report whether the `[When Digivolving]` token was played.
    fn plays_token_over(reg: &Registry, base: &[&str]) -> bool {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // above the printed line's cost of 4
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, base, false));
        g.players[0].hand = vec!["EX8-037".into()];
        // §8-1-3 bonus draw — reuse the base's own top card so the deck holds only registered cards.
        g.players[0].deck = vec![base.last().copied().unwrap_or("T-Y5").into()];
        let mut e = Engine::new(g, reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some(UKA_TOKEN))
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the bracket → the token is played.
    #[test]
    fn x_antibody_named_under_card_plays_the_token() {
        let reg = Registry::new(vec![&CARD, &UKA, &XA_NAMED, &YELLOW5]);
        assert!(
            plays_token_over(&reg, &["T-XANAME", "T-Y5"]),
            "a card NAMED [X Antibody] satisfies the bracket"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [Sakuyamon] nor [X Antibody]) does NOT satisfy the bracket → no token.
    #[test]
    fn x_antibody_trait_only_under_card_plays_no_token() {
        let reg = Registry::new(vec![&CARD, &UKA, &XA_TRAIT_ONLY]);
        assert!(
            !plays_token_over(&reg, &["T-XATRAIT"]),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket (Q1827)"
        );
    }

    // The bare [Sakuyamon] bracket is §2-3-1-2 EXACT, not the SDC line's "[Sakuyamon] in name"
    // substring: a card merely CONTAINING "Sakuyamon" in its name does not satisfy it.
    #[test]
    fn name_containing_sakuyamon_under_card_plays_no_token() {
        let reg = Registry::new(vec![&CARD, &UKA, &SAKU_MAID]);
        assert!(
            !plays_token_over(&reg, &["T-SAKUMAID"]),
            "[Sakuyamon] is an exact name reference, so [Sakuyamon: Maid Mode] does not satisfy it"
        );
    }

    // [Your Turn][OPT] via a real Attack: when one of your Digimon attacks, use a single-color ≤5
    // Option free, THEN 1 of your Digimon unsuspends. Only the single-color ≤5 Option is a candidate
    // — the dual-color and the cost-6 ones are not.
    #[test]
    fn on_you_attack_uses_single_color_option_then_unsuspends() {
        let reg = Registry::new(vec![&CARD, &YELLOW_OPT, &DUAL_OPT, &COSTLY_OPT, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // Sakuyamon X is the reactor (a bystander); ATTACKER is the one that attacks. A suspended own
        // Digimon (iid 3) is the unsuspend target.
        g.players[0].battle.push(inst(1, &["EX8-037"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false));
        g.players[0].battle.push(inst(3, &["T-ATK"], true)); // suspended → the unsuspend target
        g.players[0].hand = vec!["T-DOPT".into(), "T-COPT".into(), "T-YOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            // gate yes, pick the single-color Option (the only candidate), unsuspend iid 3.
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![3]),
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YOPT"),
            "the single-color Option was used (left the hand)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the dual-color and cost-6 cards were never candidates"
        );
        let bystander = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("still on the board");
        assert!(!bystander.suspended, "1 of your Digimon unsuspended");
    }

    // "If this effect used": an Option-use lock refuses the use, so the Option stays in hand and no
    // Digimon unsuspends.
    #[test]
    fn a_refused_use_unsuspends_nothing() {
        let reg = Registry::new(vec![&CARD, &YELLOW_OPT, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.timed_option_locks.push(crate::state::TimedOptionLock(
            0,
            crate::DurationData::ThisTurn,
            None,
        )); // p0 can't use Option cards
        g.players[0].battle.push(inst(1, &["EX8-037"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false));
        g.players[0].battle.push(inst(3, &["T-ATK"], true)); // would have been the unsuspend target
        g.players[0].hand = vec!["T-YOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            // No third answer: with nothing used, the unsuspend pick never happens.
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YOPT"),
            "the lock refused the use — the Option stayed in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .is_some_and(|i| i.suspended),
            "the effect did not use, so nothing unsuspended"
        );
    }

    // [Your Turn][OPT]: with NO single-color ≤5 Option in hand, nothing happens (no use, no unsuspend).
    #[test]
    fn on_you_attack_no_candidate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &DUAL_OPT, &COSTLY_OPT, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-037"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false));
        g.players[0].battle.push(inst(3, &["T-ATK"], true));
        g.players[0].hand = vec!["T-DOPT".into(), "T-COPT".into()]; // no valid candidate
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2, "neither Option was used");
        let bystander = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("still on the board");
        assert!(
            bystander.suspended,
            "no candidate ⇒ effect not used ⇒ no unsuspend"
        );
    }
}
