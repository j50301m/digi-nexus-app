//! BT9-016 WarGreymon (X Antibody)（ウォーグレイモンX抗体） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Dragonkin]/[X Antibody], Vaccine.
//! Digivolve: Red Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [WarGreymon]
//!         [All Turns] When a card is removed from your opponent's security stack, gain 1 memory.
//!         [End of Attack][Once Per Turn] If [WarGreymon] or [X Antibody] is in this Digimon's
//!           digivolution cards, delete 1 of your opponent's Digimon with DP less than or equal to
//!           this Digimon's DP.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[1] `[End of Attack][Once Per Turn]`: if a card NAMED [WarGreymon] or [X Antibody] is in
//!   this Digimon's digivolution cards (Q1810 — a NAME match, NOT the trait), delete 1 opponent
//!   Digimon with DP ≤ THIS Digimon's live effective DP. Q1800: this threshold reads a Digimon's DP
//!   (no printed number), so the M1 DP-deletion-cap bonus does NOT apply. Mandatory single pick once
//!   the condition holds (no "you may"); no in-range opponent ⇒ nothing.
//!
//! References: Q1811.

use crate::card_query::catalog::bt9_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_016::DELETE_PICK;

/// Whether `iid` has a card NAMED [WarGreymon] or [X Antibody] among its digivolution cards
/// (under-stack, strictly below the top). Q1810: a NAME match, NOT the trait.
fn has_named_dv_card(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_WARGREYMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn on_opp_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "removed from YOUR OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn end_of_attack_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_named_dv_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    // Q1800: "≤ this Digimon's DP" reads live effective DP, NOT a printed number → NO M1 cap bonus.
    let own = ctx.dp(&me);
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(own),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT9-016",
    name: "ウォーグレイモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 1,
            name_exact: Some("ウォーグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When a card is removed from your opponent’s security stack, gain 1 memory.",
                "【お互いのターン】相手のセキュリティが減ったとき、メモリー+1。",
                "【雙方回合】對方安全區卡片減少時，記憶體+1。",
                "【双方的回合】当对方的安防卡牌减少时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] If [WarGreymon] or [X Antibody] is in this Digimon’s digivolution cards, delete 1 of your opponent’s Digimon with DP less than or equal to this Digimon’s DP.",
                "【アタック終了時】[ターンに1回]このデジモンの進化元に、「ウォーグレイモン」か「X抗体」があるとき、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【攻擊結束時】［每回合1次］此數碼寶貝的進化元中，有「戰鬥暴龍獸」或「X抗體」時，消滅對方1隻DP值低於此數碼寶貝的數碼寶貝。",
                "【攻击结束时】[每回合1次]当此数码宝贝的进化源中存在“战斗暴龙兽”或“X抗体”时，消灭对方1只DP不高于此数码宝贝的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opp_security_removed(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| end_of_attack_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WARGREY: CardDef = CardDef {
        number: "T-WG",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static DP12K: CardDef = CardDef {
        number: "T-12K",
        name: "Twelvemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static DP13K: CardDef = CardDef {
        number: "T-13K",
        name: "Thirteenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A non-Digimon security card (no Security Digimon battle forms on the check).
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: an opponent's security card removed (a security check on attack) → gain 1 memory.
    #[test]
    fn gains_memory_on_opponent_security_removal() {
        let reg = Registry::new(vec![&CARD, &WARGREY, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        // WarGreymon X attacks the player; the security check removes the (non-Digimon) security card.
        let mut atk = stack_of(1, &["T-WG", "BT9-016"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["T-SOPT".into()]; // one non-Digimon security card to remove
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            0,
            "security card was checked & removed"
        );
        // memory gained at least once from the removal (≥ 2 after the +1; the attack itself doesn't
        // change p0's memory here). The [End of Attack] delete also fired but adds no memory.
        assert!(
            c.memory >= 2,
            "gained 1 memory from the opponent's security removal"
        );
    }

    // [End of Attack]: with a [WarGreymon] dv-card, delete an opponent at/below this DP (12000).
    // The 13000 foe is out of range (Q1800: own DP, no cap bonus).
    #[test]
    fn end_of_attack_deletes_le_own_dp() {
        let reg = Registry::new(vec![&CARD, &WARGREY, &DP12K, &DP13K, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        // WarGreymon X with a [WarGreymon] dv-card (the condition holds); attacks the player.
        let mut atk = stack_of(1, &["T-WG", "BT9-016"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-12K"])); // 12000 — in range (≤ 12000)
        g.players[1].battle.push(stack_of(11, &["T-13K"])); // 13000 — out of range
        g.players[1].security = vec!["T-SOPT".into()]; // keep the game undecided
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "the 12000 foe is in range (≤ own DP)"
                    );
                    assert!(
                        !options.contains(&11),
                        "the 13000 foe is out of range (no cap bonus, Q1800)"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤own-DP foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 13000 foe survives"
        );
    }
}
