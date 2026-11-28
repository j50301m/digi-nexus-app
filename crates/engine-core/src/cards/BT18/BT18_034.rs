//! BT18-034 Lucemon（ルーチェモン） — Digimon / Yellow / Lv.3 / DP 10000 / play 10 / Rookie / Vaccine / [Angel].
//! [Special Digivolution Condition] [Digivolve] [Cupimon]: Cost 5
//! [Effect] [Start of Your Main Phase] [On Play] By trashing 1 card in your hand, your opponent may
//!   trash their top security card. If this effect didn't trash, ＜Recovery +1 ≪Deck≫＞.
//!   [End of Your Turn] [Once Per Turn] By placing 1 of your level 6 Digimon as the top security card,
//!   this Digimon may digivolve into [Lucemon: Chaos Mode] in your trash without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q2956 — "if this effect didn't trash" gives ＜Recovery＞ when the opponent does NOT trash a card from
//!     "your opponent may trash their top security card".
//!   Q4999 — the `[End of Your Turn]` may digivolve into a BT7-111 [Lucemon: Chaos Mode] in trash (both
//!     printings are valid by name — name-CONTAINS, alias-aware).

use crate::card_query::catalog::bt18_034 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_034::CHAOS_COST_PICK;
use crate::decision::prompt::catalog::bt18_034::CHAOS_GATE;
use crate::decision::prompt::catalog::bt18_034::CHAOS_PICK;
use crate::decision::prompt::catalog::bt18_034::OPP_TRASH_GATE;
use crate::decision::prompt::catalog::bt18_034::TRASH_HAND_GATE;
use crate::decision::prompt::catalog::bt18_034::TRASH_HAND_PICK;

static START_MAIN_OR_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand_len = ctx.game.own_hand().len();
        if hand_len == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_HAND_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_HAND_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let opp = 1 - p;

            // The opponent chooses blind; their answer does not prove that trash succeeded.
            if ctx.game.security_len(opp) > 0 && ctx.pick_yesno_for_prompt(opp, &OPP_TRASH_GATE)? {
                Ok(Outcome::then_sequence(
                    vec![Op::TrashSecurityTop { player: opp, n: 1 }],
                    move |_, applied| {
                        Ok(if applied.count(0) > 0 {
                            Outcome::Nothing
                        } else {
                            Outcome::Sequence(vec![Op::ToSecurityFromDeck { player: p, n: 1 }])
                        })
                    },
                ))
            } else {
                Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                    player: p,
                    n: 1,
                }]))
            }
        }),
    }),
};

