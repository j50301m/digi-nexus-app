//! BT22-041 Kentaurosmon（スレイプモン） — Digimon / Yellow / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Holy Warrior][Royal Knight][CS].
//! Digivolve: Yellow Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] [Chirinmon]/Lv.5
//!   w/[CS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if there are 6 or fewer total cards in both players' security
//!     stacks, reduce the play cost by 6.
//!   ＜Blocker＞ ＜Barrier＞
//!   [On Play] [When Digivolving] You may place 1 yellow card from your hand as your top security card.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, by trashing your top security card, it
//!     unsuspends.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §3-1-3-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_041::PLACE_GATE;
use crate::decision::prompt::catalog::bt22_041::PLACE_PICK;
use crate::decision::prompt::catalog::bt22_041::UNSUSPEND_GATE;

/// Total cards across BOTH players' security stacks.
fn total_security(ctx: &Ctx) -> usize {
    (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum()
}

/// `When::WouldBePlayed`: if ≤6 total security across both stacks, reduce this card's play cost by 6.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT22-041" || total_security(ctx) > 6 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(6)))
}

/// `[On Play]/[When Digivolving]`: you may place 1 yellow HAND card as your top security card.
fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_colors().contains(&Color::Yellow))
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index,
                bottom: false,
                face_up: false,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::WhenSuspended` (self): by trashing your top security card, unsuspend.
const WHEN_SUSPENDS_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| m.iid == me) {
            return false; // "when THIS Digimon suspends"
        }

        if ctx.game.security_len(ctx.controller) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-041",
    name: "スレイプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("チィリンモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Blocker, Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may place 1 yellow card from your hand as your top security card.",
                "【登場時】【進化時】自分の手札から、黄のカード1枚をセキュリティの上に置ける。",
                "【登場時】【進化時】從我方手牌中，可將1張黃色卡片放置在安全區上面。",
                "【登场时】【进化时】可以从我方的手牌中，将1张黄色卡牌置于我方安防区的最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, by trashing your top security card, it unsuspends.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方安全區最上面廢除1張卡片，將此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there are 6 or fewer total cards in both players' security stacks, reduce the play cost by 6.",
                "このカードが登場するとき、お互いのセキュリティ合計が6枚以下なら、支払う登場コスト-6。",
                "這張卡片登場時，若雙方安全區卡片合計6張以下，耗費登場消耗值-6。",
                "当此卡牌将要登场时，若双方的安防卡牌合计不多于6张，则需支付的登场费用-6。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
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
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_SUSPENDS_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Barrier));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("チィリンモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(5) && r.cost == 3)
        );
    }

    // WouldBePlayed: with ≤6 total security, the play cost drops by 6 (12 → 6).
    #[test]
    fn play_cost_reduced_when_low_security() {
        let reg = Registry::new(vec![&CARD, &YEL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12; // full base cost available; the reduction should leave 6 behind
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-041".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 3]; // total 6 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the [On Play] place-security offer
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-041")),
            "Kentaurosmon played"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            6,
            "paid 6 (12 base - 6 reduction)"
        );
    }

    // [On Play] (effect index 1): accepting the gate places a yellow hand card as the top security card.
    #[test]
    fn on_play_places_yellow_card_as_security() {
        let reg = Registry::new(vec![&CARD, &YEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-041".into(), "T-YEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1);
        assert_eq!(c.players[0].security[0].card, "T-YEL");
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 2): same body, driven via a digivolve.
    #[test]
    fn when_digivolving_places_yellow_card_as_security() {
        let reg = Registry::new(vec![&CARD, &SRC5, &YEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // yellow Lv.5 source
        g.players[0].hand = vec!["BT22-041".into(), "T-YEL".into()];
        g.players[0].deck = vec!["T-YEL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1);
        assert_eq!(c.players[0].security[0].card, "T-YEL");
    }

    // A [Main] helper Option that suspends iid 1 (drives a real `Event::Suspended` broadcast).
    // Colourless so its §4-22 use colour requirement is trivially met (player 0's only field
    // Digimon is the yellow Kentaurosmon — a red option could not be used here).
    static SUS: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // [All Turns][OPT] WhenSuspended: trashing top security unsuspends Kentaurosmon.
    #[test]
    fn unsuspends_by_trashing_security() {
        let reg = Registry::new(vec![&CARD, &YEL, &FILL, &SUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 40;
        // A pre-existing unsuspended Kentaurosmon that we suspend via an opponent-independent effect.
        g.players[0].battle.push(inst(1, &["BT22-041"], false));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[0].hand = vec!["T-SUS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&UNSUSPEND_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&UNSUSPEND_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the unsuspend gate was offered on suspend");
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended"
        );
        assert!(
            c.players[0].security.is_empty(),
            "top security trashed as the cost"
        );
    }
}
