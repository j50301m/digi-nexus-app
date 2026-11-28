//! BT15-034 Salamon（プロットモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2
//! Traits: Mammal · Form Rookie · Attribute Vaccine
//! [Effect]
//!   [Start of Your Main Phase] If you have 3 or more security cards, you may add the top card of
//!     your security stack to the hand. If you have 2 or fewer, you may place 1 yellow Digimon card
//!     with the [Vaccine] trait from your hand at the top or bottom of your security stack.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When a card is removed from your security stack, 1 of your
//!     opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q2515 — the two clauses are SEQUENTIAL "if … if …", each evaluated on the LIVE security
//!   count at its own moment (NOT a start-of-phase snapshot, NOT mutually exclusive). With exactly 3
//!   security, the FIRST clause (≥3) lets you add the top to hand, dropping to 2; the SECOND clause
//!   ("2 or fewer") then ALSO activates because the count is now 2. So both must be checked in order.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_034::ADD_GATE;
use crate::decision::prompt::catalog::bt15_034::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt15_034::END_PICK;
use crate::decision::prompt::catalog::bt15_034::MODE_BOTTOM;
use crate::decision::prompt::catalog::bt15_034::MODE_TOP;
use crate::decision::prompt::catalog::bt15_034::PLACE_PICK;

/// A yellow Digimon card with the [Vaccine] trait — and §2-3-2 makes the [Vaccine] attribute cell a trait, so
/// the printed "[Vaccine] trait" wording reads the §2-3-2 attribute cell, which IS a trait.
fn yellow_vaccine_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Yellow)
        && crate::card_query::catalog::bt15_034::TRAIT_EXACT_1.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sec_len = ctx.game.security_len(p);
    let mut ops: Vec<Op> = Vec::new();
    // Clause 1: "If you have 3 or more security cards, you may add the top card to the hand."
    if sec_len >= 3 && ctx.pick_yesno_prompt(&ADD_GATE)? {
        // Top = the `Vec` tail (the §13 check side).
        let top = sec_len - 1;
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![top],
        });
    }
    if ops.is_empty() {
        return place_if_two_or_fewer(ctx); // clause 1 did nothing — an empty step 1 is just step 2
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        place_if_two_or_fewer(ctx)
    }))
}

/// Clause 2: "If you have 2 or fewer, you may place 1 yellow [Vaccine] Digimon from your hand at the
/// top or bottom of your security stack." Q2515: evaluated on the LIVE count at its own moment —
/// which,, is the count clause 1 really left rather than `sec_len` minus an add that
/// had only been asked for.
fn place_if_two_or_fewer(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) > 2 {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_vaccine_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&choice) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(hand_index, _)) = cands.get(choice) else {
        return Ok(Outcome::Nothing);
    };
    let bottom = ctx.pick_mode_prompt(&[&MODE_TOP, &MODE_BOTTOM], &END_PICK)? == 1;
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: p,
            index: hand_index,
            bottom,
            face_up: false,
        },
    ]))
}

fn inherited_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack" only
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-034",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is removed from your security stack, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【お互いのターン】［ターンに1回］自分のセキュリティが減ったとき、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have 3 or more security cards, you may add the top card of your security stack to the hand. If you have 2 or fewer, you may place 1 yellow Digimon card with the [Vaccine] trait from your hand at the top or bottom of your security stack.",
                "【自分のメインフェイズ開始時】自分のセキュリティが3枚以上なら、自分のセキュリティを上から1枚手札に加えられる。自分のセキュリティが2枚以下なら、自分の手札から、特徴に「ワクチン種」を持つ黄のデジモンカード1枚をセキュリティの上か下に置ける。",
                "【我方主要階段開始時】若我方安全區卡片有3張以上，可以從我方安全區最上面將1張卡片加入手牌。若我方安全區卡片在2張以下，從我方手牌中，1張擁有「疫苗種」特徵的黃色數碼寶貝卡可以放置在安全區的上面或下面。",
                "【我方的主要阶段开始时】若我方持有3张或更多安防卡牌，则可以将我方安防区最上方的1张卡牌加入手牌。若我方持有的安防卡牌不多于2张，则可以从我方的手牌中，将1张拥有“疫苗种”特征的黄色数码宝贝卡牌置于安防区最上方或最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YV_HAND: CardDef = CardDef {
        number: "T-YV",
        name: "Yellowvac",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase], ≥3 security: add the top of security to hand.
    #[test]
    fn start_of_main_adds_top_to_hand_with_three_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires Start-of-Main
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-034"]));
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()), // tail = top
        ];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "top of security removed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TOP"),
            "the top card went to hand"
        );
    }

    // Q2515: exactly 3 security — take the top to hand (→2), THEN the "2 or fewer" clause also
    // fires, placing a yellow [Vaccine] from hand on security.
    #[test]
    fn exactly_three_both_clauses_fire() {
        let reg = Registry::new(vec![&CARD, &YV_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-034"]));
        g.players[0].hand = vec!["T-YV".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // Started at 3, removed the top to hand (→2), placed 1 from hand (→3 again).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TOP"),
            "top went to hand (clause 1)"
        );
        assert_eq!(
            c.players[0].security.len(),
            3,
            "clause 2 placed a card back (Q2515)"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-YV"),
            "the yellow [Vaccine] from hand was placed on security"
        );
    }

    // [Start of Your Main Phase], ≤2 security: place a yellow [Vaccine] Digimon from hand at the
    // bottom of security.
    #[test]
    fn start_of_main_places_from_hand_with_two_security() {
        let reg = Registry::new(vec![&CARD, &YV_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-034"]));
        g.players[0].hand = vec!["T-YV".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // 1 ≤ 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // BOTTOM
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .security
                .first()
                .map(|s| s.card.number().clone()),
            Some("T-YV".to_string()),
            "yellow [Vaccine] placed at the bottom of security"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YV"),
            "left the hand"
        );
    }

    // Inherited [All Turns][OPT]: when a card leaves your security, an opponent Digimon gets -2000.
    #[test]
    fn inherited_security_removed_debuffs_opponent() {
        // A driver card that trashes the top of its own security via [Main].
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop {
                                player: ctx.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_D, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // Salamon as a dv-card under a host (its inherited box live).
        g.players[0].battle.push(inst(1, &["BT15-034", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-DRV"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // opp 5000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            3000,
            "5000 - 2000 from the security removal"
        );
    }
}
