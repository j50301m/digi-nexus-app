//! BT18-069 Knightmon（ナイトモン） — Digimon / Black / Lv.5 / DP 7000 / play cost 8 / Ultimate / Data / [Warrior].
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!           opponent to attack it instead.)
//!         [End of Opponent's Turn] [Once Per Turn] You may choose 1 of your opponent's Digimon. Your
//!           opponent attacks with the chosen Digimon.
//! Inherited: [All Turns] All your Digimon with [Knightmon] in their texts get +2000 DP.
//! Security: (none)
//! Q&A: Q3005 — you do NOT have to choose ("you may choose"). Q3006 — a chosen Digimon that CAN'T attack
//!   doesn't attack. Q3007 — no new attack may be declared during an existing attack. Q3008 — an
//!   effect-immune Digimon CAN be chosen (it isn't a target of the effect's payload — the payload affects
//!   a PLAYER, so the opponent MUST attack with the chosen Digimon if it can).
//!
//! Q&A references: Q2080.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_069::FORCE_PICK;
/// "All your DIGIMON with [Knightmon] in their texts" — `Scope::YourMatching` does not filter by
/// card type, and the shared allowlist holds Tamers (BT10-092, BT22-090) and Options (BT10-104).
/// Inert today because the grant is DP-only and a card with no printed DP reads 0 regardless, but
/// the scope is what the rule says, not what the current payload happens to survive. Mirrors
/// BT19-073's `knightmon_text_digimon`.
fn knightmon_text_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt18_069::TEXT_KNIGHTMON.matches(d)
}
fn end_of_opponent_turn_force_attack(ctx: &Ctx) -> RunResult {
    // "You may choose 1 of your opponent's Digimon" — optional (Q3005), so a 0..=1 pick.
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
    // "Your opponent attacks with the chosen Digimon" (mandatory once chosen, Q3008). `end_of_turn`
    // waives the §16-16 turn-end gate (memory already on the opponent's side in this window).
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker,
        end_of_turn: true,
        suspend: true,
        digimon_only: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-069",
    name: "ナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WARRIOR],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Opponent's Turn] [Once Per Turn]",
            "【相手のターン終了時】[ターンに1回]",
            "【對方回合結束時】［每回合1次］",
            "【对方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Opponent's Turn] [Once Per Turn] You may choose 1 of your opponent's Digimon. Your opponent attacks with the chosen Digimon.",
            "【相手のターン終了時】[ターンに1回]相手のデジモン1体を選べる。相手は、選んだデジモンをアタックさせる。",
            "【對方回合結束時】［每回合1次］可以選擇對方1隻數碼寶貝。對方使用選擇的數碼寶貝進行攻擊。",
            "【对方的回合结束时】[每回合1次]可以选择对方的1只数码宝贝。对方用被选中的数码宝贝进行攻击。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfOpponentTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| end_of_opponent_turn_force_attack(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(knightmon_text_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // A non-Knightmon-text friendly Digimon (must NOT get +2000).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT18-069"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // inherited [All Turns]: a friendly [Knightmon]-named Digimon gets +2000; a plain one doesn't.
    #[test]
    fn inherited_grants_plus_2000_to_knightmon_text_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        // A SINGLE inherited grant source on the board (the buried BT18-069 under iid 2) so the +2000
        // applies once. iid 1: a top BT18-069 (Knightmon-text recipient) → 7000 + 2000 = 9000.
        g.players[0].battle.push(inst(1, &["BT18-069"]));
        // iid 2: a plain Digimon (not [Knightmon]-text) TOP over the buried Knightmon inherited box —
        // the grant only applies to [Knightmon]-text Digimon, so this plain TOP gets nothing.
        g.players[0].battle.push(inst(2, &["BT18-069", "T-PLN"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 9000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "Knightmon TOP gets +2000"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "plain TOP gets no +2000"
        );
    }

    // [End of Opponent's Turn]: choose an opponent Digimon → the opponent is forced to attack with it.
    // The opponent (p1) attacks the only legal target (p0, 0 security) → p1 wins.
    #[test]
    fn end_of_opp_turn_forces_chosen_opponent_to_attack() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn, about to end
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-069"])); // Knightmon (p0)
        g.players[1].battle.push(inst(10, &["T-OPP"])); // the opponent Digimon to be forced
        // p0 has no security → a forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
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
        g.players[0].battle.push(inst(1, &["BT18-069"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            "the opponent Digimon did NOT attack (declined)"
        );
        assert_eq!(c.players[0].security.len(), 1, "no forced attack happened");
    }
}
