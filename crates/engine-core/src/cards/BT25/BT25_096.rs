//! BT25-096 Mirage Beast Knight（蜃気楼の獣騎士） — Option / Blue / use cost 5 / [DATA SQUAD].
//! [Effect]
//!   When this card would be used, by trashing the bottom face-down card from under any of your
//!     Tamers, reduce the use cost by 2.
//!   [Main] By placing 1 [Gaogamon] and 1 [MachGaogamon] from your trash as 1 of your [Gaomon]'s
//!     bottom digivolution cards, that Digimon may digivolve into [MirageGaogamon] in the hand,
//!     ignoring digivolution requirements and without paying the cost.
//! [Security] [Security] You may play 1 [Gaomon] or [Thomas H. Norstein] from your hand or trash
//!   without paying the cost. Then, add this card to the hand.
//! ja: このカードを使用するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、
//!   支払うコスト-2。【メイン】自分のトラッシュから、「ガオガモン」と「マッハガオガモン」1枚ずつを
//!   自分の「ガオモン」1体の進化元の下に置くことで、そのデジモンを手札の「ミラージュガオガモン」に
//!   進化条件を無視してコストを支払わず進化できる。
//!   【セキュリティ】自分の手札/トラッシュから、「ガオモン」/「トーマ・H・ノルシュタイン」1枚を
//!   コストを支払わず登場できる。その後、このカードを手札に加える。
//! Q&A: Q6456 — the [Main] "by" cost is ALL-OR-NOTHING: you can't place just one of the two named
//!   cards (§15-7-3 no partial payment) — the gate is offered only when BOTH names are in the
//!   trash (and a [Gaomon] host exists).

use crate::card_query::catalog::bt25_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_096::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt25_096::GAOGA_PICK;
use crate::decision::prompt::catalog::bt25_096::HOST_PICK;
use crate::decision::prompt::catalog::bt25_096::MACH_PICK;
use crate::decision::prompt::catalog::bt25_096::PLACE_GATE;
use crate::decision::prompt::catalog::bt25_096::SEC_PLAY_GATE;
use crate::decision::prompt::catalog::bt25_096::WOULD_USE_GATE;

/// The `[Security]` play pool: a card named exactly [Gaomon] or [Thomas H. Norstein]
/// (alias-aware, so an "also treated as" print qualifies).
fn gaomon_or_thomas(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || query::NAME_EXACT_1.matches(&d)
}

/// `[WouldUse]`: "by trashing the bottom face-down card from under any of your Tamers, reduce the
/// use cost by 2" — the shared §15-7 optional-cost helper, then the ReduceUseCost replacement.
static WOULD_USE_REDUCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&WOULD_USE_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReduceUseCost(2)),
});

/// `[Main]`: place 1 [Gaogamon] + 1 [MachGaogamon] from the trash under 1 of your [Gaomon]
/// (both-or-nothing, Q6456), then that Digimon may digivolve into a hand [MirageGaogamon]
/// (ignore-reqs, cost 0).
static MAIN_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |d| query::NAME_EXACT_GAOGAMON.matches(&d),
            prompt: &GAOGA_PICK,
            auto_single: false,
        },
        second: CostTrashCard {
            accept: |d| query::NAME_EXACT_3.matches(&d),
            prompt: &MACH_PICK,
            auto_single: false,
        },
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_1))
            },
            prompt: &HOST_PICK,
            auto_single: false,
        },
        host_first: true,
        include_self: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        {
            // "that Digimon MAY digivolve into [MirageGaogamon] in the hand, ignoring digivolution
            // requirements and without paying the cost" — a separate optional gate (§15-7: the
            // placement cost may be paid and the benefit still declined).
            let mirages: Vec<(usize, CardId)> = ctx
                .effect_digivolve_candidates(
                    &host,
                    CardZone::Hand,
                    &crate::effect_evolution::catalog::bt25_096::IGNORE_ALL.mode(),
                    LineScope::PrintedRequirements,
                    None,
                    &|d| query::NAME_EXACT_4.matches(&d),
                )
                .into_iter()
                .filter_map(|i| ctx.game.own_hand().get(i).cloned().map(|card| (i, card)))
                .collect();
            if mirages.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = mirages.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
                .first()
                .and_then(|&j| mirages.get(j))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: host,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt25_096::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }
    }),
});

