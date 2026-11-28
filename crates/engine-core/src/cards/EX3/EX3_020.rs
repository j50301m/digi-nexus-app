//! EX3-020 Wingdramon（ウイングドラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Sky Dragon], Vaccine, rarity R.
//! Digivolve: (printed) Blue/Green Lv.4, cost 4 (§4-24 OR → two single-colour lines);
//!            (special)  [Digivolve]3 from [Coredramon].
//! Effect: ＜Evade＞ (When this Digimon would be deleted, you may suspend it to prevent that deletion.)
//!         [Your Turn] [Examon] in your hand can treat this Digimon as level 6 for DNA Digivolution.
//!         [End of Your Turn] This Digimon and 1 of your other Digimon with [Dramon] in its name may
//!         DNA digivolve into a Digimon card in your hand by paying its DNA digivolve cost.
//! Inherited: [All Turns] While this Digimon has [Dramon] or [Examon] in its name, it gains ＜Evade＞.
//! Security: (none)

use crate::card_query::catalog::ex3_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_020::GROUP_OTHER_DRAMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_020::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::ex3_020::DNA_GATE;
use crate::decision::prompt::catalog::ex3_020::DNA_SET_PROMPT;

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

/// inherited `[All Turns]` name-gated ＜Evade＞: live while the carrier's TOP name has [Dramon]/[Examon].
fn inherited_evade_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::NAME_CONTAINS_1) || d.matches_name(&query::PRINTED_1)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-020",
    name: "ウイングドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Blue/Green Lv.4 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::SKY_DRAGON],
    // [Your Turn] [Examon] in your hand can treat this Digimon as level 6 for DNA Digivolution.
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::YourTurn,
        target_origin: Some(DigivolveOrigin::Hand),
        as_name: None,
        as_level: 6,
    }],
    properties: &[Property::Evade],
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
            condition: inherited_evade_condition,
            grants: &[Modifier::Keyword(Property::Evade)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CORE: CardDef = CardDef {
        number: "T-CORE",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Dramon]-named carrier so the inherited ＜Evade＞ grant is live.
    static DRAMON_TOP: CardDef = CardDef {
        number: "T-SLY",
        name: "スレイヤードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Evade＞ + special/printed digivolve lines + the dna_treat_as field.
    #[test]
    fn printed_evade_lines_and_dna_treat_as() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX3-020"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Evade, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "printed ＜Evade＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("コアドラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert_eq!(CARD.dna_treat_as.len(), 1);
        assert_eq!(CARD.dna_treat_as[0].target_name, "エグザモン");
        assert_eq!(CARD.dna_treat_as[0].as_level, 6);
    }

    // Inherited ＜Evade＞ name-gated.
    #[test]
    fn inherited_evade_name_gated() {
        let reg = Registry::new(vec![&CARD, &DRAMON_TOP, &CORE]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-020", "T-SLY"])); // [Dramon] carrier → ＜Evade＞
        g.players[0].battle.push(inst(2, &["EX3-020", "T-CORE"])); // Coredramon also [dramon] → ＜Evade＞
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Evade, true);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Evade));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 2, Property::Evade, true);
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Evade),
            "Coredramon contains 'dramon'"
        );
    }

    // [End of Your Turn] via a real Pass: this Digimon + 1 other [Dramon]-named Digimon DNA digivolve
    // into a DNA-capable hand card. Mirrors the `end_of_turn_granted_dna` engine-test shape (ST10-02).
    #[test]
    fn end_of_turn_dna_digivolves_with_dramon_partner() {
        // A DNA-capable Lv.6 hand target: Blue Lv.5 (this card) + Blue Lv.4 (Coredramon), cost 0.
        static DNA_TARGET: CardDef = CardDef {
            number: "T-DNA",
            name: "Dnamon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(5),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(4),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        static FILL: CardDef = CardDef {
            number: "T-FILL",
            name: "Fillermon",
            card_type: CardType::Option,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CORE, &DNA_TARGET, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100; // the DNA-merged instance must not reuse a manual source iid
        g.players[0].battle.push(inst(1, &["EX3-020"])); // this Digimon
        g.players[0].battle.push(inst(2, &["T-CORE"])); // the other [Dramon] partner
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        g.players[1].deck = vec!["T-FILL".into(); 3]; // headroom for the opponent's opening draw
        let mut e = Engine::new(g, &reg);
        // Pass fires [End of Your Turn]; the DNA clause asks yes/no first, then the ONE combined
        // window (target + this Digimon's fixed slot + the [Dramon] partner) via a forced pick.
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "this Digimon was consumed into the DNA merge"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Dramon] partner was consumed into the DNA merge"
        );
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("the DNA-digivolved Dnamon is on the field");
        assert!(
            dna.stack().iter().any(|c| c == "EX3-020"),
            "this card is a digivolution card of the result"
        );
        assert!(
            dna.stack().iter().any(|c| c == "T-CORE"),
            "the [Dramon] partner's card is too"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-DNA"),
            "left the hand"
        );
    }

    // Printed blue Lv.4 line: digivolving from a plain blue Lv.4 costs 4 (drives a real Engine
    // action; a non-Coredramon source matches ONLY the printed line, so no line-choice pause).
    #[test]
    fn printed_blue_line_costs_four() {
        static BLUE4: CardDef = CardDef {
            number: "T-B4",
            name: "Blue4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // headroom so the digivolve doesn't end the turn; assert the delta
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"])); // a plain blue Lv.4 source
        g.players[0].hand = vec!["EX3-020".into()];
        g.players[0].deck = vec!["T-B4".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle // the printed blue Lv.4 line auto-resolves (no [When Digivolving] box)
        );
        let c = e.committed();
        assert_eq!(c.memory, 6, "the printed blue Lv.4 line cost 4 (10 → 6)");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("EX3-020")
        );
    }
}
