//! BT20-028 GigaSeadramon（ギガシードラモン） — Digimon / Blue·Black (DUAL) / Lv.6 / DP 13000 / play cost 13 / Mega /
//!   Data / [Cyborg]/[X Antibody].
//! Digivolve: Blue·Black Lv.5: Cost 5.
//! [Special Digivolution Condition] [Digivolve] [MetalSeadramon]: Cost 2.
//! [Effect]
//!   ＜Security A. +1＞ ＜Reboot＞ ＜Blocker＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] From the digivolution cards of this Digimon
//!     with [MetalSeadramon] or [X Antibody] in its digivolution cards, you may play 1 level 5 or lower
//!     Digimon card without paying the cost.
//!   [All Turns] [Once Per Turn] When any of your Digimon are played from digivolution cards,
//!     ＜De-Digivolve 2＞ 1 of your opponent's Digimon.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q4320 — the [When Digivolving][When Attacking] play is GATED on [MetalSeadramon]/[X Antibody] being
//!     in THIS Digimon's digivolution cards; without it you can't play.
//!   Q4321 — the [All Turns] ＜De-Digivolve 2＞ DOES trigger when THIS card itself is played from
//!     digivolution cards.
//!
//! - DUAL: blue·black colours; the printed digivolve line is the single blue·black Lv.5 line.
//!
//! - keywords ＜Security A. +1＞＜Reboot＞＜Blocker＞ = printed `Property`s.
//!
//! References: Q1829, §15-14-1, §16-12.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_028::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt20_028::PLAY_GATE;
use crate::decision::prompt::catalog::bt20_028::PLAY_PICK;

