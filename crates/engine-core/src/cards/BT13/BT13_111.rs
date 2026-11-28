//! BT13-111 Gallantmon（デュークモン） — digimon / red / Lv.6 / DP 13000 / play 13 / Mega / Virus / [Holy Warrior]·[Royal Knight].
//! Digivolve: colors red; cost 5; level 5.
//! Effect: 手札のこのカードを登場させるとき、自分のデジモンがいないなら、お互いのトラッシュ合計5枚ごとに、支払う登場コスト-2。≪速攻≫（このデジモンは登場したターンでもアタックできる）【登場時】【進化時】【アタック時】DP6000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったなら、DP13000以上の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_111::DELETE_GE_PICK;
use crate::decision::prompt::catalog::bt13_111::DELETE_LE_PICK;

/// `play_cost_mods`: "if you have NO Digimon, reduce the play cost by 2 for every 5 total cards in
/// both players' trashes" (Q2364 — combined total).
fn no_digimon_trash_discount(pctx: &PersistentCtx) -> i32 {
    let me = pctx.controller;
    let has_digimon = pctx.game.battle(me).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    });
    if has_digimon {
        return 0;
    }
    let total_trash: usize = pctx.game.trash_len(0) + pctx.game.trash_len(1);
    2 * (total_trash / 5) as i32
}

