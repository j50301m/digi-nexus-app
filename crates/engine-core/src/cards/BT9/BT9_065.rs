//! BT9-065 Megadramon（メガドラモン） — Black/Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Cyborg], Virus.
//! Digivolve: Black/Red Lv.4: Cost 4 (an OR — a Black OR a Red Lv.4 source).
//! Effect: [When Digivolving] Delete 1 of your opponent's Digimon or Tamers with a play cost of 3 or
//!         less.
//! Inherited: [When Attacking] If this Digimon has [Machine] or [Dragonkin] in its traits, delete 1
//!            of your opponent's Digimon or Tamers with a play cost of 3 or less.
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` (top): delete 1 opponent Digimon OR Tamer with play cost ≤3 — an
//!   explicit iid pool of the opponent's battle instances that are a Digimon or Tamer AND have a
//!   printed play cost ≤3 (the AND-only `Filter` can't span both card types, so the pool is built by
//!   hand). Mandatory when a target exists.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_065::DELETE_PICK;

/// The opponent's battle instances that are a Digimon OR Tamer with a printed play cost ≤3.
fn opp_digimon_or_tamer_le3(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    let mut pool = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(3));
            if ok {
                pool.push(inst.iid());
            }
        }
    }
    pool
}

fn delete_one_le3(ctx: &Ctx) -> RunResult {
    let pool = opp_digimon_or_tamer_le3(ctx);
    if let Some(t) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Machine] or [Dragonkin] in its traits" — the carrier's current top traits.
    let ok = top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| {
        crate::card_query::catalog::bt9_065::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt9_065::TRAIT_EXACT_2.matches(&d)
    });
    if !ok {
        return Ok(Outcome::Nothing);
    }
    delete_one_le3(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-065",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    // "BlackRed 4 from Lv.4" — a Lv.4 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] Delete 1 of your opponent's Digimon or Tamers with a play cost of 3 or less.",
                "【進化時】登場コスト3以下の相手のデジモンかテイマー1体を消滅させる。",
                "【進化時】消滅對方1隻登場消耗值3以下的數碼寶貝或馴獸師。",
                "【进化时】消灭对方1只登场费用不高于3的数码宝贝或1张登场费用不高于3的驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon has [Machine] or [Dragonkin] in its traits, delete 1 of your opponent's Digimon or Tamers with a play cost of 3 or less.",
                "【アタック時】このデジモンが特徴に「マシーン型」か「竜人型」を持つとき、登場コスト3以下の相手のデジモンかテイマー1体を消滅させる。",
                "【攻擊時】此數碼寶貝擁有「機械型」或「龍人型」的特徵時，消滅對方1隻登場消耗值3以下的數碼寶貝或馴獸師。",
                "【攻击时】当此数码宝贝拥有“机械型”或“龙人型”特征时，消灭对方1只登场费用不高于3的数码宝贝或1张登场费用不高于3的驯兽师。",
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
                run: |ctx| delete_one_le3(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Opponent Digimon, play cost 3 (deletable).
    static OPP_D3: CardDef = CardDef {
        number: "T-OD3",
        name: "OppD3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Tamer, play cost 2 (deletable).
    static OPP_T2: CardDef = CardDef {
        number: "T-OT2",
        name: "OppT2",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Opponent Digimon, play cost 4 (NOT deletable, > 3).
    static OPP_D4: CardDef = CardDef {
        number: "T-OD4",
        name: "OppD4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A [Machine]-trait carrier top (the inherited box's condition).
    static MACH_TOP: CardDef = CardDef {
        number: "T-MTOP",
        name: "Machtop",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A carrier top with NEITHER trait.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PTOP",
        name: "Plaintop",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [When Digivolving]: the pool spans an opponent Digimon (cost 3) AND a Tamer (cost 2); the
    // cost-4 Digimon is not offered.
    #[test]
    fn when_digivolving_pool_spans_digimon_and_tamer_le3() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_D3, &OPP_T2, &OPP_D4]);
        let mut g = base();
        // Source already on field (Megadramon digivolves on top of it).
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-065".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OD3"]));
        g.players[1].battle.push(inst(11, &["T-OT2"]));
        g.players[1].battle.push(inst(12, &["T-OD4"]));
        let mut e = Engine::new(g, &reg);
        // Digivolve Megadramon onto the source (hand idx 0) for cost 4.
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision, "delete pick");
        // Delete the Tamer (iid 11) — confirms the Tamer is in the pool.
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-2 Tamer was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the cost-4 Digimon was untouched"
        );
    }

    // Regression: "a play cost of 3 or less" is the CURRENT play cost (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). The printed-4 Digimon under a −1 buff costs
    // 3 NOW and is the sole candidate. (The printed read saw 4 and offered nothing.)
    #[test]
    fn when_digivolving_pool_includes_a_digimon_whose_current_cost_is_le3() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_D4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-065".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        let mut d4 = inst(12, &["T-OD4"]); // printed 4
        d4.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-1),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(d4);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![12])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 12),
            "cost 4 − 1 = 3 NOW ⇒ in the pool ⇒ deleted"
        );
    }

    // effect[1] inherited [When Attacking]: the carrier's top has [Machine] in its traits → delete a
    // le3 opponent Digimon/Tamer when the buried Megadramon attacks.
    #[test]
    fn when_attacking_machine_carrier_deletes_le3() {
        let reg = Registry::new(vec![&CARD, &MACH_TOP, &OPP_D3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT9-065", "T-MTOP"])); // buried under a [Machine] top
        g.players[1].battle.push(inst(10, &["T-OD3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            r = e.answer_choice(Answer::Iids(vec![10]));
            guard += 1;
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the le3 opponent was deleted at [When Attacking] (Machine carrier)"
        );
    }

    // A carrier top with neither [Machine] nor [Dragonkin] → the inherited box does nothing.
    #[test]
    fn when_attacking_plain_carrier_no_delete() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &OPP_D3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT9-065", "T-PTOP"]));
        g.players[1].battle.push(inst(10, &["T-OD3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            r = e.answer_choice(Answer::Iids(vec![]));
            guard += 1;
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no delete (carrier lacks Machine/Dragonkin)"
        );
    }
}
