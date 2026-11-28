//! EX1-030 Angewomon（エンジェウーモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 8 /
//!   digivolve Yellow 3 from Lv.4 / Ultimate / Vaccine / [Archangel].
//! [Effect] [When Attacking] If you have 3 or more security cards, 1 of your opponent's Digimon and
//!   all of your opponent's Security Digimon get -3000 DP for the turn.
//! [Inherited] [Your Turn][Once Per Turn] When a card is added to your security stack, 1 of your
//!   opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q3215 — "all of your opponent's Security Digimon get -3000 DP for the turn" persists for the
//!   whole turn: EVERY Security Digimon flipped over during the turn (even in a later, different
//!   Digimon's attack) gets -3000. Q3216 — the -3000 is a SNAPSHOT at activation and stays even if you
//!   later drop to ≤2 security.
//!
//! - printed `[When Attacking]` (`ActiveAt::Top`, NOT once-per-turn): if ≥3 security → (a) a mandatory
//!   1-target `Op::ModifyDp { -3000, ThisTurn }` on an opponent field Digimon (skipped on empty board),
//!   AND (b) `Op::ModifySecurityDp { player: opponent, -3000, ThisTurn }` — a per-player stack buff
//!   summed in `security_dp_bonus`, so it hits EVERY of the opponent's Security Digimon for the turn
//!   including cards flipped later (Q3215). The (b) op is UNCONDITIONAL (fires even with no opp field
//!   Digimon). Q3216 automatic — both are immediate ThisTurn buffs.
//! - inherited `[Your Turn][Once Per Turn]` (`ActiveAt::Inherited`): the `When::CardAddedToSecurity`
//!   trigger gated to an add to the CONTROLLER's OWN security on their OWN turn → a mandatory 1-target
//!   `Op::ModifyDp { -2000, ThisTurn }` on an opponent Digimon (BT14-003 gate + BT14-034 debuff idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_030::FIELD_DEBUFF;
use crate::decision::prompt::catalog::ex1_030::INHERITED_DEBUFF;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    if security < 3 {
        return Ok(Outcome::Nothing); // "If you have 3 or more security cards"
    }
    let mut ops = Vec::new();
    // "1 of your opponent's Digimon gets -3000 DP for the turn" (mandatory pick, skip on empty board).
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &FIELD_DEBUFF)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: -3000,
            duration: Duration::ThisTurn,
        });
    }
    // "and all of your opponent's Security Digimon get -3000 DP for the turn" (unconditional; Q3215
    // a per-player stack buff covers every Security Digimon flipped over during the turn).
    ops.push(Op::ModifySecurityDp {
        player: 1 - ctx.controller,
        delta: -3000,
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

fn inherited_security_added(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INHERITED_DEBUFF)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX1-030",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ARCHANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is added to your security stack, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】[ターンに1回]自分のセキュリティが増えたとき、このターンの間、相手のデジモン1体のDPを-2000する。",
                "【我方回合】［每回合1次］我方安全區卡片增加時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方的安防卡牌增加时，本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 3 or more security cards, 1 of your opponent's Digimon and all of your opponent's Security Digimon get -3000 DP for the turn.",
                "【アタック時】自分のセキュリティが3枚以上のとき、このターンの間、相手のデジモン1体と相手のセキュリティデジモン全てのDPを-3000する。",
                "【攻擊時】我方安全區有3張卡片以上時，在這個回合，對方1隻數碼寶貝和對方安全區數碼寶貝全體的DP值-3000。",
                "【攻击时】当我方持有3张或更多的安防卡牌时，本回合中，对方的1只数码宝贝和对方所有安防数码宝贝的DP-3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_added(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // p1's Security Digimon — the target of the -3000 stack buff.
    static SECDIGI: CardDef = CardDef {
        number: "T-SD",
        name: "SecDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ADDER: CardDef = CardDef {
        number: "T-ADD",
        name: "Addmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ToSecurityFromDeck {
                            player: c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] at 3 security: the picked opponent Digimon gets -3000, AND a -3000 stack buff
    // lands on the opponent's Security Digimon for the turn.
    #[test]
    fn debuffs_field_and_security_at_three() {
        let reg = Registry::new(vec![&CARD, &SEC, &FOE, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-030"])); // Angewomon (attacker of record)
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // 3
        g.players[1].battle.push(inst(20, &["T-FOE"])); // 5000 → 2000 field target
        g.players[1].security = vec!["T-SD".into()]; // stack buff target
        let mut e = Engine::new(g, &reg);
        // Angewomon attacks the player → activates [When Attacking], picks the field target.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            2000,
            "field target 5000 - 3000"
        );
        // Security debuff is a per-player buff: -3000 sits on p1's stack for the turn.
        let sec_bonus: i32 = c.players[1].security_buffs.iter().map(|b| b.delta).sum();
        assert_eq!(
            sec_bonus, -3000,
            "opponent Security Digimon get -3000 for the turn"
        );
    }

    // [When Attacking] with no opponent field Digimon: the security debuff still applies (Q3215
    // — unconditional; only the field pick is skipped on an empty board).
    #[test]
    fn security_debuff_applies_with_empty_field() {
        let reg = Registry::new(vec![&CARD, &SEC, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-030"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()];
        g.players[1].security = vec!["T-SD".into()]; // no opponent field Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let sec_bonus: i32 = c.players[1].security_buffs.iter().map(|b| b.delta).sum();
        assert_eq!(
            sec_bonus, -3000,
            "security debuff fires even with no field target"
        );
    }

    // Inherited [Your Turn]: a card added to your own security → 1 opponent Digimon gets -2000.
    #[test]
    fn inherited_debuffs_on_own_security_add() {
        let reg = Registry::new(vec![&CARD, &SEC, &FOE, &ADDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-030", "T-FOE"])); // Angewomon UNDER a host (inherited live)
        g.players[0].battle.push(inst(2, &["T-ADD"]));
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(20, &["T-FOE"])); // 5000 → 3000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            3000,
            "opponent got -2000 (5000 → 3000)"
        );
    }
}
