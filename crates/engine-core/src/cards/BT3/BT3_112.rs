//! BT3-112 Omnimon Alter-S（オメガモン Alter-S） — digimon / white / Lv.7 / DP 15000 / play 15 / Mega / Virus / [Holy Warrior].
//! Digivolve: colors red·black; cost 6; level 6.
//! Effect: 【進化時】相手のデジモン全てを≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、DP5000以下の相手のデジモン全てを消滅させる。【アタック時】このデジモンの進化元のLv.6のデジモンカード1枚を手札に戻すことで、このターンの間、このデジモンは、相手のデジモンにはブロックされない。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_112::RETURN_PICK;
use crate::decision::prompt::catalog::bt3_112::UNSUSPEND_GATE;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Step 1: ＜De-Digivolve 1＞ on EVERY opponent Digimon.
    let ops = Simultaneous::DeDigivolve {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        max: 1,
    }
    .into_ops();
    if ops.is_empty() {
        return Ok(Outcome::Nothing); // no opponent Digimon: nothing to peel, nothing to delete
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        delete_le_5000(ctx)
    }))
}

/// "Then, delete all of your opponent's Digimon with 5000 DP or less" — every opponent Digimon
/// whose effective DP, as it stands when this step resolves, is ≤ 5000. A Digimon with no DP at
/// all has nothing to compare against "5000 DP or less" and is left alone.
fn delete_le_5000(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| {
                ctx.game.has_dp(ctx.registry, iid)
                    && ctx.game.dp(ctx.registry, iid)
                        <= CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())
            })
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| d.printed_level().equal_to(6),
        prompt: &RETURN_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::Restrict {
            iid: me,
            restriction: Restriction::Unblockable,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT3-112",
    name: "オメガモン Alter-S",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::White],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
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
                "[When Digivolving] Trigger ＜De-Digivolve 1＞ on all of your opponent's Digimon. (Trash a card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.) Then, delete all of your opponent's Digimon with 5000 DP or less.",
                "【進化時】相手のデジモン全てを≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、DP5000以下の相手のデジモン全てを消滅させる。",
                "【進化時】將對方全體數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，消滅對方全數DP值5000以下的數碼寶貝。",
                "【进化时】将对方的所有数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，消灭对方场上所有DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may make this Digimon unblockable for the turn by returning one of its level 6 digivolution cards to your hand.",
                "【アタック時】このデジモンの進化元のLv.6のデジモンカード1枚を手札に戻すことで、このターンの間、このデジモンは、相手のデジモンにはブロックされない。",
                "【攻擊時】將此數碼寶貝的1張Lv.6進化元卡放回手牌，在這個回合，此數碼寶貝，不會遭到對方的數碼寶貝格擋。",
                "【攻击时】可将此数码宝贝的进化源中1张Lv.6的数码宝贝卡牌放回到手牌中，本回合中，此数码宝贝不会被对方的数码宝贝阻挡。",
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK6: CardDef = CardDef {
        number: "T-BLK6",
        name: "Blackmega",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Opponent Lv.5 (7000) over Lv.4 (4000): ＜De-Digivolve 1＞ → resulting top Lv.4 4000 ≤ 5000 →
    // deleted.
    static OPP_LV5: CardDef = CardDef {
        number: "T-OLV5",
        name: "OppLv5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-OLV4",
        name: "OppLv4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Opponent Lv.6 (11000) over Lv.5 (7000): ＜De-Digivolve 1＞ → resulting top 7000 > 5000 → NOT
    // deleted.
    static OPP_LV6: CardDef = CardDef {
        number: "T-OLV6",
        name: "OppLv6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_LV5B: CardDef = CardDef {
        number: "T-OLV5B",
        name: "OppLv5b",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // A Tamer — no printed DP of its own; its DP comes from a `TreatedAsDigimon` grant.
    static TREATED_TAMER: CardDef = CardDef {
        number: "T-TTAMER",
        name: "Treatedtamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // A Tamer treated as a 3000-DP Digimon is an opponent Digimon with 5000 DP or less. Its DP is
    // not on its top card, and ＜De-Digivolve＞ does not touch it (the grant is instance-keyed), so
    // the continuation must read the effective DP (`crate::effective_dp` / `has_dp`), not the
    // top's printed `dp` — reading the printed `dp` alone gets `None` and drops it out of the
    // delete step, and it survives an effect that names it.
    // REVERT-PROOF: read the top's printed `dp` (skipping the card when it is `None`) and the
    // Tamer is still on the field here.
    #[test]
    fn deletes_an_opponent_whose_dp_comes_from_a_grant() {
        let reg = Registry::new(vec![&CARD, &BLK6, &OPP_LV4, &TREATED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BLK6"], false));
        g.players[0].hand = vec!["BT3-112".into()];
        let mut tamer = inst(10, &["T-TTAMER"], false);
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(tamer);
        // A second one at 9000 — above the line, so the delete is selective, not a sweep.
        let mut big = inst(11, &["T-TTAMER"], false);
        big.buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 9000 },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(big);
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "3000 ≤ 5000: deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "9000 > 5000: survives"
        );
    }

    // One opponent's ＜De-Digivolve 1＞ is BLOCKED (it "isn't affected by ＜De-Digivolve＞
    // effects" — BT11-069 `Immunity::DeDigivolve`), so its 7000-DP Lv.5 top stays over the
    // 4000-DP Lv.4. The continuation reads the real DP: 7000 > 5000 ⇒ it survives with both
    // cards, while the unshielded twin is peeled to 4000 and deleted. (A guess at the post-peel DP
    // would have deleted the shielded one too.)
    #[test]
    fn blocked_dedigivolve_keeps_the_target_above_the_delete_line() {
        let reg = Registry::new(vec![&CARD, &BLK6, &OPP_LV5, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BLK6"], false));
        g.players[0].hand = vec!["BT3-112".into()];
        let mut shielded = inst(10, &["T-OLV4", "T-OLV5"], false);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeDigivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1]
            .battle
            .push(inst(11, &["T-OLV4", "T-OLV5"], false)); // the unshielded twin
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the shielded opponent survives");
        assert_eq!(
            shielded.stack(),
            vec!["T-OLV4".to_string(), "T-OLV5".to_string()],
            "the ＜De-Digivolve 1＞ was blocked — still the 7000-DP Lv.5 on top"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unshielded twin was peeled to 4000 DP and deleted"
        );
    }

    #[test]
    fn when_digivolving_dedigivolves_all_then_deletes_le5000() {
        let reg = Registry::new(vec![&CARD, &BLK6, &OPP_LV5, &OPP_LV4, &OPP_LV6, &OPP_LV5B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8; // afford the cost-6 digivolve
        g.next_iid = 40;
        // p0 has a Black Lv.6 to digivolve into Omnimon Alter-S (cost 6).
        g.players[0].battle.push(inst(1, &["T-BLK6"], false));
        g.players[0].hand = vec!["BT3-112".into()];
        // Opponent A: Lv.5 over Lv.4 → resulting Lv.4 (4000) deleted.
        g.players[1]
            .battle
            .push(inst(10, &["T-OLV4", "T-OLV5"], false));
        // Opponent B: Lv.6 over Lv.5 → resulting Lv.5 (7000) survives.
        g.players[1]
            .battle
            .push(inst(11, &["T-OLV5B", "T-OLV6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent de-digivolved to a 4000 DP Lv.4 was deleted"
        );
        let survivor = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("survivor");
        assert_eq!(
            survivor.stack_top().map(String::as_str),
            Some("T-OLV5B"),
            "the other opponent de-digivolved to a 7000 DP Lv.5, which survives (> 5000)"
        );
    }

    // [When Attacking]: return a Lv.6 digivolution card → unblockable for the turn.
    #[test]
    fn when_attacking_returns_level6_and_becomes_unblockable() {
        let reg = Registry::new(vec![&CARD, &BLK6, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 40;
        // Omnimon Alter-S on top of a Black Lv.6 under-card.
        g.players[0]
            .battle
            .push(inst(1, &["T-BLK6", "BT3-112"], false));
        g.players[1].battle.push(inst(2, &["T-OLV4"], true)); // suspended → legal target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // accept the "you may"
        // One Lv.6 candidate (T-BLK6 at idx 0) — return it.
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert_eq!(me.stack().len(), 1, "the Lv.6 under-card was returned");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BLK6"),
            "the returned Lv.6 card is in hand"
        );
        assert!(
            me.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Unblockable)),
            "this Digimon became unblockable for the turn"
        );
    }
}
