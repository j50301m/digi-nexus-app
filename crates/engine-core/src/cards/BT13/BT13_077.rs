//! BT13-077 Craniamon（クレニアムモン） — Digimon / Black / Lv.6 / DP 13000 / play 13 / digivolve Black 5 from Lv.5
//! Traits: Holy Warrior · Royal Knight · Form Mega · Attribute Vaccine
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.)
//!   [On Play][When Digivolving] Until the end of your opponent's turn, this Digimon isn't affected by
//!   the effects of your opponent's Digimon.
//!   [End of Opponent’s Turn] Choose 1 of your opponent's Digimon. Your opponent attacks with the
//!   chosen Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2315, Q2316, Q2317, Q2318, Q2319, Q2320.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_077::FORCE_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![me],
        immunity: Immunity::OpponentDigimonEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

fn end_of_opponent_turn_force_attack(ctx: &Ctx) -> RunResult {
    // The EN edition prints "Choose 1"; JA 「選べる」 and both Chinese editions print it optional.
    // Q2317 (JA) and Q2316 (EN) settle it directly — you do not have to choose — so this is a
    // 0..=1 pick. Where editions disagree the Japanese card list governs (the official English
    // list says so itself); here the rulings and the Japanese text agree.
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &FORCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing); // declined
    };
    // The opponent attacks with the chosen Digimon (mandatory once chosen, Q2320). The executor
    // re-enters the attack flow under the attacker's own controller (the opponent), who picks the
    // target; a chosen Digimon that can't attack is a no-op (Q2318). `end_of_turn: true` — this
    // resolves in the `[End of Opponent's Turn]` window (memory already on the opponent's side), so
    // the §16-16 turn-end gate is waived (else the forced attack would wrongly find no legal target).
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker,
        end_of_turn: true,
        suspend: true,
        digimon_only: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-077",
    name: "クレニアムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] Choose 1 of your opponent's Digimon. Your opponent attacks with the chosen Digimon.",
                "【相手のターン終了時】相手のデジモン1体を選べる。相手は、選んだデジモンをアタックさせる。",
                "【對方回合結束時】可選擇對方1隻數碼寶貝。對方將以選擇的數碼寶貝進行攻擊。",
                "【对方的回合结束时】可以选择对方的1只数码宝贝。对方用被选中的数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Until the end of your opponent's turn, this Digimon isn't affected by the effects of your opponent's Digimon.",
                "【登場時】【進化時】次の相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。",
                "【登場時】【進化時】在下一個對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】直到下个对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。",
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
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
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

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-077"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [When Digivolving]: grant SELF Immunity::OpponentDigimonEffects until the opponent's turn ends.
    #[test]
    fn when_digivolving_grants_self_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // Lv.5 source
        g.players[0].hand = vec!["BT13-077".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "Craniamon is immune to opponent Digimon effects"
        );
    }

    // [End of Opponent's Turn]: choose an opponent Digimon → the opponent is forced to attack with
    // it. The opponent (p1) attacks the only legal target (p0, 0 security) → p1 wins.
    #[test]
    fn end_of_opp_turn_forces_chosen_opponent_to_attack() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn, about to end
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-077"], false)); // Craniamon (p0)
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opponent Digimon to be forced
        // p0 has no security → a forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        // p1 passes → p1's turn ends → the [End of Opponent's Turn] box fires for p0.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // the optional opponent-Digimon pick — choose iid 10.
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
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_none_or(|i| i.suspended)
                || c.winner() == Some(1),
            "the chosen opponent Digimon attacked (suspended on declare, or won the game)"
        );
        assert_eq!(
            c.winner(),
            Some(1),
            "the forced attack on a 0-security player wins for p1"
        );
    }

    // [End of Opponent's Turn]: declining the optional pick = no attack.
    #[test]
    fn end_of_opp_turn_decline_no_attack() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-077"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[0].security = vec!["T-FILL".into()]; // a security so a real attack would be observable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "the opponent Digimon did NOT attack (declined → not suspended)"
        );
        assert_eq!(c.players[0].security.len(), 1, "no forced attack happened");
    }

    // box0 [On Play]: playing Craniamon from hand also grants self immunity to opponent Digimon effects.
    #[test]
    fn on_play_grants_self_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 13;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-077".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT13-077"))
            .expect("on field")
            .iid;
        assert!(
            crate::collect_modifiers(c, &reg, iid)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "Craniamon is immune to opponent Digimon effects"
        );
    }
}
