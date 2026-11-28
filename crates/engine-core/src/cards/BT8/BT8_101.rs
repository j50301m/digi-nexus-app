//! BT8-101 Plasma Shot（プラズマシュート） — Yellow Option, play cost 4.
//! Effect: While you have a Digimon with [Armor Form] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] 1 of your opponent's Digimon gets -4000 DP for the turn, and all of your opponent's
//!         Digimon get -1000 DP for the turn for each card with [Armor Form] in its traits in your
//!         trash.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Two boxes share one `[Main]` body (effect[0] Hand, effect[1] Security):
//! - `color_waiver`: while you have a field [Armor Form]-trait Digimon, the yellow colour requirement
//!   is waived (ST16-15 field pattern). [Armor Form] = the TRAIT STRING.
//! - `[Main]` two stacked debuffs (Q1781 — BOTH apply; the chosen single Digimon takes -4000 AND, as
//!   part of "all your opponent's Digimon", another -1000 per [Armor Form] card in trash):
//!   1. "1 of your opponent's Digimon gets -4000 DP" — a single labeled pick → `Op::ModifyDp { -4000
//!      }` (a targeted per-instance debuff, NOT an aura). §15-1-2 / §15-1-5: with no opponent
//!      Digimon on the board this part simply cannot be performed, and does NOT swallow part 2.
//!   2. "all of your opponent's Digimon get -1000 DP for the turn for EACH card with [Armor Form] in
//!      its traits in your trash" — count the [Armor Form] cards in the controller's trash (n, read
//!      in the continuation, i.e. after part 1 has actually resolved), and if n>0 push ONE
//!      `Op::AddTimedAura { dp: -1000*n, side: Opponent, ThisTurn }`: §15-11-2 overall processing —
//!      an opponent Digimon ENTERING LATER this turn is also covered (Q5293/Q2792 family). The
//!      single target from step 1 is also an opponent Digimon, so it stacks both (Q1781).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_101::DEBUFF_PICK;

/// "a card with [Armor Form] in its traits" — the TRAIT STRING (the §A7 rule-trait view).
fn armor_form(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt8_101::TRAIT_EXACT_1.matches(&d)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| armor_form(d))
}

/// "all of your opponent's Digimon get -1000 DP … for EACH [Armor Form] card in your trash."
fn mass_debuff_per_armor_in_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let armor_in_trash = ctx
        .game
        .trash(p)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(|d| armor_form(&d)))
        .count() as i32;
    if armor_in_trash == 0 {
        return Ok(Outcome::Nothing);
    }
    // §15-11-2 overall processing: an opponent-side timed AURA, so an opponent Digimon entering
    // later this turn is covered too.
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: p,
        dp: -1000 * armor_in_trash,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
        immunity: None,
    }]))
}