/// `[Security]`: the optional gated free play, then UNCONDITIONALLY add this card to the hand.
fn security_play_then_return(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        gaomon_or_thomas,
        &SEC_PLAY_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(), // declined / no candidate — the return below still happens
    };
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-096",
    name: "蜃気楼の獣騎士",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By placing 1 [Gaogamon] and 1 [MachGaogamon] from your trash as 1 of your [Gaomon]'s bottom digivolution cards, that Digimon may digivolve into [MirageGaogamon] in the hand, ignoring digivolution requirements and without paying the cost.",
                "【メイン】自分のトラッシュから、「ガオガモン」と「マッハガオガモン」1枚ずつを自分の「ガオモン」1体の進化元の下に置くことで、そのデジモンを手札の「ミラージュガオガモン」に進化条件を無視してコストを支払わず進化できる。",
                "【主要】從我方廢卡區中，將「迦奧迦獸」和「音速迦奧迦獸」各1張放置在我方1隻「迦奧獸」的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「幻影迦奧迦獸」。",
                "【主要】可从我方的废弃区中，将1张“加奥加兽”和1张“音速加奥加兽”置于我方1只“加奥兽”的进化源最下方，并可以将该数码宝贝无视进化条件且不支付费用进化成手牌中的“幻影加奥加兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Gaomon] or [Thomas H. Norstein] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「ガオモン」/「トーマ・H・ノルシュタイン」1枚をコストを支払わず登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張「迦奧獸」/「托馬・H・諾史丁」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“加奥兽”/“托马・H・诺尔修坦”。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be used, by trashing the bottom face-down card from under any of your Tamers, reduce the use cost by 2.",
                "このカードを使用するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-2。",
                "使用這張卡片時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-2。",
                "当将要使用此卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::staged_incoming_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &WOULD_USE_REDUCE_STAGES,
        }),
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_PLACE_THEN_DIGIVOLVE_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_then_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAOMON: CardDef = CardDef {
        number: "T-GAO",
        name: "ガオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GAOGA: CardDef = CardDef {
        number: "T-GAOGA",
        name: "ガオガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MACH: CardDef = CardDef {
        number: "T-MACH",
        name: "マッハガオガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A digivolve line Gaomon can NEVER satisfy (Lv.5 blue: cost 3) — the ignore-reqs canary.
    static MIRAGE: CardDef = CardDef {
        number: "T-MIR",
        name: "ミラージュガオガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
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

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &GAOMON, &GAOGA, &MACH, &MIRAGE, &TAMER, &FILLER,
        ])
    }

    // Would-use + [Main] end to end: trash the Tamer's bottom stored card (use cost 5 → 3), place
    // both named cards under the [Gaomon], then the free ignore-reqs digivolve into the hand
    // [MirageGaogamon] (Lv.3 → Lv.6 — no printed line accepts it; the A7 op ignores reqs).
    #[test]
    fn would_use_reduces_and_main_places_then_digivolves() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GAO"]));
        let mut tamer = inst(2, &["T-TAM"]);
        tamer.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT25-096".into(), "T-MIR".into()];
        g.players[0].trash = vec!["T-GAOGA".into(), "T-MACH".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseDigimonMulti { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![options[0]]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
            };
        }
        let c = e.committed();
        // Would-use: the stored card was trashed and the use cost dropped 5 → 3.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored face-down card was trashed"
        );
        // Memory: 4 − 3 (reduced use cost) − 0 (free digivolve) = 1.
        assert_eq!(
            c.memory, 1,
            "use cost 5 reduced by 2; the digivolve was free"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec![
                "T-MACH".to_string(),
                "T-GAOGA".to_string(),
                "T-GAO".to_string(),
                "T-MIR".to_string()
            ],
            "both named cards under the bottom, then the ignore-reqs digivolve stacked on top"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT25-096"),
            "the used Option trashed"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|x| x == "T-GAOGA" || x == "T-MACH"),
            "the placed cards left the trash"
        );
    }

    // Q6456: with only ONE of the two named cards in the trash, the whole [Main] "by" is
    // unpayable — no gate, nothing placed.
    #[test]
    fn main_all_or_nothing_needs_both_names() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GAO"]));
        g.players[0].hand = vec!["BT25-096".into(), "T-MIR".into()];
        g.players[0].trash = vec!["T-GAOGA".into()]; // no [MachGaogamon]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-GAO".to_string()],
            "nothing placed (Q6456)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MIR"),
            "no digivolve either"
        );
    }

    // [Security]: plays the trash [Gaomon] for free, and the revealed card itself is added to the
    // hand (not trashed) — the return happens even though the play was taken.
    #[test]
    fn security_plays_gaomon_and_returns_self_to_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].trash = vec!["T-GAO".into()];
        g.players[1].security = vec![SecCard::down(("BT25-096".to_string()).into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAO")),
            "the defender played the [Gaomon] from the trash for free"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT25-096"),
            "the revealed card was added to the hand"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT25-096"),
            "not trashed"
        );
    }
}