static END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some() && ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&CHAOS_GATE),
        payment: CostPlan::One(CostPart::FieldToSecurity {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon().min_level(6).max_level(6))
                },
                prompt: &CHAOS_COST_PICK,
                auto_single: false,
            },
            top: true,
            face_up: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            {
                let cands: Vec<(usize, CardId)> = ctx
                    .effect_digivolve_candidates(
                        &me,
                        CardZone::Trash,
                        &crate::effect_evolution::catalog::bt18_034::RESPECT.mode(),
                        LineScope::PrintedRequirements,
                        None,
                        &|d| {
                            d.printed_card_type() == CardType::Digimon
                                && query::NAME_EXACT_LUCEMON_CHAOS_MODE.matches(&d)
                        },
                    )
                    .into_iter()
                    .filter_map(|i| {
                        ctx.game
                            .trash(ctx.controller)
                            .get(i)
                            .map(|c| (i, c.clone()))
                    })
                    .collect();
                if cands.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                let opts = cands.iter().map(|(_, c)| c.clone()).collect();
                let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &CHAOS_PICK)?.first()
                else {
                    return Ok(Outcome::Nothing);
                };
                let Some(&(trash_index, _)) = cands.get(pos) else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
                    controller: ctx.controller,
                    target: me,
                    trash_index,
                    payment: Payment::WithoutPaying,
                    requirements: crate::effect_evolution::catalog::bt18_034::RESPECT.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-034",
    name: "ルーチェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        // [Special Digivolution Condition] [Digivolve][Cupimon]: Cost 5 (name-exact, alias-aware).
        DigivolveReq {
            cost: 5,
            name_exact: Some("キュピモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] By trashing 1 card in your hand, your opponent may trash their top security card. If this effect didn't trash, ＜Recovery +1 ≪Deck≫＞.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札1枚を破棄することで、相手は自身のセキュリティを上から1枚破棄できる。この効果で破棄しなかったなら、≪リカバリー+1《デッキ》≫。",
                "【我方主要階段開始時】【登場時】廢除我方手牌1張，對方可從自身安全區最上面廢除1張卡片。若以此效果沒有廢除，《復活+1《卡組》》。",
                "【我方的主要阶段开始时】【登场时】可丢弃我方的1张手牌，且对方可以丢弃其安防区最上方的1张卡牌。若通过此效果没有丢弃，则《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By placing 1 of your level 6 Digimon as the top security card, this Digimon may digivolve into [Lucemon: Chaos Mode] in your trash without paying the cost.",
                "【自分のターン終了時】[ターンに1回]Lv.6の自分のデジモン1体をセキュリティの上に置くことで、このデジモンをトラッシュの「ルーチェモン：フォールダウンモード」にコストを支払わずに進化できる。",
                "【我方回合結束時】［每回合1次］將我方1隻Lv.6的數碼寶貝放置在安全區上面，此數碼寶貝不需耗費消耗值即可進化成廢卡區中的「光明獸：墮落形態」。",
                "【我方的回合结束时】[每回合1次]可将我方1只Lv.6的数码宝贝置于安防区最上方，并可以不支付费用将此数码宝贝进化成废弃区中的“光明兽：堕落形态”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_OR_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_OR_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_TURN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CHAOS: CardDef = CardDef {
        number: "T-CHAOS",
        name: "ルーチェモン：フォールダウンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            // accepts a Lucemon (yellow Lv.3) source.
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Big6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn sec(card: &str) -> SecCard {
        SecCard::down((card.to_string()).into())
    }

    // [On Play]: trash a hand card; the opponent DECLINES → ＜Recovery +1＞ (deck top → your security).
    #[test]
    fn on_play_opponent_declines_gives_recovery() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Lucemon played from hand (the [On Play] half).
        g.players[0].hand = vec!["BT18-034".into(), "T-PLN".into()]; // a spare card to trash
        g.players[0].deck = vec!["T-PLN".into()]; // the ＜Recovery＞ card
        g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
        let p0_sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut opp_saw_a_card_list = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            // §3-7-2 / §3-1-2-2-1: the opponent is asked a question, never shown their own
            // security stack's content or order.
            opp_saw_a_card_list |= d.chooser == 1
                && matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { .. });
            r = match d.kind.selection_kind().clone() {
                // The opponent's own yes/no (chooser p1) — they DECLINE.
                DecisionKind::YesNo | DecisionKind::Confirm if d.chooser == 1 => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into trashing a hand card
                // Which hand card to trash (chooser p0).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !opp_saw_a_card_list,
            "§3-1-2-2-1: the opponent's security stack was listed to them"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "opponent declined → their security untouched"
        );
        assert_eq!(
            c.players[0].security.len(),
            p0_sec_before + 1,
            "＜Recovery +1＞ added a card to your security (opponent didn't trash)"
        );
    }

    // The two yes/no windows this effect opens are titled by WHOSE decision they are: the
    // controller's §15-7 cost really is a switch on the effect, the opponent's is not — the
    // effect resolves either way and they only pick which half lands on them.
    #[test]
    fn the_opponents_yesno_is_not_titled_as_an_activation() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-034".into(), "T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into()];
        g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut yesno_intents: Vec<(Pid, PickIntent)> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. }) {
                yesno_intents.push((d.chooser, d.prompt.intent));
            }
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (d.chooser == 1)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm if d.chooser == 1 => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            yesno_intents,
            vec![
                (0, PickIntent::MayActivate),
                (1, PickIntent::AnswerOpponentEffect)
            ],
            "the opponent's window must not be titled \"Activate this effect?\""
        );
    }

    // The opponent picks blind (§3-7-2 / §3-1-2-2-1 keep the stack out of both players' sight), so
    // the prompt is the only place they can learn what declining costs them. Q2956: declining gives
    // the CONTROLLER ＜Recovery +1 ≪Deck≫＞.
    #[test]
    fn the_opponents_prompt_names_what_declining_costs_them() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-034".into(), "T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into()];
        g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut opp_label: Option<PromptText> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.chooser == 1 && d.kind == DecisionKind::YesNo {
                opp_label = d.prompt.label.clone();
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm if d.chooser == 1 => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let l = opp_label.expect("the opponent's yes/no carries a card-authored prompt");
        for (lang, text, needle) in [
            ("en", l.en.as_ref(), "＜Recovery"),
            ("ja", l.ja.as_ref(), "リカバリー"),
            ("zh-Hant", l.zh_hant.as_ref(), "復活"),
            ("zh-Hans", l.zh_hans.as_ref(), "恢复"),
        ] {
            assert!(
                text.contains(needle),
                "{lang} prompt does not say what declining costs: {text}"
            );
        }
    }

    // effect[0] [Start of Your Main Phase]: same body, driven via the phase transition into Main.
    #[test]
    fn start_main_opponent_declines_gives_recovery() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase will cross into Main
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-034"])); // Lucemon already on the field
        g.players[0].hand = vec!["T-PLN".into()]; // a spare card to trash
        g.players[0].deck = vec!["T-PLN".into()]; // the ＜Recovery＞ card
        g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
        let p0_sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // The opponent's own yes/no (chooser p1) — they DECLINE.
                DecisionKind::YesNo | DecisionKind::Confirm if d.chooser == 1 => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "opponent declined → their security untouched"
        );
        assert_eq!(
            c.players[0].security.len(),
            p0_sec_before + 1,
            "＜Recovery +1＞ added a card to your security (opponent didn't trash)"
        );
    }

    // [On Play]: the opponent CHOOSES to trash their top security → no ＜Recovery＞.
    #[test]
    fn on_play_opponent_trashes_no_recovery() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-034".into(), "T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into()];
        g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
        let p0_sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // The opponent's own yes/no (chooser p1) — they ACCEPT, so their top is trashed.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opponent trashed their top security card"
        );
        assert_eq!(
            c.players[0].security.len(),
            p0_sec_before,
            "no ＜Recovery＞ (opponent trashed)"
        );
    }

    // §15-7-5: no [Lucemon: Chaos Mode] anywhere = the benefit is empty, which does not withhold the
    // cost's gate — the Lv.6 is really placed and no "processing condition unmet" is reported.
    #[test]
    fn the_chaos_gate_is_offered_with_no_chaos_mode_in_the_trash() {
        let reg = Registry::new(vec![&CARD, &LV6, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-034"]));
        g.players[0].battle.push(inst(2, &["T-L6"])); // the cost material, carrying nothing under it
        g.players[0].deck = vec!["T-PLN".into()];
        // The trash holds no [Lucemon: Chaos Mode] to digivolve into.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&CHAOS_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&CHAOS_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the chaos gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-L6"),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [End of Your Turn]: place a Lv.6 as top security → digivolve Lucemon into Chaos Mode in trash free.
    #[test]
    fn end_of_turn_digivolves_into_chaos_mode() {
        for evolve in [false, true] {
            let reg = Registry::new(vec![&CARD, &CHAOS, &LV6, &PLAIN]);
            let mut g = Game::new();
            g.turn = 0; // [End of Your Turn] for p0
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = -5; // p0-signed: memory on opponent side → the turn ends on AdvancePhase
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT18-034"])); // Lucemon to digivolve
            g.players[0].battle.push(inst(2, &["T-CHAOS", "T-L6"])); // The cost supplies the only Chaos Mode.
            g.players[0].deck = vec!["T-PLN".into()]; // §8-1-3 digivolve draw
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    DecisionKind::ChooseCards { min, options, .. } => {
                        assert_eq!(min, 0);
                        assert_eq!(options, vec![CHAOS.number.to_string()]);
                        assert!(
                            e.game().players[0]
                                .security
                                .iter()
                                .any(|c| c.card == LV6.number)
                        );
                        e.answer_choice(Answer::Indices(if evolve { vec![0] } else { vec![] }))
                    }
                    // Resolve pending effects in queue order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            let luce = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("ルーチェモン");
            assert_eq!(
                luce.stack_top().map(String::as_str),
                Some(if evolve { "T-CHAOS" } else { "BT18-034" }),
                "Lucemon digivolved into [Lucemon: Chaos Mode] from the trash"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(c.memory, -5);
            assert_eq!(c.players[0].deck.len(), usize::from(!evolve));
            // The Lv.6 cost material was placed on top of p0's security.
            assert!(
                c.players[0].security.iter().any(|s| s.card == "T-L6"),
                "the Lv.6 was placed as the top security card (cost)"
            );
        }
    }
}
