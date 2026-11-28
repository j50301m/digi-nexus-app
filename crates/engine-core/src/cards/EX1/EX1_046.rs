//! EX1-046 Kurisarimon（クリサリモン） — Digimon / Black / Lv.4 / DP 5000 / play 4 / Champion / Unknown /
//! [Unidentified].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When one of your other Digimon with the same name as this
//!   Digimon is deleted, unsuspend this Digimon.
//! [Security] (none)
//! Q&A:
//!   Q3232 — "the same name as this Digimon" does NOT mean the printed name [Kurisarimon]; it means
//!   the name of the Digimon that HAS this card in its digivolution cards (the host).

use crate::cards::prelude::*;

/// Inherited `[Your Turn][Once Per Turn]` `When::OnAnyDeletion`: when one of your OTHER Digimon with
/// the same name as the HOST (Q3232) is deleted → unsuspend this carrier.
fn same_name_deleted(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    ctx.game.turn() == ctx.controller
        && ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.iid != me
                && m.facts.as_ref().is_some_and(|f| {
                    f.is_digimon && f.shares_name_with(ctx.game, ctx.registry, me.clone())
                })
        })
}

fn unsuspend_on_same_name_deleted(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-046",
    name: "クリサリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your other Digimon with the same name as this Digimon is deleted, unsuspend this Digimon.",
            "【自分のターン】[ターンに1回]このデジモンと同じ名称の他の自分のデジモン1体が消滅したとき、このデジモンをアクティブにする。",
            "【我方回合】［每回合1次］我方1隻與此數碼寶貝同名的其他數碼寶貝消滅時，此數碼寶貝置為活動狀態。",
            "【我方的回合】[每回合1次]当我方另1只与此数码宝贝名称相同的数码宝贝被消灭时，此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(same_name_deleted)),
            run: |ctx| unsuspend_on_same_name_deleted(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The host name shared by the carrier and the deleted "same-name" Digimon.
    static INFERMON: CardDef = CardDef {
        number: "T-INF",
        name: "インフェルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A differently-named friendly Digimon (deleting it must NOT unsuspend the carrier).
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A 0-cost [Main]-deleter that deletes iid 2 (a friendly other Digimon).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Carrier (Kurisarimon buried under Infermon), suspended; a SECOND Infermon (same host name) is
    // deleted on the controller's turn → the carrier unsuspends (Q3232 host-name match).
    #[test]
    fn unsuspends_when_same_name_deleted() {
        let reg = Registry::new(vec![&CARD, &INFERMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        let mut carrier = inst(1, &["EX1-046", "T-INF"]); // host top = Infermon
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        g.players[0].battle.push(inst(2, &["T-INF"])); // the OTHER same-named Infermon (deleted)
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            !carrier.suspended,
            "carrier unsuspended when a same-named Digimon was deleted"
        );
    }

    // 完全同一名称 ②: two cards print 「カリスモン」 and the official rule makes them DIFFERENT
    // names — one carries [Appmon] and the other does not. The host here is the non-[Appmon] one,
    // so deleting the [Appmon] カリスモン is not "a Digimon with the same name" and the carrier
    // stays suspended; deleting the other non-[Appmon] printing is, and it unsuspends.
    // Revert `shares_name_with_card` to the raw `effective_names` + `name_is` string match → the
    // first half fails.
    #[test]
    fn a_collision_name_does_not_unsuspend_across_families() {
        fn unsuspended(deleted: &'static CardDef) -> bool {
            let reg = Registry::new(vec![
                &CARD,
                &crate::cards::card_ex8_045::CARD, // カリスモン, no [Appmon] — the host
                deleted,
                &DELETER,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 5;
            g.next_iid = 50;
            let mut carrier = inst(1, &["EX1-046", "EX8-045"]);
            carrier.suspended = true;
            g.players[0].battle.push(carrier);
            g.players[0].battle.push(inst(2, &[deleted.number]));
            g.players[0].battle.push(inst(3, &["T-DEL"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(true));
            }
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        }
        assert!(
            !unsuspended(&crate::cards::card_bt21_073::CARD),
            "the [Appmon] カリスモン is a different name — no unsuspend"
        );
        assert!(
            unsuspended(&crate::cards::card_bt25_058::CARD),
            "the other non-[Appmon] カリスモン IS the same name"
        );
    }

    // Deleting a DIFFERENTLY-named friendly Digimon does NOT unsuspend the carrier.
    #[test]
    fn different_name_does_not_unsuspend() {
        let reg = Registry::new(vec![&CARD, &INFERMON, &OTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        let mut carrier = inst(1, &["EX1-046", "T-INF"]);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        g.players[0].battle.push(inst(2, &["T-OTH"])); // a differently-named Digimon
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            carrier.suspended,
            "a different-name deletion must not unsuspend the carrier"
        );
    }
}