fn main_plasma_shot(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon gets -4000 DP."
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        // §15-1-5: a part that cannot be performed does not cancel the rest of the effect.
        return mass_debuff_per_armor_in_trash(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: target,
            delta: -4000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _| mass_debuff_per_armor_in_trash(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-101",
    name: "プラズマシュート",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    color_waiver: Some(waiver),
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
                "[Main] 1 of your opponent's Digimon gets -4000 DP for the turn, and all of your opponent's Digimon get -1000 DP for the turn for each card with [Armor Form] in its traits in your trash.",
                "【メイン】このターンの間、相手のデジモン1体をDP-4000し、自分のトラッシュの特徴に「アーマー体」を持つカード1枚ごとに、相手のデジモン全てをDP-1000。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-4000，並且在我方廢卡區每有1張擁有「裝甲體」特徵的卡片，對方全體數碼寶貝的DP值-1000。",
                "【主要】本回合中，对方1只数码宝贝的DP-4000，且我方的废弃区中每有1张拥有“装甲体”特征的卡牌，对方所有数码宝贝的DP-1000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_plasma_shot(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_plasma_shot(ctx),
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
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Armor Form] card (lives in the trash for the per-copy count, and waives colour on field).
    static ARMOR: CardDef = CardDef {
        number: "T-ARM",
        name: "Armormon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Armor,
        ..CardDef::EMPTY
    };
    // Opponent Digimon: one at 5000 (chosen target), one at 1500 (mass-debuff only).
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP15: CardDef = CardDef {
        number: "T-O15",
        name: "Opp1500mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1500),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] Q1781: with 1 [Armor Form] card in trash, the chosen Digimon takes -4000 AND -1000
    // (stacked = -5000 → the 5000-DP target dies), and the OTHER opponent Digimon takes just -1000
    // (1500 → 500, survives).
    #[test]
    fn main_minus_4000_target_plus_mass_minus_1000_stacks_q1781() {
        let reg = Registry::new(vec![&CARD, &YEL, &ARMOR, &OPP5, &OPP15]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-YEL"));
        g.players[0].hand = vec!["BT8-101".into()];
        g.players[0].trash = vec!["T-ARM".into()]; // 1 [Armor Form] card → mass -1000
        g.players[1].battle.push(inst(10, "T-O5")); // chosen target
        g.players[1].battle.push(inst(11, "T-O15")); // mass only
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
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
        // 10: 5000 − 4000 − 1000 = 0 → deleted (Q1781 both apply to the chosen target).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "chosen target took -5000 total → deleted"
        );
        // 11: 1500 − 1000 = 500 → survives.
        let other = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("survives");
        assert_eq!(
            crate::effective_dp(c, &reg, other.iid),
            500,
            "other opponent took only -1000"
        );
    }

    // Regression (Q5293/Q2792 family): the mass -1000 is an opponent-side AURA — an
    // opponent Digimon ENTERING LATER in the same turn is also covered. Revert to the old
    // per-instance `Op::ModifyDp` snapshot loop → the later entrant escapes → this fails.
    #[test]
    fn mass_debuff_covers_opponent_digimon_entering_later() {
        let reg = Registry::new(vec![&CARD, &YEL, &ARMOR, &OPP5, &OPP15]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, "T-YEL"));
        g.players[0].hand = vec!["BT8-101".into()];
        g.players[0].trash = vec!["T-ARM".into()]; // 1 [Armor Form] card → -1000 for the turn
        g.players[1].battle.push(inst(10, "T-O5")); // the -4000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        // Simulate an opponent Digimon ENTERING later in the same turn: a fresh instance on the
        // committed board must already be covered by the live aura.
        let mut c = e.committed().clone();
        c.players[1].battle.push(inst(20, "T-O15")); // 1500 printed
        assert_eq!(
            crate::effective_dp(&c, &reg, 20),
            500,
            "a later-entering opponent Digimon is covered by the turn aura (1500 − 1000)"
        );
    }

    // [Main] with NO [Armor Form] card in trash: only the -4000 to the chosen Digimon (no mass).
    #[test]
    fn main_no_armor_in_trash_only_minus_4000() {
        let reg = Registry::new(vec![&CARD, &YEL, &OPP5, &OPP15]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-YEL"));
        g.players[0].hand = vec!["BT8-101".into()];
        g.players[1].battle.push(inst(10, "T-O5"));
        g.players[1].battle.push(inst(11, "T-O15"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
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
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("alive at 1000");
        assert_eq!(
            crate::effective_dp(c, &reg, t.iid),
            1000,
            "5000 − 4000 = 1000 (no mass debuff)"
        );
        let other = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("untouched");
        assert_eq!(
            crate::effective_dp(c, &reg, other.iid),
            1500,
            "no [Armor Form] in trash → no -1000"
        );
    }

    /// §15-1-5 / §15-11-2: with NO opponent Digimon the -4000 simply cannot happen, but the
    /// overall -1000 aura still goes down and covers whatever the opponent plays afterwards.
    #[test]
    fn an_empty_opposing_board_still_lays_down_the_mass_debuff() {
        let reg = Registry::new(vec![&CARD, &YEL, &ARMOR, &OPP15]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, "T-YEL"));
        g.players[0].hand = vec!["BT8-101".into()];
        g.players[0].trash = vec!["T-ARM".into(), "T-ARM".into(), "T-ARM".into()]; // -3000
        // p1 has no Digimon at all — the -4000 has no legal target.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let mut c = e.committed().clone();
        c.players[1].battle.push(inst(20, "T-O15")); // 1500 printed, played after the Option
        assert_eq!(
            crate::effective_dp(&c, &reg, 20),
            0,
            "the later entrant is still covered by the -3000 aura (1500 - 3000, floored)"
        );
    }

    // color_waiver: an [Armor Form] Digimon in play waives the yellow requirement.
    #[test]
    fn color_waiver_allows_use_without_yellow() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &ARMOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-ARM")); // white [Armor Form] — no yellow
        g.players[0].hand = vec!["BT8-101".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the [Armor Form] Digimon waives the yellow colour requirement"
        );
    }

    // [Security] activates the [Main].
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &YEL, &ARMOR, &OPP5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-YEL"));
        g.players[0].security = vec!["BT8-101".into()];
        g.players[0].trash = vec!["T-ARM".into()]; // p0's trash counts (p0 is the security owner / controller)
        g.players[1].battle.push(inst(10, "T-O5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
        // p0 owns the security card; -4000 -1000 = -5000 → the 5000-DP attacker-side target dies.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] [Main] deleted the target"
        );
    }
}
