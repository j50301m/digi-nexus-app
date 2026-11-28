//! BT15-060 Omekamon（オメカモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / digivolve Black 3 from Lv.3 /
//!   Champion / Data / [Puppet]/[X Antibody].
//! [Effect]
//!   While this card is revealed from the deck, its name is also treated as [Omnimon].
//!   ＜Blocker＞
//!   [On Play] If it's your turn, 1 of your other Digimon may digivolve into a black Digimon card with
//!     [Greymon] or [Garurumon] in its name in your hand with the digivolution cost reduced by 2.
//! [Special Play Condition]
//!   DigiXros -1: [Agumon]/[Greymon]×[Gabumon]/[Garurumon]
//! [Inherited]
//!   [When Attacking][Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//! Q&A: Q2543 — "while revealed from the deck, also treated as [Omnimon]" means a "reveal this card
//!   from the deck" effect can add it as an [Omnimon] (e.g. "add 1 [Omnimon] from the revealed cards").
//!   Q2544 — the DigiXros "[Agumon]/[Greymon]×[Gabumon]/[Garurumon]" places up to 2 cards: 1 of
//!   {[Agumon] OR [Greymon]} AND 1 of {[Gabumon] OR [Garurumon]}.
//!
//! - ＜Blocker＞ printed.

use crate::card_query::catalog::bt15_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_060::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt15_060::DV_GATE;
use crate::decision::prompt::catalog::bt15_060::DV_SOURCE_PICK;
use crate::decision::prompt::catalog::bt15_060::DV_TARGET_PICK;

/// "a BLACK Digimon card with [Greymon] or [Garurumon] in its name".
fn black_greymon_or_garurumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Black)
        && (query::NAME_CONTAINS_GREYMON.matches(&d) || query::NAME_CONTAINS_GARURUMON.matches(&d))
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "1 of your OTHER Digimon" that can actually digivolve into SOME eligible hand target (so the
    // grant is offered only when payable). Build the (source, hand_index) pairs.
    let eligible_sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|host| {
            !normal_hand_digivolution_candidates(
                ctx,
                host.clone(),
                Payment::PrintedCost { discount: 2 },
                black_greymon_or_garurumon,
            )
            .is_empty()
        })
        .collect();
    if eligible_sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let compatible: Vec<_> = eligible_sources
            .iter()
            .flat_map(|source| {
                normal_hand_digivolution_candidates(
                    ctx,
                    source.clone(),
                    Payment::PrintedCost { discount: 2 },
                    black_greymon_or_garurumon,
                )
                .into_iter()
                .map(|(index, _)| index)
                .collect::<Vec<_>>()
                .into_iter()
                .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &compatible,
            &DV_TARGET_PICK,
            &DV_SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt15_060::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][OPT]` (self): ＜De-Digivolve 1＞ 1 opponent Digimon.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-060",
    name: "オメカモン",
    revealed_also_named: &["オメガモン"], // Q2543 — reveal-scoped, NOT `also_named`
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::X_ANTIBODY],
    properties: &[Property::Blocker],
    // DigiXros -1: [Agumon]/[Greymon] × [Gabumon]/[Garurumon] (Q2544) — two name-OR slots (each max 1),
    // each placed material reduces the play cost by 1.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["アグモン", "グレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ガブモン", "ガルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】［ターンに1回］相手のデジモン1体を≪退化1≫。",
                "【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If it's your turn, 1 of your other Digimon may digivolve into a black Digimon card with [Greymon] or [Garurumon] in its name in your hand with the digivolution cost reduced by 2.",
                "【登場時】自分のターンなら、他の自分のデジモン1体を、手札の名称に「グレイモン」/「ガルルモン」を含む黒のデジモンカードに支払う進化コスト-2で進化できる。",
                "【登場時】若是我方回合，我方1隻其他的數碼寶貝可耗費進化消耗值-2進化成手牌中名稱包含「暴龍獸」/「加魯魯獸」的黑色數碼寶貝卡。",
                "【登场时】若是我方的回合，则可以将我方的另1只数码宝贝，以需支付的进化费用-2进化成手牌中的名称中包含“暴龙兽”/“加鲁鲁兽”的黑色数码宝贝卡牌。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black [Greymon]-name Digimon in hand whose line accepts a Lv.4 source.
    static BLACK_GREYMON: CardDef = CardDef {
        number: "T-BG",
        name: "Blackグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: another friendly Digimon digivolves into a black [Greymon] in hand for cost −2.
    #[test]
    fn on_play_grants_discounted_digivolve() {
        let reg = Registry::new(vec![&CARD, &BLACK_GREYMON, &SRC4, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6; // enough for the reduced cost (4 − 2 = 2)
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-060".into(), "T-BG".into()];
        g.players[0].battle.push(inst(1, &["T-S4"])); // another friendly Lv.4 source
        g.players[0].deck = vec!["T-OB".into()]; // §8-1-3 draw source
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // source = iid 1
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the black Greymon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-BG"),
            "the source digivolved into BlackGreymon"
        );
        // cost-4 line reduced by 2 = 2 paid (plus Omekamon's own play cost 5 was paid separately).
        assert!(
            c.memory < mem_before,
            "memory was spent on the reduced digivolve"
        );
    }

    // inherited [When Attacking][OPT] ＜De-Digivolve 1＞.
    #[test]
    fn inherited_when_attacking_dedigivolves() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // Omekamon buried under a top so its inherited [When Attacking] is live.
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_TOP, &TOP]);
        g.players[0].battle.push(inst(1, &["BT15-060", "T-TOP"]));
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.4 over Lv.3 base
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(
            opp.stack().len(),
            1,
            "the inherited ＜De-Digivolve 1＞ peeled the opponent's top"
        );
    }

    #[test]
    fn has_blocker_x_antibody_and_digixros() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
        // DigiXros -1: two name-OR slots ([Agumon]/[Greymon] × [Gabumon]/[Garurumon]).
        assert_eq!(CARD.digixros.len(), 1);
        let mats = CARD.digixros[0].materials;
        assert_eq!(mats.len(), 2);
        assert!(matches!(
            mats[0].name,
            NameRequirement::Exact(["アグモン", "グレイモン"])
        ));
        assert!(matches!(
            mats[1].name,
            NameRequirement::Exact(["ガブモン", "ガルルモン"])
        ));
    }

    // DigiXros -1: place [Agumon] (from hand) + [Garurumon] (from hand) under Omekamon → play cost
    // 5 reduced by 2 (1 per material) = 3; both become digivolution cards.
    #[test]
    fn digixros_name_or_slots_play() {
        static AGUMON: CardDef = CardDef {
            number: "T-AGU",
            name: "アグモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static GARURUMON: CardDef = CardDef {
            number: "T-GAR",
            name: "ガルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AGUMON, &GARURUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // hand: Omekamon + the two name-OR materials.
        g.players[0].hand = vec!["BT15-060".into(), "T-AGU".into(), "T-GAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0, // Omekamon
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let omeka = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT15-060"))
            .expect("Omekamon DigiXrosed onto the field");
        assert_eq!(
            omeka.stack().len(),
            3,
            "[Agumon] + [Garurumon] placed as digivolution cards"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "play cost 5 − 2 (DigiXros -1 ×2) = 3 paid (5 → 2)"
        );
    }
}
