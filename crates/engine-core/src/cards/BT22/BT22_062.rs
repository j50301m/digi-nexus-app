//! BT22-062 MetalTyrannomon (X Antibody)（メタルティラノモンX抗体） — Digimon / Black·Green / Lv.5 / DP 8000 / play 8 / Ultimate /
//!   Virus / [Cyborg][X Antibody]. (Rule) Trait: Has [Dinosaur] Type.
//! Digivolve: Black·Green Lv.4: Cost 4 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.5 w/[Tyrannomon] in name w/o [X Antibody] trait: Cost 1.
//! [Effect]
//!   ＜Collision＞
//!   [When Digivolving] This Digimon gets +4000 DP until your opponent's turn ends. Then, if
//!     [MetalTyrannomon] or [X Antibody] is in this Digimon's digivolution cards, 1 of your opponent's
//!     Digimon can't digivolve until their turn ends.
//! [Inherited]
//!   [End of Opponent's Turn] [Once Per Turn] You may choose 1 of your opponent's Digimon. Your
//!     opponent attacks with the chosen Digimon.
//! [Security] (none)
//! Q&A: Q4916 — the inherited pick is OPTIONAL ("you may"). Q4917 — a chosen Digimon that can't attack
//!   doesn't attack. Q4918 — no new attack may be declared during an ongoing attack. Q4919 — an
//!   effect-immune Digimon CAN be chosen (the payload affects a PLAYER, so the opponent MUST attack
//!   with it if able).

use crate::card_query::catalog::bt22_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_062::FORCE_PICK;
use crate::decision::prompt::catalog::bt22_062::LOCK_PICK;

/// BT11-069 idiom: whether a digivolution card (strictly below the active top) of `me` has a NAME
/// equal to "MetalTyrannomon" or "X Antibody" (alias-aware). The [X Antibody] TRAIT does NOT count.
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: me.clone(),
            delta: 4000,
            duration: until_their_turn_end(ctx),
        }],
        move |ctx, _| {
            if has_named_under_card(ctx, me)
                && let Some(iid) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK_PICK)?
            {
                return Ok(Outcome::Sequence(vec![Op::Restrict {
                    iid,
                    restriction: Restriction::Digivolve,
                    duration: until_their_turn_end(ctx),
                }]));
            }
            Ok(Outcome::Nothing)
        },
    ))
}

/// inherited `[End of Opponent's Turn][OPT]` (BT18-069 idiom): OPTIONALLY choose 1 opponent Digimon;
/// the opponent must then attack with it.
fn end_of_opponent_turn_force_attack(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &FORCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing); // declined (Q4916)
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker,
        end_of_turn: true,
        suspend: true,
        digimon_only: false,
    }]))
}

/// N10 pred: "Lv.5 … w/o [X Antibody] trait" — the level + NEGATIVE-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv5_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(5) && !crate::card_query::catalog::bt22_062::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-062",
    name: "メタルティラノモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ティラノモン"),
        from_pred: Some(lv5_without_x_antibody),
        cost: 1,
        condition: |_| true,
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    // (Rule) Trait: Has [Dinosaur] Type.
    rule_traits: &["恐竜型"],
    properties: &[Property::Collision],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn] You may choose 1 of your opponent's Digimon. Your opponent attacks with the chosen Digimon.",
                "【相手のターン終了時】[ターンに1回]相手のデジモン1体を選べる。相手は、選んだデジモンをアタックさせる。",
                "【對方回合結束時】［每回合1次］可選擇對方1隻數碼寶貝。對方使用選擇的數碼寶貝進行攻擊。",
                "【对方的回合结束时】[每回合1次]可以选择对方的1只数码宝贝。对方用被选中的数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] This Digimon gets +4000 DP until your opponent's turn ends. Then, if [MetalTyrannomon] or [X Antibody] is in this Digimon's digivolution cards, 1 of your opponent's Digimon can't digivolve until their turn ends.",
                "【進化時】相手のターン終了まで、このデジモンをDP+4000。その後、このデジモンの進化元に「メタルティラノモン」/「X抗体」があるなら、相手のターン終了まで、相手のデジモン1体は進化できない。",
                "【進化時】在對方回合結束前，此數碼寶貝的DP值+4000。之後，若此數碼寶貝的進化元中有「鋼鐵巨龍獸」/「X抗體」，在對方回合結束前，對方1隻數碼寶貝無法進化。",
                "【进化时】直到对方的回合结束为止，此数码宝贝的DP+4000。此后，若此数码宝贝的进化源中存在“金属巨龙兽”/“X抗体”，则直到对方的回合结束为止，对方的1只数码宝贝无法进化。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_opponent_turn_force_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Tyrannomon]-name base (no [X Antibody] trait) → the special sidegrade line + a named
    // under-card after digivolving.
    static METALT: CardDef = CardDef {
        number: "T-MT",
        name: "メタルティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_and_icons() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        let c = &CARD.conditional_digivolve_from[0];
        assert_eq!((c.from_name_contains, c.cost), (Some("ティラノモン"), 1));
        assert!(
            c.from_pred.is_some(),
            "the X-Antibody exclusion rides from_pred"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "X抗体"),
            "canonical hyphenated trait"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "恐竜型"),
            "(Rule) [Dinosaur] type"
        );
        assert!(CARD.properties.contains(&Property::Collision));
    }

    // [When Digivolving] via the sidegrade line: +4000 DP + (named under-card) lock 1 opponent's
    // digivolve.
    #[test]
    fn x_evo_pumps_and_locks_digivolve() {
        let reg = Registry::new(vec![&CARD, &METALT, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MT"], false)); // Lv.5 MetalTyrannomon → the sidegrade line
        g.players[0].hand = vec!["BT22-062".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // pick the cost-1 line
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 12000);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000 + 4000,
            "self +4000 DP"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Digivolve)),
            "the opponent Digimon can't digivolve"
        );
    }

    // Inherited [End of Opponent's Turn]: choose an opponent Digimon → the opponent attacks with it
    // (into a 0-security player → win).
    #[test]
    fn inherited_forces_opponent_attack() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn, about to end
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        // p0 owns MetalTyrannomon X buried under a top so the inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT22-062", "T-FILL"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opponent Digimon to be forced
        // p0 has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
        assert_eq!(
            c.winner(),
            Some(1),
            "the forced attack on a 0-security player wins for p1"
        );
    }
    /// The special line prints "w/o [X Antibody] trait", and the FIRST card that clause
    /// excludes is this one — same level, a [Tyrannomon] name, and it carries [X-Antibody] itself. It had been
    /// written as `DigivolveReq { name, level }` on the claim that no printed source would ever
    /// fall in the gap; a second copy of this very card always did.
    ///
    /// Both fixtures are off-colour/off-level for the printed line, so only the special line can
    /// accept them.
    #[test]
    fn its_own_x_antibody_form_cannot_use_the_no_x_antibody_line() {
        static PLAIN: CardDef = CardDef {
            number: "T-P394",
            name: "メタルティラノモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::CYBORG],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-062"], false)); // a second copy of THIS card
        g.players[0].battle.push(inst(2, &["T-P394"], false)); // the same shape without [X-Antibody]
        g.players[0].hand = vec!["BT22-062".into()];
        g.players[0].deck = vec!["T-P394".into(), "T-P394".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "the source WITHOUT the [X-Antibody] trait satisfies the special line"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "this card's own [X Antibody] form is exactly what \"w/o [X Antibody] trait\" excludes"
        );
    }
}
