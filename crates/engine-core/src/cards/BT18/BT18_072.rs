//! BT18-072 AncientBeetlemon（エンシェントビートモン） — Digimon / Black·Yellow / Lv.6 / DP 11000 / play cost 11 / Mega /
//!   Vaccine / [Ancient Insect]·[Ten Warriors].
//! Digivolve: Lv.5 w/[Insectoid] trait: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Insectoid] trait: Cost 3
//!         [On Play] [When Digivolving] ＜De-Digivolve 2＞ 2 of your opponent's Digimon.
//!         [All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower
//!           Digimon card with the [Insectoid] or [Hybrid] trait from this Digimon's digivolution cards
//!           without paying the cost.
//!         (Rule) Trait: Has [Insectoid] Type.
//! Inherited: (none)
//! Security: (none)
//! Special Play Condition: DigiXros -2: [Beetlemon]×[MetalKabuterimon]
//!
//! - digivolve: the printed "Lv.5 w/[Insectoid] trait: Cost 3" line (`traits: &["昆虫型"]`, level 5,
//!   no colour gate — a trait line, the BT15-064 idiom).
//!
//! - digixros: DigiXros -2 = [Beetlemon] ×1 + [MetalKabuterimon] ×1, cost_reduction 2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_072::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt18_072::PLAY_GATE;
use crate::decision::prompt::catalog::bt18_072::PLAY_PICK;

/// "a level 4 or lower Digimon card with the [Insectoid] or [Hybrid] trait" (a digivolution-card def).
fn le4_insectoid_or_hybrid(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt18_072::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt18_072::TRAIT_EXACT_2.matches(&d))
}

fn play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "＜De-Digivolve 2＞ 2 of your opponent's Digimon" — 2 DISTINCT targets, no "may": §15-1-5
    // mandatory, §1-3-2 caps the forced count at how many exist.
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let n = cands.len().min(2) as u8;
    let chosen = ctx.pick_from_iids_prompt(cands, n, n, &DEDIGIV_PICK)?;
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let ops = Simultaneous::DeDigivolve {
        targets: chosen,
        max: 2,
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

fn would_leave_self(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if le4_insectoid_or_hybrid(d) {
            idxs.push(pos);
        }
    }
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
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

pub static CARD: CardDef = CardDef {
    number: "BT18-072",
    name: "エンシェントビートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            // "Lv.5 w/[Insectoid] trait: Cost 3" — a trait line (no colour gate).
            level: Some(5),
            cost: 3,
            traits: &["昆虫型"],
            ..DigivolveReq::EMPTY
        },
        // The printed cost-area line. A source of these colours WITHOUT the
        // special condition's trait qualifies for this and only this.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_INSECT,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    rule_traits: &["昆虫型"],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ブリッツモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ボルグモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 2 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン2体を≪退化2≫。",
                "【登場時】【進化時】將對方2隻數碼寶貝《退化2》。",
                "【登场时】【进化时】将对方的2只数码宝贝《退化2》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, you may play 1 level 4 or lower Digimon card with the [Insectoid] or [Hybrid] trait from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「昆虫型」/「ハイブリッド体」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張擁有「昆蟲型」/「混合體」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝进化源中，不支付费用登场1张拥有“昆虫型”/“混合体”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // §16-12: ＜De-Digivolve＞ can't trash a Lv.3-or-lower TOP card, so the card above the Lv.3 base
    // must be > Lv.3 for two cards to be peeled.
    static OPP_MID4: CardDef = CardDef {
        number: "T-OM4",
        name: "OppMid4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A ≤Lv4 [Insectoid] under-card to play on leave.
    static INSECT4: CardDef = CardDef {
        number: "T-I4",
        name: "Insect4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn rule_trait_insectoid() {
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "昆虫型"),
            "(Rule) Trait [Insectoid] is present"
        );
    }

    // [When Digivolving]: ＜De-Digivolve 2＞ TWO of the opponent's Digimon (each peeled back 2).
    #[test]
    fn digivolving_dedigivolves_two_opponents() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_BASE, &OPP_MID4, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 Insectoid source
        g.players[0].hand = vec!["BT18-072".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        // Two opponent Lv.5 over an ascending Lv.3/4 stack (3 cards each) → De-Digivolve 2 peels the
        // Lv.5/4 tops (both > Lv.3, §16-12) and stops at the Lv.3 base → 1 card left.
        g.players[1]
            .battle
            .push(inst(20, &["T-OB", "T-OM4", "T-OT"]));
        g.players[1]
            .battle
            .push(inst(21, &["T-OB", "T-OM4", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Insectoid") && labels[1].en.contains("Black"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20, 21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 20 peeled to base"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 21 peeled to base"
        );
    }

    // The ＜De-Digivolve 2＞ window has to MARK the targets that picking would waste. The
    // marker comes from a dry run that answers the pick and reads the refusal the resulting op
    // recorded, so it exists only while nothing stands between this pick and its ops — which is the
    // shape this body already has (one window, then `Outcome::Sequence`). Putting any further question
    // between them pauses the dry run before an op is attempted and all three options go out bare.
    #[test]
    fn dedigivolve_window_marks_the_targets_it_cannot_affect() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_MID4, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-072".into()];
        g.players[1].battle.push(inst(20, &["T-OT"])); // one card → nothing to peel
        g.players[1].battle.push(inst(21, &["T-OM4", "T-OB"])); // Lv.3 on top → §16-12 floor
        g.players[1].battle.push(inst(22, &["T-OB", "T-OM4"])); // really loses a card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while let Some(DecisionKind::ChoosePendingEffect { options }) =
            e.decision().map(|d| d.kind.selection_kind().clone())
        {
            r = e.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().map(|d| d.kind.selection_kind().clone()),
            Some(DecisionKind::ChooseDigimon {
                options: vec![20, 21, 22],
                min: 2,
                max: 2,
                allow_none: false,
            }),
        );
        assert_eq!(
            probe_reasons(&e),
            vec![
                Some(NoEffectReason::NothingToPeel),
                Some(NoEffectReason::BelowFloor),
                None,
            ],
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_dedigivolves_two_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_MID4, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-072".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-OB", "T-OM4", "T-OT"]));
        g.players[1]
            .battle
            .push(inst(21, &["T-OB", "T-OM4", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20, 21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 20 peeled to base by [On Play]"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 21 peeled to base by [On Play]"
        );
    }

    // [All Turns] WouldLeaveSelf: on deletion, play a ≤Lv4 [Insectoid] dv-card free.
    #[test]
    fn would_leave_plays_insectoid_under_card() {
        let reg = Registry::new(vec![&CARD, &INSECT4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-I4", "BT18-072"])); // a [Insectoid] ≤Lv4 dv-card under it
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientBeetlemon left (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-I4")),
            "the [Insectoid] dv-card was played as a new Digimon on leave"
        );
    }
}
