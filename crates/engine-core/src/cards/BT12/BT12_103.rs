//! BT12-103 Home Run Blast（強振砲舞乱） — Yellow Option, play cost 2.
//! Effect: While you have a Tamer with the [Hunter] trait in play, you may use this card without
//!         meeting its color requirements.
//!         [Main] 1 of your opponent's Digimon gets -4000 DP for the turn. Then, if you have a Digimon
//!         with 4 or more digivolution cards in play, 1 of your opponent's Digimon gains
//!         ＜Security Attack -1＞ for the turn. (This Digimon checks 1 fewer security cards.)
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//! - `color_waiver`: while the controller has a [Hunter]-trait Tamer in play (the §4-22/§9-1-1 colour
//!   requirement is waived). NOT a [Hunter] Digimon — the card says Tamer.
//! - `[Main]` / `[Security]` share ONE run:
//!   1. "1 of your opponent's Digimon gets -4000 DP for the turn" — pick 1 opponent Digimon,
//!      `Op::ModifyDp{ -4000, ThisTurn }`. Rule checks wait for the whole effect to finish.
//!   2. "Then, IF you have a Digimon with 4+ digivolution cards in play, 1 opponent Digimon gains
//!      ＜Security Attack -1＞ for the turn" — gated on a field Digimon with ≥4 under-cards (stack
//!      length ≥5), then a mandatory pick → `Op::GrantKeyword{ SecurityAttack(-1), ThisTurn }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_103::DP_PICK;
use crate::decision::prompt::catalog::bt12_103::SEC_ATTACK_PICK;

/// `color_waiver`: while the controller has a Tamer with the [Hunter] trait in play.
fn hunter_tamer_waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_tamer() && crate::card_query::catalog::bt12_103::TRAIT_EXACT_1.matches(&d)
    })
}

/// "a Digimon with 4 or more digivolution cards in play" — a field Digimon (any side? No: "you
/// have") whose stack has ≥4 cards UNDER the top (so stack length ≥5).
fn controls_digimon_with_four_undercards(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && inst.digivolution_len() >= 4
    })
}

fn main_home_run(ctx: &Ctx) -> RunResult {
    let first: Vec<Op> = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
        .map(|iid| Op::ModifyDp {
            iid,
            delta: -4000,
            duration: Duration::ThisTurn,
        })
        .into_iter()
        .collect();
    if first.is_empty() {
        then_security_attack_minus(ctx)
    } else {
        Ok(Outcome::then_sequence(first, |ctx, _| {
            then_security_attack_minus(ctx)
        }))
    }
}

fn then_security_attack_minus(ctx: &Ctx) -> RunResult {
    if !controls_digimon_with_four_undercards(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_ATTACK_PICK)?
            .map(|iid| Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-1),
                duration: Duration::ThisTurn,
            })
            .into_iter()
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-103",
    name: "強振砲舞乱",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    color_waiver: Some(hunter_tamer_waiver),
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
                "[Main] 1 of your opponent's Digimon gets -4000 DP for the turn. Then, if you have a Digimon with 4 or more digivolution cards in play, 1 of your opponent's Digimon gains ＜Security Attack -1＞ for the turn. (This Digimon checks 1 fewer security cards.)",
                "【メイン】このターンの間、相手のデジモン1体をDP-4000。その後、進化元を4枚以上持つ自分のデジモンがいるとき、このターンの間、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-4000。之後，場上存在我方持有4張以上進化元卡的數碼寶貝時，在這個回合，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【主要】本回合中，对方1只数码宝贝的DP-4000。此后，当我方场上存在持有4张或更多进化源的数码宝贝时，本回合中，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_home_run(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_home_run(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Hunter]-trait Tamer (for the colour waiver) — purple, so it is NOT a yellow colour source.
    static HUNTER_TAMER: CardDef = CardDef {
        number: "T-HT",
        name: "Hunter Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUNTER],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // [Main] with a 5-deep your Digimon (4 under-cards): -4000 DP AND grant ＜Sec A. -1＞.
    #[test]
    fn main_minus_dp_then_grant_sec_attack_with_four_undercards() {
        let reg = Registry::new(vec![&CARD, &YELLOW, &FILL, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-103".into()];
        g.players[0].battle.push(inst(1, &["T-YEL"])); // §4-22 yellow colour
        // A 5-card stack (top + 4 under-cards).
        g.players[0]
            .battle
            .push(inst(2, &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-YEL"]));
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 7000 → after -4000 = 3000 (survives)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    picks += 1;
                    if picks == 2 {
                        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 3000);
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "-4000 DP for the turn"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "＜Security Attack -1＞ granted (4+ undercards present)"
        );
    }

    // [Main] without a 4-undercard Digimon: only the -4000 DP (no ＜Sec A. -1＞ grant, no 2nd pick).
    #[test]
    fn main_without_four_undercards_only_minus_dp() {
        let reg = Registry::new(vec![&CARD, &YELLOW, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-103".into()];
        g.players[0].battle.push(inst(1, &["T-YEL"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut picks = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if matches!(kind, DecisionKind::ChooseDigimon { .. }) {
                picks += 1;
            }
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(
            picks, 1,
            "only the -4000 DP pick (no ＜Sec A.＞ grant pick)"
        );
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "no grant"
        );
    }

    // effect[1] [Security]: activates the same [Main] body — -4000 DP AND (with a 4-undercard
    // Digimon on the security owner's side) grant ＜Sec A. -1＞.
    #[test]
    fn security_activates_main_with_four_undercards() {
        let reg = Registry::new(vec![&CARD, &YELLOW, &FILL, &FOE]);
        let mut g = game();
        g.turn = 1; // p1 attacks; p0's security is BT12-103
        // §16-16: memory must NOT already be on p0's side (the opponent-of-the-turn-player), or
        // the turn is already "should end" and the attack is illegal.
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-FOE"])); // p1 attacker
        // p0 (the security owner, "you" once activated) has a 5-deep stack (4 under-cards).
        g.players[0]
            .battle
            .push(inst(2, &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-YEL"]));
        g.players[0].security = vec!["BT12-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000,
            "[Security] applied -4000 DP for the turn"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(-1)),
            "[Security] granted ＜Security Attack -1＞ (4+ undercards on the security owner's side)"
        );
    }

    // Colour waiver: with a [Hunter] Tamer (and NO yellow source) the Option is still usable.
    #[test]
    fn color_waived_with_hunter_tamer() {
        let reg = Registry::new(vec![&CARD, &HUNTER_TAMER, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-103".into()];
        g.players[0].battle.push(inst(1, &["T-HT"])); // a [Hunter] Tamer, purple (not yellow)
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        // `can_use_option` is the public usability check (colour waived).
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_use_option(0, 0),
            "colour requirement waived by the [Hunter] Tamer"
        );
    }

    // Without any yellow source AND without a [Hunter] Tamer, the Option can't be used.
    #[test]
    fn not_usable_without_color_or_hunter_tamer() {
        let reg = Registry::new(vec![&CARD, &FILL, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-103".into()];
        g.players[0].battle.push(inst(1, &["T-FILL"])); // purple, not yellow, not a Tamer
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            !sim.can_use_option(0, 0),
            "no yellow + no [Hunter] Tamer ⇒ unusable"
        );
    }
}
