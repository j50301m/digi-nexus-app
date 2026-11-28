//! EX10-037 Impmon（インプモン） — Digimon / Purple / Lv.3 / DP 2000 / play 4 / Rookie / Virus / [Evil].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   When this card is trashed from the deck, you may delete 1 of your opponent's level 4 or lower
//!     Digimon.
//!   [Start of Your Main Phase] Trash the top 2 cards of your deck.
//! [Inherited]
//!   [Your Turn] For every 10 cards in your trash, this Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5116.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_037::DELETE_GATE;
use crate::decision::prompt::catalog::ex10_037::DELETE_PICK;

/// effect[0] `When::WhenTrashedFromDeck` (`ActiveAt::Deck`): you may delete 1 opponent Lv.4-or-lower
/// Digimon.
fn when_milled_may_delete(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// effect[1] `[Start of Your Main Phase]`: trash the top 2 cards of your deck.
fn start_of_main_trash2(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 2,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "EX10-037",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Trash the top 2 cards of your deck.",
                "【自分のメインフェイズ開始時】自分のデッキの上から2枚破棄する。",
                "【我方主要階段開始時】從我方卡組最上面廢除2張卡片。",
                "【我方的主要阶段开始时】丢弃我方卡组最上方的2张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "before-timing-header",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the deck, you may delete 1 of your opponent's level 4 or lower Digimon.",
                "このカードがデッキから破棄されたとき、Lv.4以下の相手のデジモン1体を消滅できる。",
                "這張卡片從卡組中被廢除時，可以消滅對方1隻Lv.4以下的數碼寶貝。",
                "当此卡牌从卡组中被丢弃时，可以消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_milled_may_delete(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_trash2(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| pctx.trash_count(pctx.controller).tens().nonzero(),
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE2: CardDef = CardDef {
        number: "T-B2",
        name: "Base2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::InTraining,
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A p1 Digimon whose [Main] trashes the top card of p0's deck (drives WhenTrashedFromDeck on Impmon).
    static MILLER: CardDef = CardDef {
        number: "T-MILL",
        name: "Millermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashTopDeck { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 0);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"小悪魔型")
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenTrashedFromDeck && e.active_at == ActiveAt::Deck)
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::StartOf(Phase::Main))
        );
        assert_eq!(CARD.persistent.len(), 1);
    }

    // Inherited [Your Turn]: +1000 DP per 10 cards in the controller's trash (20 → +2000).
    #[test]
    fn inherited_dp_scales_with_trash() {
        let reg = Registry::new(vec![&CARD, &BASE2, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 100;
        // Impmon buried under a Lv.4 top; the top's base DP + Impmon's inherited grant.
        g.players[0].battle.push(inst(1, &["EX10-037", "T-F4"])); // T-F4 base DP 4000 (red top, ok)
        g.players[0].trash = vec!["T-B2".into(); 20]; // 20 cards → +2000
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 2000,
            "+1000 per 10 in trash"
        );
        // Below the threshold: 9 cards → no bonus.
        g.players[0].trash = vec!["T-B2".into(); 9];
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no bonus below 10 in trash"
        );
    }

    // Inherited grant is dormant on the opponent's turn ([Your Turn]).
    #[test]
    fn inherited_dp_dormant_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FOE4]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(inst(1, &["EX10-037", "T-F4"]));
        g.players[0].trash = vec!["T-F4".into(); 20];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no DP bonus on the opponent's turn"
        );
    }

    // "When this card is trashed from the deck": Impmon milled → may delete an opponent Lv.4 Digimon.
    #[test]
    fn milled_impmon_deletes_opponent_le4() {
        let reg = Registry::new(vec![&CARD, &FOE4, &FOE5, &MILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acting
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(9, &["T-MILL"])); // p1 miller
        g.players[0].deck = vec!["EX10-037".into()]; // Impmon is the top card p1 will trash
        g.players[0].battle.push(inst(2, &["T-F4"])); // p0's own Lv.4 — NOT a target (opp only)
        g.players[1].battle.push(inst(10, &["T-F4"])); // an opponent Lv.4 (from p0's POV = p1)
        g.players[1].battle.push(inst(11, &["T-F5"])); // an opponent Lv.5 (out of range)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX10-037"),
            "Impmon was milled to the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Lv.4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 (out of range) survived"
        );
    }

    // box #1 [Start of Your Main Phase] (real drive): trash the top 2 cards of your deck.
    #[test]
    fn start_of_main_real_trashes_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 4;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-037"]));
        g.players[0].deck = vec!["EX10-037".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "the top 2 cards were trashed");
        assert_eq!(c.players[0].trash.len(), 2);
    }

    // [Start of Your Main Phase]: trash the top 2 cards of your deck (direct-run assert).
    #[test]
    fn start_of_main_trashes_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-037"]));
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-037".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &no,
            0,
        );
        match start_of_main_trash2(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::TrashTopDeck { player: 0, n: 2 })),
                "trashes the top 2 of the controller's deck, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
