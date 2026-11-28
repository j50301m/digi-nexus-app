//! BT20-053 Grademon（グレイドモン） — Digimon / Black·Yellow / Lv.5 / DP 7000 / play cost 7 / Ultimate / Vaccine /
//!   [Warrior]·[X Antibody]·[Chronicle].
//! Digivolve: BlackYellow 4 from Lv.4 (an OR — a black OR a yellow Lv.4 source, cost 4 each).
//! [Special Digivolution Condition] [Digivolve] [Raptordramon] or Lv.4 w/[Chronicle] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] You may play 1 [Dorumon] or [Ryudamon] from your hand to your empty
//!     breeding area without paying the cost. Then, if during an attack, until the end of your
//!     opponent's turn, 1 of your Digimon isn't affected by your opponent's Digimon's effects and gets
//!     +5000 DP.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the
//!     attack target to this Digimon.
//! [Security] (none)
//! Q&A: Q4721 — if an opponent's Digimon is attacking and ANOTHER effect digivolves one of your Digimon
//!   into this card, that DOES meet the "if during an attack" condition (the §11 attack window is open).

use crate::card_query::catalog::bt20_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_053::BREED_PICK;
use crate::decision::prompt::catalog::bt20_053::BUFF_PICK;
use crate::decision::prompt::catalog::bt20_053::REDIRECT_GATE;

/// A [Dorumon] OR [Ryudamon] Digimon card (alias-aware).
fn dorumon_or_ryudamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_DORUMON.matches(&d) || query::NAME_EXACT_RYUDAMON.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: optionally play 1 [Dorumon]/[Ryudamon] to empty breeding free,
/// then if during an attack, grant 1 Digimon unaffected-by-opp-Digimon-effects + +5000 DP.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // (1) "play 1 [Dorumon]/[Ryudamon] from hand to your EMPTY breeding area, free."
    if ctx.game.breeding(p).next().is_none() {
        let cands: Vec<usize> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(dorumon_or_ryudamon))
            .map(|(i, _)| i)
            .collect();
        if !cands.is_empty() {
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            if let Some(&sel) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &BREED_PICK),
                )?
                .first()
                && let Some(&hand_index) = cands.get(sel)
            {
                ops.push(Op::PlayHandCardToBreeding {
                    player: p,
                    hand_index,
                    payment: Payment::WithoutPaying,
                });
            }
        }
    }
    if ops.is_empty() {
        grant_attack_bonus(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            grant_attack_bonus(ctx)
        }))
    }
}

