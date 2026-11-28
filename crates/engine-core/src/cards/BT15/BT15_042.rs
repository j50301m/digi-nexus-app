//! BT15-042 Magnadramon（ホーリードラモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 11 / digivolve Yellow 3 from
//!   Lv.5 / Mega / Vaccine / [Holy Dragon]/[Four Great Dragons].
//! [Effect]
//!   [On Play] [When Digivolving] By trashing the top or bottom card of your security stack, 1 of your
//!     opponent's Digimon gets -9000 DP until the end of their turn.
//!   [All Turns] [Once Per Turn] When a card is removed from your security stack, if you have 3 or
//!     fewer security cards, you may place 1 yellow card from your hand at the top or bottom of your
//!     security stack.
//! [Inherited] (none)
//! [Security] (none)
//!
//! NB: the card dump garbles the digivolve colour ("red"); the official Q&A tool gives "Yellow 3 from
//!   Lv.5", which is authoritative — a mono-yellow Mega digivolves from a Yellow Lv.5.
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same run, §15-7-2): the optional cost "trash the
//!   top OR bottom card of your security stack" → 1 opponent Digimon -9000 DP until the end of their
//!   turn. Labeled yes/no gate (offered whenever there is a security card to trash — §15-7-5: an
//!   opponent with no Digimon does not withhold it), a top-vs-
//!   bottom end pick (skipped at 1 security card), the cost trash, then the target pick.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_042::COST_END_PICK;
use crate::decision::prompt::catalog::bt15_042::COST_GATE;
use crate::decision::prompt::catalog::bt15_042::MODE_BOTTOM;
use crate::decision::prompt::catalog::bt15_042::MODE_TOP;
use crate::decision::prompt::catalog::bt15_042::PLACE_END_PICK;
use crate::decision::prompt::catalog::bt15_042::PLACE_GATE;
use crate::decision::prompt::catalog::bt15_042::TARGET_PICK;

/// A yellow card (any card type — "1 yellow card"; a 2-colour card including yellow qualifies).
fn yellow_card(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Yellow)
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
        may_decline: false,
        prompt: &COST_END_PICK,
        top_label: &MODE_TOP,
        bottom_label: &MODE_BOTTOM,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: the target is chosen only once the cost was actually paid.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -9000,
            duration: common::until_their_turn_end(ctx),
        }]))
    }),
});

fn on_security_removed_place(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack" only
    }
    // "if you have 3 or fewer security cards" — read the live (post-removal) count.
    let player = ctx.controller;
    let sec_len = ctx.game.security_len(player);
    if sec_len > 3 {
        return Ok(Outcome::Nothing);
    }
    // "you may place 1 yellow card from your hand at the top or bottom of your security stack."
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let cards: Vec<_> = cands.iter().map(|(_, card)| card.clone()).collect();
        let Some((choice, mode)) = ctx.pick_action_cards_prompt(
            &cards,
            CardZone::Hand,
            &[&MODE_TOP, &MODE_BOTTOM],
            &PLACE_END_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, _)) = cands.get(choice) else {
            return Ok(Outcome::Nothing);
        };
        let bottom = mode == 1;
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardOnSecurityTopFacedown {
                player,
                index: hand_index,
                bottom,
                face_up: false,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-042",
    name: "ホーリードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing the top or bottom card of your security stack, 1 of your opponent's Digimon gets -9000 DP until the end of their turn.",
                "【登場時】【進化時】自分のセキュリティを上か下から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-9000。",
                "【登場時】【進化時】從我方安全區上面或下面廢除1張卡片，在對方回合結束前，對方1隻數碼寶貝的DP值-9000。",
                "【登场时】【进化时】可丢弃我方安防区最上方或最下方的1张卡牌，直到对方的回合结束为止，对方1只数码宝贝的DP-9000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is removed from your security stack, if you have 3 or fewer security cards, you may place 1 yellow card from your hand at the top or bottom of your security stack.",
                "【お互いのターン】［ターンに1回］自分のセキュリティが減ったとき、自分のセキュリティが3枚以下なら、自分の手札から、黄のカード1枚を自分のセキュリティの上か下に置ける。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，若我方安全區卡片在3張以下，從我方手牌中，1張黃色卡片可以放置在安全區的上面或下面。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，若我方持有的安防卡牌不多于3张，则可以从我方的手牌中，将1张黄色卡牌置于我方的安防区最上方或最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static Y_HAND: CardDef = CardDef {
        number: "T-YH",
        name: "Yellowhand",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [When Digivolving]: trash top security → opp -9000; the removal (≤3 after) then lets the
    // [All Turns] place a yellow card from hand on security.
    #[test]
    fn when_digivolving_trashes_security_debuffs_then_places() {
        let reg = Registry::new(vec![&CARD, &Y5, &OPP_D, &Y_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"])); // a Yellow Lv.5 source
        g.players[0].hand = vec!["BT15-042".into(), "T-YH".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        // 3 security → after the trash 2 (≤3) → may place a yellow card from hand.
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // 15000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP / TOP
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])), // the yellow hand card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 9), 6000, "15000 - 9000");
        // Trashed 1 (3→2) then placed 1 from hand (2→3).
        assert_eq!(
            c.players[0].security.len(),
            3,
            "the [All Turns] placed a yellow card back"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-YH"),
            "the yellow card from hand is on security"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YH"),
            "left the hand"
        );
    }

    // [On Play]: trash top security → opp -9000; the removal (≤3 after) then lets the
    // [All Turns] place a yellow card from hand on security.
    #[test]
    fn on_play_trashes_security_debuffs_then_places() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &Y_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-042".into(), "T-YH".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // 15000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 9), 6000, "15000 - 9000");
        assert_eq!(
            c.players[0].security.len(),
            3,
            "the [All Turns] placed a yellow card back"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-YH"),
            "the yellow card from hand is on security"
        );
    }

    // §15-7-5: the security-trash cost is payable, so the gate is offered with no opponent Digimon
    // to debuff — the security card is really trashed and the debuff half finds nothing.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &Y_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-042".into()];
        // 5 security so the [All Turns] place box (≤3) stays quiet and the count is easy to read.
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 5];
        // the opponent controls no Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "a security card exists, so the cost is payable and the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            4,
            "the security card really was trashed (5 → 4)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // No security → the [When Digivolving] cost is unpayable: no debuff.
    #[test]
    fn no_security_no_debuff() {
        let reg = Registry::new(vec![&CARD, &Y5, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"]));
        g.players[0].hand = vec!["BT15-042".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            15000,
            "no debuff (cost unpayable)"
        );
    }
}