// [On Play][When Digivolving][When Attacking]: delete opp ≤6000; ONLY if none was ACTUALLY deleted,
// delete ≥13000 (picked on the post-op board).
fn delete_branch(ctx: &Ctx) -> RunResult {
    // Branch 1: "Delete 1 of your opponent's Digimon with 6000 DP or less" (Q2365: a max-shift buff
    // raises THIS branch only — the engine's `effective_dp` filter already absorbs such buffs).
    let le_targets = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    let target = if le_targets.is_empty() {
        None
    } else {
        ctx.pick_from_iids_prompt(le_targets, 1, 1, &DELETE_LE_PICK)?
            .first()
            .cloned()
    };
    delete_or_else(ctx, target, |ctx| {
        // Branch 2: "If no opponent's Digimon was deleted by this effect, delete 1 with 13000 DP or
        // more." (Q2365: 13000 is a FLOOR — an independent `min_dp(13000)` filter, unaffected by a
        // max-shift buff.)
        let ge_targets = ctx.all_digimons(Filter::opponent_digimon().min_dp(13000));
        if ge_targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(
            match ctx
                .pick_from_iids_prompt(ge_targets, 1, 1, &DELETE_GE_PICK)?
                .first()
            {
                Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
                None => Outcome::Nothing,
            },
        )
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT13-111",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Rush],
    play_cost_mods: &[PlayCostMod {
        reduction: no_digimon_trash_discount,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1, 2],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving][When Attacking]",
            "【登場時】【進化時】【アタック時】",
            "【登場時】【進化時】【攻擊時】",
            "【登场时】【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving][When Attacking] Delete 1 of your opponent's Digimon with 6000 DP or less. If no opponent's Digimon was deleted by this effect, delete 1 of their Digimon with 13000 DP or more.",
            "【登場時】【進化時】【アタック時】DP6000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったなら、DP13000以上の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】【攻擊時】消滅對方DP值6000以下的數碼寶貝。若以此效果沒有消滅對方的數碼寶貝，消滅對方1隻DP值13000以上的數碼寶貝。",
            "【登场时】【进化时】【攻击时】消灭对方1只DP不高于6000的数码宝贝。若通过此效果没有消灭对方的数码宝贝，则消灭对方1只DP13000或更高的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_branch(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_branch(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_branch(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HUGE: CardDef = CardDef {
        number: "T-HUGE",
        name: "Hugemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lvfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play_cost_mods: no Digimon + 10 combined trash → −2 * (10/5) = −4.
    #[test]
    fn play_cost_reduced_with_no_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let g = {
            let mut g = Game::new();
            g.turn = 0;
            g.players[0].trash = vec!["T-SMALL".into(); 6];
            g.players[1].trash = vec!["T-SMALL".into(); 4]; // total 10 → −4
            g
        };
        let discount = no_digimon_trash_discount(&PersistentCtx::test_unbudgeted(
            &g,
            &reg,
            crate::Iid::MAX,
            0,
        ));
        assert_eq!(discount, 4, "−2 per 5 combined trash cards (10 → −4)");
    }

    // play_cost_mods: HAS a Digimon → no discount.
    #[test]
    fn no_discount_with_a_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["T-SMALL"]));
        g.players[0].trash = vec!["T-SMALL".into(); 10];
        let discount = no_digimon_trash_discount(&PersistentCtx::test_unbudgeted(
            &g,
            &reg,
            crate::Iid::MAX,
            0,
        ));
        assert_eq!(discount, 0, "no discount while you have a Digimon");
    }

    // [On Play]: an opp ≤6000 present → it is deleted (the ≥13000 branch does NOT fire).
    #[test]
    fn on_play_deletes_le6000_first() {
        let reg = Registry::new(vec![&CARD, &LV5, &SMALL, &HUGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 13;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-LV5"])); // a source so digivolve path exists; also field colour
        g.players[0].hand = vec!["BT13-111".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"])); // 5000 ≤ 6000
        g.players[1].battle.push(inst(11, &["T-HUGE"])); // 15000 ≥ 13000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≥13000 Digimon untouched (branch 2 skipped)"
        );
    }

    // [On Play]: NO opp ≤6000 → the ≥13000 branch deletes a 15000.
    #[test]
    fn on_play_falls_back_to_ge13000() {
        let reg = Registry::new(vec![&CARD, &LV5, &MID, &HUGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 13;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-LV5"]));
        g.players[0].hand = vec!["BT13-111".into()];
        g.players[1].battle.push(inst(10, &["T-MID"])); // 10000 — neither ≤6000 nor ≥13000
        g.players[1].battle.push(inst(11, &["T-HUGE"])); // 15000 ≥ 13000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![11]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 10000 is untouched (out of both branches)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≥13000 Digimon deleted (branch 2)"
        );
    }

    // (Q1814's family): the only ≤6000 opponent Digimon can't be deleted by effects — the
    // branch-1 pick is still mandatory, the deletion is prevented, and "no opponent's Digimon was
    // deleted by this effect" is read from the applied report ⇒ the ≥13000 pick is offered on the
    // post-op board and deletes the 15000.
    #[test]
    fn falls_back_to_ge13000_when_the_le6000_target_is_deletion_immune() {
        static IMMUNE_SMALL: CardDef = CardDef {
            number: "T-IMMSM",
            name: "Immunesmallmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV5, &IMMUNE_SMALL, &HUGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 13;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-LV5"]));
        g.players[0].hand = vec!["BT13-111".into()];
        g.players[1].battle.push(inst(10, &["T-IMMSM"])); // 5000 ≤ 6000 — but immune
        g.players[1].battle.push(inst(11, &["T-HUGE"])); // 15000 ≥ 13000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![10]), // branch 1: the mandatory ≤6000 pick — the immune one
                Answer::Iids(vec![11]), // branch 2 (post-op): the ≥13000 pick
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune ≤6000 target survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "chosen but not deleted ⇒ the ≥13000 branch fired and deleted the 15000"
        );
    }

    // ＜Rush＞ is printed.
    #[test]
    fn has_rush() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-111"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "Gallantmon has ＜Rush＞"
        );
    }

    // `play_cost_mods`, actually charged: with no Digimon of your own, the play cost drops by 2 for
    // every 5 cards across both trashes. Asserted on memory after a real play, not by calling
    // `no_digimon_trash_discount` and agreeing with it.
    #[test]
    fn play_cost_is_reduced_by_the_trash_count() {
        static JUNK: CardDef = CardDef {
            number: "T-JUNK",
            name: "ジャンクモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 15;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-111".into()];
        // 10 cards across both trashes = 2 blocks of 5 = −4; no Digimon of our own, so it applies.
        g.players[0].trash = vec!["T-JUNK".into(); 6];
        g.players[1].trash = vec!["T-JUNK".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(e.committed().memory, 15 - (13 - 4), "printed 13 − 4 paid");
    }

    // box1 [When Digivolving]: digivolving into Gallantmon also deletes an opp ≤6000 first.
    #[test]
    fn when_digivolving_deletes_le6000_first() {
        let reg = Registry::new(vec![&CARD, &LV5, &SMALL, &HUGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5; // digivolve cost 5
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-LV5"])); // digivolve target
        g.players[0].hand = vec!["BT13-111".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"])); // 5000 ≤ 6000
        g.players[1].battle.push(inst(11, &["T-HUGE"])); // 15000 ≥ 13000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≥13000 Digimon untouched (branch 2 skipped)"
        );
    }

    // box2 [When Attacking]: attacking with Gallantmon also deletes an opp ≤6000 first.
    #[test]
    fn when_attacking_deletes_le6000_first() {
        let reg = Registry::new(vec![&CARD, &SMALL, &HUGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-111"])); // unsuspended attacker
        g.players[1].battle.push(inst(10, &["T-SMALL"])); // 5000 ≤ 6000
        g.players[1].battle.push(inst(11, &["T-HUGE"])); // 15000 ≥ 13000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≥13000 Digimon untouched (branch 2 skipped)"
        );
    }
}