fn grant_attack_bonus(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.current_attack().is_some()
        && let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)?
    {
        let dur = until_their_turn_end(ctx);
        ops.push(Op::GrantImmunity {
            targets: vec![target.clone()],
            immunity: Immunity::OpponentDigimonEffects,
            duration: dur.clone(),
        });
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 5000,
            duration: dur,
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// inherited `[Opponent's Turn][Once Per Turn]`: when an opponent Digimon attacks, MAY redirect the
/// attack to THIS Digimon (no "by X" cost).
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
    number: "BT20-053",
    name: "グレイドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Black, Yellow]).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Raptordramon]: Cost 3 (bare-bracket = exact name).
        DigivolveReq {
            name_exact: Some("ラプタードラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Chronicle] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            traits: &["クロニクル"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::CHRONICLE,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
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
                "[On Play] [When Digivolving] You may play 1 [Dorumon] or [Ryudamon] from your hand to your empty breeding area without paying the cost. Then, if during an attack, until the end of your opponent's turn, 1 of your Digimon isn't affected by your opponent's Digimon's effects and gets +5000 DP.",
                "【登場時】【進化時】自分の手札から、「ドルモン」/「リュウダモン」1枚を空いている自分の育成エリアにコストを支払わずに登場できる。その後、アタック中なら、相手のターン終了まで、自分のデジモン1体は相手のデジモンの効果を受けず、DP+5000。",
                "【登場時】【進化時】從我方手牌中，1張「多路獸」/「龍駘獸」不需耗費消耗值即可在我方育成區空位登場。之後，若在攻擊中，在對方回合結束前，我方1隻數碼寶貝不受對方數碼寶貝的效果影響、DP值+5000。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用将1张“多路兽”/“龙蛇兽”登场到我方空闲的养成区中。此后，若在攻击中，则直到对方的回合结束为止，我方1只数码宝贝不受到对方数码宝贝的效果影响，且DP+5000。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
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

    static DORUMON: CardDef = CardDef {
        number: "T-DOR",
        name: "ドルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        // an [On Play] draw — proves the breeding play suppresses it.
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    #[test]
    fn dual_colour_xantibody_and_special_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ラプタードラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["クロニクル"] && r.cost == 3)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [On Play]: play a [Dorumon] from hand into empty breeding for free; its [On Play] draw is
    // suppressed (breeding play). Not during an attack → no buff.
    #[test]
    fn on_play_plays_dorumon_to_breeding_suppressing_on_play() {
        let reg = Registry::new(vec![&CARD, &DORUMON, &SRC4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT20-053".into(), "T-DOR".into()];
        // Breeding play must not draw.
        g.players[0].deck = vec!["T-SRC4".into(), "T-SRC4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DOR")),
            "[Dorumon] played into the breeding area"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "breeding suppresses On Play draw"
        );
    }

    // Synthetic attack window: occupied breeding, accepted play, or declined play.
    #[test]
    fn buff_granted_during_attack() {
        for mode in 0..3 {
            let reg = Registry::new(vec![&CARD, &SRC4, &OWN, &DORUMON]);
            let mut g = base();
            g.players[0].battle.push(inst(1, &["T-SRC4"])); // the source to digivolve onto
            g.players[0].battle.push(inst(2, &["T-OWN"])); // the buff recipient
            if mode == 0 {
                g.players[0].breeding.push(inst(9, &["T-SRC4"]));
            }
            g.players[0].hand = vec!["BT20-053".into()];
            if mode != 0 {
                g.players[0].hand.push("T-DOR".into());
            }
            g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
            // The §11 attack window is open (an opponent Digimon is attacking — Q4721).
            g.current_attack = Some(crate::AttackState::declared(
                1,
                99,
                crate::AttackTargetData::Player,
            ));
            let before = crate::effective_dp(&g, &reg, 2);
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
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(mode == 1))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if mode == 1 { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { .. } => {
                        if mode != 0 {
                            assert_eq!(e.game().players[0].breeding.len(), usize::from(mode == 1));
                            assert_eq!(
                                e.game().players[0].hand.iter().any(|c| c == "T-DOR"),
                                mode == 2
                            );
                        }
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    // Resolve pending effects in order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                crate::effective_dp(c, &reg, 2),
                before + 5000,
                "+5000 DP granted during the attack"
            );
            assert!(
                crate::collect_modifiers(c, &reg, 2)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
                "unaffected by opponent's Digimon's effects during the attack"
            );
        }
    }

    // NOT during an attack: digivolving onto a source grants NO buff.
    #[test]
    fn no_buff_when_not_during_attack() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OWN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].battle.push(inst(2, &["T-OWN"]));
        g.players[0].breeding.push(inst(9, &["T-SRC4"])); // breeding not empty → step (1) skipped
        g.players[0].hand = vec!["BT20-053".into()];
        g.players[0].deck = vec!["T-SRC4".into()];
        let before = crate::effective_dp(&g, &reg, 2);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            before,
            "no buff outside an attack window"
        );
    }

    // inherited [Opponent's Turn][Once Per Turn] redirect: an opponent attack against the player is
    // switched to this Digimon (carrying Grademon) when the player accepts the gate.
    #[test]
    fn inherited_redirects_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &OWN, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -5; // on the CURRENT turn holder's (p1's) side, §16-16, so the attack stays legal
        g.next_iid = 30;
        // p0's Digimon carries Grademon as an inherited (digivolution) card.
        g.players[0].battle.push(inst(1, &["BT20-053", "T-OWN"]));
        g.players[1].battle.push(inst(10, &["T-ATK"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // redirect to iid 1
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the redirect gate was offered on a real attack");
        // The attack was redirected to iid 1 (a Digimon battle), not the player — both Digimon fought.
        let c = e.committed();
        assert!(
            c.current_attack.is_none()
                || matches!(c.current_attack.as_ref(), Some(a) if a.target == crate::AttackTargetData::Digimon(1)),
            "the attack target was switched to Grademon's carrier"
        );
    }

    // box2 the inherited [Opponent's Turn][OPT] redirect, driven so the attack is provably legal
    // (memory kept on the CURRENT turn holder's side, §16-16) and the redirect gate is actually
    // offered and accepted — asserted by checking the ORIGINAL declared target (a weak Digimon)
    // survived while the carrier (the redirect target, higher DP) took the hit instead.
    #[test]
    fn inherited_redirect_switches_a_real_attack_onto_the_carrier() {
        static WEAK_TARGET: CardDef = CardDef {
            number: "T-WEAKT",
            name: "Weakターゲットモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN, &ATTACKER, &WEAK_TARGET]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -5; // on the CURRENT turn holder's (p1's) side, §16-16, so the attack stays legal
        g.next_iid = 30;
        // p0's Digimon carries Grademon as an inherited (digivolution) card (the redirect target).
        g.players[0].battle.push(inst(1, &["BT20-053", "T-OWN"]));
        // The ORIGINAL declared target — a suspended, low-DP Digimon so a successful redirect is
        // provable: if the redirect never fires, THIS one takes the hit and dies instead.
        let mut orig = inst(2, &["T-WEAKT"]);
        orig.suspended = true;
        g.players[0].battle.push(orig);
        g.players[1].battle.push(inst(10, &["T-ATK"])); // the attacker (6000 DP)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // redirect to the carrier (iid 1)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the redirect gate was offered on a real attack");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original weak target survived (the attack was redirected off it)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier (5000 DP T-OWN) took the redirected hit and lost to the 6000 DP attacker"
        );
    }
}
