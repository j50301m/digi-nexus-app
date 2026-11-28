//! BT10-101 Lónkhē Adistakto（ロンヒ・アディスタクト） — Yellow Option, play cost 8.
//! Effect: While you have a [Pulsemon] or a Digimon with [Pulsemon] in its digivolution cards in play,
//!         you may use this card without meeting its color requirements.
//!         [Main] If you have 3 or more security cards, 1 of your opponent's Digimon gets -12000 DP
//!         for the turn. If you have 3 or fewer security cards, place 1 of your opponent's Digimon
//!         face down on top of their security stack.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//! - `color_waiver`: while the controller has a [Pulsemon] Digimon OR a Digimon with [Pulsemon] among
//!   its digivolution cards, the Yellow requirement is waived.
//! - `[Main]` / `[Security]` share ONE run — TWO independently-gated clauses (Q2035: at EXACTLY 3
//!   security both fire). The security-count read is the live count (Q2036: a card flipped by a check
//!   isn't part of the stack):
//!   1. `security >= 3`: −12000 DP for the turn to 1 opponent Digimon (`Op::ModifyDp`, ThisTurn).
//!   2. `security <= 3`: place 1 opponent Digimon face down on TOP of their security stack
//!      (`Op::FieldToSecurity{ top:true }` — the iid's OWNER is the opponent, so it lands on the
//!      opponent's stack).

use crate::card_query::catalog::bt10_101 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_101::DP_PICK;
use crate::decision::prompt::catalog::bt10_101::SECURITY_PICK;

/// "a [Pulsemon] or a Digimon with [Pulsemon] in its digivolution cards" — scan the whole stack of
/// each of the controller's field Digimon for a card named [Pulsemon] (alias-aware).
fn controls_pulsemon(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            // The whole stack: the digivolution cards by their print, and the TOP as the board
            // reads it now — nothing rewrites a buried card, the top can be renamed.
            && (inst
                .under_cards(pctx.registry)
                .any(|(_, d)| query::PRINTED_1.matches(&d))
                || top_card_def(pctx.game, pctx.registry, inst.iid())
                    .is_some_and(|d| d.matches_name(&query::PRINTED_1)))
    })
}

fn main_lonkhe(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    let mut ops: Vec<Op> = Vec::new();
    // Clause 1: 3 or more security → −12000 DP this turn.
    if security >= 3
        && let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid,
            delta: -12000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        place_after_dp(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            place_after_dp(ctx)
        }))
    }
}

fn place_after_dp(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let security = ctx.game.security_len(ctx.controller);
    // Clause 2: 3 or fewer security → place 1 opponent Digimon face down on top of their security.
    if security <= 3
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECURITY_PICK)?
    {
        ops.push(Op::FieldToSecurity {
            iid,
            top: true,
            face_up: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT10-101",
    name: "ロンヒ・アディスタクト",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(8),
    color_waiver: Some(controls_pulsemon),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If you have 3 or more security cards, 1 of your opponent's Digimon gets -12000 DP for the turn. If you have 3 or fewer security cards, place 1 of your opponent's Digimon face down on top of their security stack.",
                "【メイン】自分のセキュリティが3枚以上のとき、このターンの間、相手のデジモン1体をDP-12000。自分のセキュリティが3枚以下のとき、相手のデジモン1体を相手のセキュリティの上に裏向きで置く。",
                "【主要】我方安全區有3張卡片以上時，在這個回合，對方1隻數碼寶貝的DP值-12000。我方的安全區卡片在3張以下時，將對方1隻數碼寶貝背面朝上放置在對方安全區上。",
                "【主要】当我方持有3张或更多的安防卡牌时，本回合中，对方1只数码宝贝的DP-12000。当我方持有的安防卡牌不多于3张时，将对方的1只数码宝贝正面朝下置于对方安防区最上方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_lonkhe(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_lonkhe(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PULSE: CardDef = CardDef {
        number: "T-PULSE",
        name: "パルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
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

    // color_waiver: a [Pulsemon] among a stack waives the Yellow requirement.
    #[test]
    fn color_waiver_with_pulsemon_in_stack() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &PULSE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-101".into()];
        // A blue top over a [Pulsemon] under-card — no yellow anywhere, but the waiver applies.
        g.players[0].battle.push(inst(1, &["T-PULSE", "T-SEC"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a [Pulsemon] in a stack waives the yellow colour requirement"
        );
    }

    // [Main] with > 3 security: only the −12000 clause fires.
    #[test]
    fn main_minus_dp_only_above_three_security() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-101".into()];
        g.players[0].battle.push(inst(1, &["T-YEL"]));
        g.players[0].security = vec!["T-SEC".into(); 4]; // 4 > 3 → only the DP clause
        g.players[1].battle.push(inst(10, &["T-FOE"])); // base 5000
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // base 5000 − 12000 → 0 DP → §17 rule check deletes it. Either gone or DP floored at 0.
        let gone = !c.players[1].battle.iter().any(|i| i.iid == 10);
        assert!(
            gone,
            "−12000 brought the 5000-DP Digimon to 0 → deleted by the rule check"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before,
            "no field-to-security at 4 security"
        );
    }

    // [Main] at EXACTLY 3 security: BOTH clauses fire (Q2035).
    #[test]
    fn main_both_clauses_at_exactly_three_security() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-101".into()];
        g.players[0].battle.push(inst(1, &["T-YEL"]));
        g.players[0].security = vec!["T-SEC".into(); 3]; // exactly 3 → BOTH
        g.players[1].battle.push(inst(10, &["T-FOE"])); // DP-clause target (0 DP remains until the whole effect ends)
        g.players[1].battle.push(inst(11, &["T-FOE"])); // field-to-security target
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        // The second pick sees applied DP, without an intermediate rule deletion.
        // Pick #0 reduces iid 10; pick #1 places iid 11 into security.
        let mut pick_n = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    if pick_n > 0 {
                        assert_eq!(
                            crate::effective_dp(e.game(), &reg, 10),
                            0,
                            "DP already reduced, no intermediate rule deletion"
                        );
                        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    }
                    let target = if pick_n == 0 { 10 } else { 11 };
                    pick_n += 1;
                    e.answer_choice(Answer::Iids(vec![target]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // 11 was placed face down onto p1's security top (+1 security card).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "11 placed onto security"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before + 1,
            "field-to-security added one"
        );
        assert!(
            !c.players[1].security.last().unwrap().faceup,
            "placed face down"
        );
    }

    // [Security]: runs the [Main] effect (here ≤3 security → the field-to-security clause).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-YEL"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        // p0 (the security owner) will be down to <=3 after this card is checked off.
        g.players[0].security = vec!["BT10-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // p0's [Security] placed p1's Digimon onto p1's security (or applied -12000 if 3+ remained).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10) || !c.players[1].security.is_empty(),
            "[Security] activated [Main] against the opponent's Digimon"
        );
    }

    #[test]
    fn second_clause_can_place_the_same_zero_dp_target() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE, &SEC]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(1, &[YEL.number]));
        g.players[0].security = vec![SEC.number.into(); 3];
        g.players[1].battle.push(inst(10, &[FOE.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 0);
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(
            e.committed().players[1].security,
            vec![FOE.number.to_string()]
        );
        assert!(e.committed().players[1].trash.is_empty());
    }
}
