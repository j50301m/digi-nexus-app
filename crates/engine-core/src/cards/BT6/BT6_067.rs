//! BT6-067 Gankoomon（ガンクゥモン） — Black Digimon, Lv.6, DP 12000, play cost 12, Mega, [Holy Warrior]/[Royal
//! Knight], Data.
//! Digivolve: Black Lv.5: Cost 4.
//! Effect: [When Digivolving] Delete all of your opponent's Digimon with the lowest play cost.
//!         [Your Turn] While your opponent has an unsuspended Digimon, this Digimon gains
//!         ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1460, Q1461.

use crate::cards::prelude::*;

/// "While your opponent has an unsuspended Digimon" → ＜Security Attack +1＞.
fn secatk_while_opp_unsuspended_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        !inst.suspended()
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

fn when_digivolving_delete_lowest(ctx: &Ctx) -> RunResult {
    let opps: Vec<(Iid, CardNumber<i32>)> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .map(|iid| {
            (
                iid.clone(),
                ctx.game.effective_play_cost(ctx.registry, &iid),
            )
        })
        .collect();
    let min = CardNumber::lowest(opps.iter().map(|(_, c)| *c));
    if !min.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    };
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: opps
            .iter()
            .filter(|(_, c)| *c == min)
            .map(|(iid, _)| iid.clone())
            .collect(),
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-067",
    name: "ガンクゥモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Delete all of your opponent's Digimon with the lowest play cost.",
            "【進化時】最も登場コストが低い相手のデジモン全てを消滅させる。",
            "【進化時】消滅對方全數登場消耗值最低的數碼寶貝。",
            "【进化时】消灭对方所有登场费用最低的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_delete_lowest(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: secatk_while_opp_unsuspended_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static CHEAP_A: CardDef = CardDef {
        number: "T-CHEAPA",
        name: "CheapAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CHEAP_B: CardDef = CardDef {
        number: "T-CHEAPB",
        name: "CheapBmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: both cost-3 opponents (the tied lowest) are deleted; the cost-8 survives.
    #[test]
    fn digivolving_deletes_all_lowest_play_cost() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CHEAP_A, &CHEAP_B, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"], false));
        g.players[0].hand = vec!["BT6-067".into()];
        g.players[0].deck = vec!["T-BASE5".into()];
        g.players[1].battle.push(stack_of(10, &["T-CHEAPA"], false));
        g.players[1].battle.push(stack_of(11, &["T-CHEAPB"], false));
        g.players[1].battle.push(stack_of(12, &["T-PRICEY"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0)); // digivolve line pick (single line)
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-3 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "tied cost-3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "cost-8 survives"
        );
    }

    // Regression: "the lowest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). The printed-8 Digimon under a −6 buff
    // costs 2 NOW: it alone is the lowest and is deleted; the printed-3 pair survives. (The
    // printed read deleted the pair and spared the 8.)
    #[test]
    fn digivolving_deletes_the_digimon_whose_current_cost_is_lowest() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CHEAP_A, &CHEAP_B, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"], false));
        g.players[0].hand = vec!["BT6-067".into()];
        g.players[0].deck = vec!["T-BASE5".into()];
        g.players[1].battle.push(stack_of(10, &["T-CHEAPA"], false));
        g.players[1].battle.push(stack_of(11, &["T-CHEAPB"], false));
        let mut pricey = stack_of(12, &["T-PRICEY"], false); // printed 8
        pricey.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-6),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(pricey);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "cost 8 − 6 = 2 NOW is the lowest ⇒ deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10)
                && c.players[1].battle.iter().any(|i| i.iid == 11),
            "the printed-3 pair is no longer the lowest ⇒ survives"
        );
    }

    // [Your Turn] while the opponent has an unsuspended Digimon: ＜Security Attack +1＞.
    #[test]
    fn secatk_while_opponent_unsuspended() {
        let reg = Registry::new(vec![&CARD, &CHEAP_A]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-067"], false));
        g.players[1].battle.push(stack_of(10, &["T-CHEAPA"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
        // All suspended ⇒ no bonus.
        g.players[1].battle[0].suspended = true;
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
