//! EX3-041 Groundramon（グラウンドラモン） — Digimon / Green / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus / [Earth Dragon].
//! Digivolve: (printed) Green/Blue Lv.4: Cost 4 (§4-24 OR → two single-colour lines);
//!            (special)  [Digivolve]3 from [Coredramon].
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!            opponent to attack it instead.)
//!          [Your Turn] [Examon] in your hand can treat this Digimon as level 6 for DNA digivolution.
//!          [End of Your Turn] This Digimon and 1 of your other Digimon with [Dramon] in its name may
//!            DNA digivolve into a Digimon card in your hand by paying its DNA digivolve cost.
//! [Inherited] [All Turns] While this Digimon has [Dramon] or [Examon] in its name, it gains ＜Blocker＞.
//! [Security] (none)

use crate::card_query::catalog::ex3_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_041::GROUP_OTHER_DRAMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_041::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::ex3_041::DNA_GATE;
use crate::decision::prompt::catalog::ex3_041::DNA_SET_PROMPT;

/// `[End of Your Turn]`: this Digimon + 1 OTHER friendly [Dramon]-named Digimon → DNA digivolve into
/// a DNA-capable hand card (the partner restricted vs the generic `end_of_turn_granted_dna`).
fn end_of_turn_dramon_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Other friendly Digimon with [Dramon] in the name (effective name at a genuine pick site).
    let partners: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_CONTAINS_1))
        .collect();
    if partners.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && !d.dna().is_empty())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: the hand target + this Digimon (a preselected sole-option slot) + the
        // [Dramon] partner.
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates,
            },
            DnaSourceSlots::Slots {
                slots: [
                    vec![DnaSourceCand::Field(host)],
                    partners.into_iter().map(DnaSourceCand::Field).collect(),
                ],
                headings: [GROUP_THIS_DIGIMON.clone(), GROUP_OTHER_DRAMON.clone()],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[All Turns]` name-gated ＜Blocker＞: live while the carrier's TOP name has [Dramon]/[Examon].
fn inherited_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::NAME_CONTAINS_1) || d.matches_name(&query::PRINTED_1)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-041",
    name: "グラウンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Green/Blue Lv.4 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve]3 from [Coredramon].
        DigivolveReq {
            name_exact: Some("コアドラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EARTH_DRAGON],
    // [Your Turn] [Examon] in your hand can treat this Digimon as level 6 for DNA digivolution.
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::YourTurn,
        target_origin: Some(DigivolveOrigin::Hand),
        as_name: None,
        as_level: 6,
    }],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Your Turn]",
            "【自分のターン終了時】",
            "【我方回合結束時】",
            "【我方的回合结束时】",
        )),
        text: PromptText::new(
            "[End of Your Turn] This Digimon and 1 of your other Digimon with [Dramon] in its name may DNA digivolve into a Digimon card in your hand by paying its DNA digivolve cost.",
            "【自分のターン終了時】このデジモンと名称に「ドラモン」を含む他の自分のデジモン1体で、手札のデジモンカードにコストを支払ってジョグレス進化できる。",
            "【我方回合結束時】使用此數碼寶貝和我方1隻其他名稱包含「龍獸」的數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
            "【我方的回合结束时】可以支付费用，将此数码宝贝和我方另1只名称中包含“龙兽”的数码宝贝合步进化成手牌中的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| end_of_turn_dramon_dna(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dramon]-named partner Lv.5 for the DNA pair.
    static DRAMON_ALLY: CardDef = CardDef {
        number: "T-WING",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A non-[Dramon] ally (must NOT be an eligible partner).
    static PLAIN_ALLY: CardDef = CardDef {
        number: "T-PLN",
        name: "Plantmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // The hand DNA target: Examon (green Lv.6 + blue Lv.6, cost 0). Groundramon satisfies the green
    // side via `dna_treat_as` (Lv.5 → treated as Lv.6); Wingdramon the blue Lv.5 side... which is
    // Lv.5, so give the target Lv.5 source specs to keep the pair valid without extra treat-as.
    static EXAMON: CardDef = CardDef {
        number: "T-EX",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(5),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A [Dramon]-named carrier so the inherited ＜Blocker＞ grant is live.
    static DRAMON_TOP: CardDef = CardDef {
        number: "T-BRK",
        name: "ブレイクドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Blocker＞ + digivolve lines + the dna_treat_as field.
    #[test]
    fn printed_blocker_lines_and_dna_treat_as() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX3-041"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("コアドラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 4)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND colour line"
        );
        assert_eq!(CARD.dna_treat_as.len(), 1);
        assert_eq!(CARD.dna_treat_as[0].target_name, "エグザモン");
        assert_eq!(CARD.dna_treat_as[0].as_level, 6);
    }

    // Inherited [All Turns] ＜Blocker＞ is name-gated on the carrier's top name.
    #[test]
    fn inherited_blocker_name_gated() {
        let reg = Registry::new(vec![&CARD, &DRAMON_TOP, &PLAIN_ALLY]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-041", "T-BRK"])); // [Dramon] carrier → ＜Blocker＞
        g.players[0].battle.push(inst(2, &["EX3-041", "T-PLN"])); // non-[Dramon]/[Examon] → none
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Dramon] carrier gains ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "non-[Dramon]/[Examon] carrier gets nothing"
        );
    }

    // [End of Your Turn]: Groundramon + a [Dramon] ally DNA digivolve into a hand Examon (driven by
    // the turn-end phase advance; `memory = 0` so §6-6-4 keeps the turn on p0 to observe the result).
    #[test]
    fn end_of_turn_dna_with_dramon_partner() {
        let reg = Registry::new(vec![&CARD, &DRAMON_ALLY, &EXAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 100; // the DNA-merged instance must not reuse a manual source iid
        g.players[0].battle.push(inst(1, &["EX3-041"])); // Groundramon (green, host)
        g.players[0].battle.push(inst(2, &["T-WING"])); // Wingdramon partner (blue, [Dramon])
        g.players[0].hand = vec!["T-EX".into()]; // the DNA target
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        // the DNA gate
        // The one DNA window: [T-EX (target), EX3-041 (fixed host), T-WING (partner)].
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        // The DNA result Examon sits on the merged stack (Groundramon + Wingdramon under it).
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-EX"))
            .expect("DNA-digivolved Examon on the field");
        assert!(
            dna.stack().iter().any(|c| c == "EX3-041"),
            "Groundramon rode along as a DNA material"
        );
    }
}