/// `[When Digivolving][When Attacking][OPT]`: if [MetalSeadramon]/[X Antibody] is in THIS Digimon's
/// digivolution cards, optionally play 1 ≤Lv5 Digimon from THIS Digimon's own digivolution cards free.
fn play_from_own_dvc(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q4320: gated on [MetalSeadramon] OR [X Antibody] NAME among the digivolution cards.
    if !(name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt20_028::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt20_028::NAME_EXACT_2,
    )) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // The ≤Lv5 Digimon digivolution cards (strictly below the top), each with its stack index.
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 5)
        })
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::WhenPlayed` gated on `from_digivolution`: when one of YOUR Digimon is
/// played FROM digivolution cards (Q4321 self counts), ＜De-Digivolve 2＞ 1 opponent Digimon.
fn de_digivolve_on_play_from_dvc(ctx: &Ctx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let from_digivolution = play.from_digivolution();
        let &CardPlayFacts { player, .. } = play.receipt();
        // "one of YOUR Digimon" + "played FROM digivolution cards".
        if player != ctx.controller || !from_digivolution {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // "＜De-Digivolve 2＞ 1 of your opponent's Digimon" — a mandatory labeled pick (forced when one,
    // skipped when none).
    let Some(iid) = ctx
        .pick_from_iids_prompt(
            ctx.all_digimons(Filter::opponent_digimon()),
            1,
            1,
            &DEDIGI_PICK,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 2 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-028",
    name: "ギガシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [MetalSeadramon]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("メタルシードラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    rule_traits: &["水棲型"],
    properties: &[
        Property::SecurityAttack(1),
        Property::Reboot,
        Property::Blocker,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] From the digivolution cards of this Digimon with [MetalSeadramon] or [X Antibody] in its digivolution cards, you may play 1 level 5 or lower Digimon card without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]進化元に「メタルシードラモン」/「X抗体」があるこのデジモンの進化元から、Lv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】［每回合1次］從進化元中有「鋼鐵海龍獸」/「X抗體」的此數碼寶貝的進化元中，1張Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]可以从进化源中存在“金属海龙兽”/“X抗体”的此数码宝贝进化源中，不支付费用登场1张等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon are played from digivolution cards, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]進化元から自分のデジモンが登場したとき、相手のデジモン1体を≪退化2≫。",
                "【雙方回合】［每回合1次］我方數碼寶貝從進化元中登場時，將對方1隻數碼寶貝《退化2》。",
                "【双方的回合】[每回合1次]当我方的数码宝贝从进化源中登场时，将对方的1只数码宝贝《退化2》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| play_from_own_dvc(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| de_digivolve_on_play_from_dvc(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // a [MetalSeadramon] Lv.5 source (the special line + the under-card name gate).
    static METAL5: CardDef = CardDef {
        number: "T-MS5",
        name: "メタルシードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A ≤Lv5 Digimon buried under GigaSeadramon (the play-from-own-dvc target).
    // Carries the [X-Antibody] TRAIT on purpose while its NAME matches neither bracket:
    // that is what makes the "gate stays shut" assertions below discriminate a name read
    // from a trait read (Q1827) instead of merely proving "nothing qualifying is here".
    static UNDER5: CardDef = CardDef {
        number: "T-U5",
        name: "Under5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Keywords + rule-trait + X-Antibody + special line.
    #[test]
    fn keywords_traits_and_special_line() {
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "水棲型"),
            "(Rule) [Aquatic]"
        );
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("メタルシードラモン") && r.cost == 2)
        );
    }

    // [When Attacking]: with [MetalSeadramon] under it, play the ≤Lv5 under-card for free; that play is
    // FROM digivolution cards, so the [All Turns] ＜De-Digivolve 2＞ then fires on an opponent.
    #[test]
    fn play_from_own_dvc_then_de_digivolve() {
        let reg = Registry::new(vec![&CARD, &METAL5, &UNDER5, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        // GigaSeadramon (top) over Under5mon (≤Lv5) over MetalSeadramon (the name gate).
        g.players[0]
            .battle
            .push(inst(1, &["T-MS5", "T-U5", "BT20-028"]));
        // An opponent with 2 digivolution cards under a Lv.6 top. ＜De-Digivolve 2＞ peels from the
        // TOP (§16-12): pop FOE(L6) → top MS5(L5 > 3), pop MS5(L5) → top U5(L4 > 3), stop at count 2.
        // The under-cards stay Lv.4+ so the §16-12 "can't de-digivolve a Lv.3-or-lower top" guard
        // never early-stops, and the de-digivolved instance survives with its Lv.4 top.
        g.players[1]
            .battle
            .push(inst(10, &["T-U5", "T-MS5", "T-FOE"]));
        let opp_stack_before = g.players[1].battle[0].stack().len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // The play-from-own-dvc pick offers BOTH ≤Lv5 under-cards (T-MS5 + T-U5) — choose
                    // T-U5 (the Lv.4) wherever it sits in the option list.
                    let i = options.iter().position(|c| c == "T-U5").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Under5mon was played out as its own field instance.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-U5")),
            "the ≤Lv5 under-card was played from this Digimon's digivolution cards"
        );
        // ＜De-Digivolve 2＞ removed 2 of the opponent's digivolution cards.
        let opp_stack_after = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .map(|i| i.stack().len())
            .unwrap_or(0);
        assert_eq!(
            opp_stack_after,
            opp_stack_before - 2,
            "＜De-Digivolve 2＞ trashed 2 dvc"
        );
    }

    // Q4320: without [MetalSeadramon]/[X Antibody] under it, the play clause does nothing (and so no
    // from-digivolution play happens → no ＜De-Digivolve＞ either).
    #[test]
    fn no_play_without_qualifying_undercard() {
        let reg = Registry::new(vec![&CARD, &UNDER5, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        // GigaSeadramon over a plain ≤Lv5 (no MetalSeadramon/X-Antibody name under it).
        g.players[0].battle.push(inst(1, &["T-U5", "BT20-028"]));
        g.players[1].battle.push(inst(10, &["T-FILL", "T-FOE"]));
        let opp_stack_before = g.players[1].battle[0].stack().len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let attacker_stack_before = 2;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Load-bearing: `Answer::Bool` cannot answer the card-pick that follows the activation gate,
        // so a gate that WRONGLY opened leaves the engine mid-decision — and `committed()` would
        // then hand back the PRE-attack game, making every board assertion below pass vacuously.
        assert_eq!(
            r,
            StepResult::Idle,
            "the gate must stay shut (no activation gate / card pick)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len())
                .unwrap_or(0),
            opp_stack_before,
            "no qualifying under-card → no play → no ＜De-Digivolve＞"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len())
                .unwrap_or(0),
            attacker_stack_before,
            "the ≤Lv5 digivolution card stayed under the attacker (nothing was played from it)"
        );
    }
}
