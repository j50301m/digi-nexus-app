//! BT20-033 LoaderLeomon（ローダーレオモン） — Digimon / Yellow·Black (DUAL) / Lv.5 / DP 6000 / play cost 6 / Ultimate /
//!   Vaccine / [Machine]/[ACCEL].
//! Digivolve: Yellow Lv.4: Cost 4 / Black Lv.4: Cost 4 (the printed "Yellow/Black" cost-area
//!   requirement, §4-24 — two single-colour OR lines, NEVER one `&[Yellow,Black]` AND line).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[ACCEL] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon can't
//!     activate [When Digivolving] effects and gets -3000 DP.
//! [Inherited]
//!   [Opponent's Turn] [Once per Turn] When one of your opponent's Digimon attacks, you may change the
//!     attack target to this Digimon.
//! [Security] (none)
//!
//! References: Q4326-Q4330, Q4327, Q4328, Q4329, Q4330.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_033::REDIRECT_GATE;
use crate::decision::prompt::catalog::bt20_033::RESTRICT_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon can't activate [When Digivolving] effects AND
/// gets -3000 DP, both until the end of the opponent's turn.
fn restrict_and_debuff(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid,
            delta: -3000,
            duration: dur,
        },
    ]))
}

/// inherited `[Opponent's Turn][OPT]` `When::WhenOpponentAttacks`: redirect the opponent's attack to
/// THIS Digimon (the carrier).
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-033",
    name: "ローダーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // DUAL printed "Yellow/Black Lv.4 cost 4" → two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[ACCEL] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ACCEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon can't activate [When Digivolving] effects and gets -3000 DP.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-3000。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP值-3000。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且DP-3000。",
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
                run: |ctx| restrict_and_debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| restrict_and_debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yel4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn dual_lines_are_single_colour_plus_accel_special() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.cost == 3)
        );
    }

    // [When Digivolving]: 1 opponent Digimon can't [When Digivolving] AND gets -3000 DP.
    #[test]
    fn when_digivolving_restricts_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &YEL4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y4"], false)); // a yellow Lv.4 source
        g.players[0].hand = vec!["BT20-033".into()];
        g.players[0].deck = vec!["T-Y4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "can't activate [When Digivolving] effects"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 3000, "6000 - 3000 = 3000");
    }

    // box0 [On Play] (same body as box1): 1 opponent Digimon can't [When Digivolving] AND gets
    // -3000 DP, via a real play.
    #[test]
    fn on_play_restricts_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-033".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "can't activate [When Digivolving] effects"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 3000, "6000 - 3000 = 3000");
    }

    // inherited [Opponent's Turn][OPT]: redirect the opponent's attack to THIS Digimon (the carrier).
    #[test]
    fn inherited_redirects_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &YEL4, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        // p0's carrier: LoaderLeomon BURIED (iid 1) under a 5000-DP top card → its inherited box is live.
        // The redirect points the 11000 attacker at THIS instance (iid 1); the 5000 top sink is deleted.
        g.players[0]
            .battle
            .push(inst(1, &["BT20-033", "T-Y4"], false));
        let mut atk = inst(10, &["T-ATK"], false);
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw = true;
                    e.answer_choice(Answer::Bool(true)) // redirect to self
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw,
            "the redirect gate was offered on the opponent's attack"
        );
        let c = e.committed();
        // The 11000 attacker vs the 6000 LoaderLeomon (iid 1) → the carrier is deleted (redirect worked).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attack was redirected to this Digimon"
        );
    }
}
